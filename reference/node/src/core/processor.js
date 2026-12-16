import path from 'node:path';
import { randomUUID } from 'node:crypto';
import { stat, mkdir, copyFile, rename, link, rm } from 'node:fs/promises';
import sharp from 'sharp';
import { buildImagePlan } from './planner.js';

export async function prepareImage(relativePath, options) {
  const source = path.join(options.input, relativePath);
  const { size: originalBytes } = await stat(source);
  try {
    const meta = await sharp(source).metadata();
    if (!['jpeg', 'png', 'webp', 'tiff', 'heif'].includes(meta.format) ||
        (meta.format === 'heif' && meta.compression !== 'av1')) {
      throw new Error('Formato de imagen no admitido.');
    }
    // metadata() describe la imagen almacenada, antes de ejecutar rotate().
    const sourceWidth = [5, 6, 7, 8].includes(meta.orientation) ? meta.height : meta.width;
    const plan = buildImagePlan({ relativePath, sourceWidth, options });
    return { ...plan, source, originalBytes, sourceWidth };
  } catch (error) {
    error.originalBytes = originalBytes;
    throw error;
  }
}

function encode(pipeline, { format, quality }) {
  switch (format) {
    case 'webp': return pipeline.webp({ quality, effort: 6 });
    case 'avif': return pipeline.avif({ quality, effort: 6 });
    case 'jpeg': return pipeline.flatten({ background: '#ffffff' }).jpeg({ quality, mozjpeg: true });
    case 'png': return pipeline.png({ compressionLevel: 9, palette: false });
    default: throw new Error(`Formato desconocido «${format}».`);
  }
}

export async function processImage(plan, options) {
  const { originalBytes, originalDest, relativePath, sourceWidth } = plan;
  const staged = [];
  const variants = [];
  async function temporary(dest) {
    const dir = path.dirname(dest);
    await mkdir(dir, { recursive: true });
    const temp = path.join(dir, '.jammm-' + randomUUID() + '.tmp');
    staged.push({ temp, dest });
    return temp;
  }

  try {
    const base = sharp(plan.source).rotate();
    if (originalDest) await copyFile(plan.source, await temporary(originalDest));
    // Cada trabajador mantiene una sola codificación activa, incluso con muchos tamaños.
    for (const { dest, suffix, targetWidth } of plan.variants) {
      const pipeline = base.clone();
      if (targetWidth) {
        pipeline.resize({ width: Math.min(sourceWidth, targetWidth), withoutEnlargement: true });
      }
      const { size, width, height } = await encode(pipeline, options).toFile(await temporary(dest));
      variants.push({
        path: dest, suffix, targetWidth, width, height,
        wasClampedByEnlargement: targetWidth > sourceWidth,
        optimizedBytes: size,
        reductionPercent: (originalBytes - size) / originalBytes * 100,
      });
    }
    // Publicar solo tras codificar todas las variantes. link falla si el destino apareció entretanto.
    for (const { temp, dest } of staged) {
      if (options.overwrite) await rename(temp, dest);
      else await link(temp, dest);
    }
    return {
      relativePath, originalBytes, originalDest, sourceWidth, variants,
      variantsCreated: variants.length,
      optimizedBytes: variants.reduce((sum, item) => sum + item.optimizedBytes, 0),
      wasClampedByEnlargement: variants.some(item => item.wasClampedByEnlargement),
    };
  } finally {
    await Promise.all(staged.map(({ temp }) => rm(temp, { force: true })));
  }
}
