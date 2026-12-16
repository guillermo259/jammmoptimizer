import path from 'node:path';

export function parseSizes(sizesInput) {
  if (!sizesInput?.trim()) return null;
  const tokens = new Map();
  for (const part of sizesInput.split(',')) {
    const value = part.trim();
    const scale = /^(\d+(?:\.\d+)?)x$/i.exec(value);
    const fixed = /^(\d+)w?$/i.exec(value);
    const n = Number(scale?.[1] ?? fixed?.[1]);
    if (!(n > 0 && n <= Number.MAX_SAFE_INTEGER)) {
      throw new Error(`Tamaño inválido en --sizes «${value}». Usa escalas como 0.5x o anchos como 800.`);
    }
    const token = scale
      ? { kind: 'scale', factor: n, suffix: `@${n}x` }
      : { kind: 'width', width: n, suffix: `-${n}w` };
    tokens.set(token.suffix, token);
  }
  return [...tokens.values()];
}

export function buildImagePlan({ relativePath, sourceWidth, options }) {
  const { output, format, width, keepOriginals, sizes } = options;
  const { dir, name } = path.parse(relativePath);
  const ext = format === 'jpeg' ? 'jpg' : format;
  const tokens = Array.isArray(sizes) ? sizes : parseSizes(sizes);
  const variants = (tokens ?? [{ suffix: '', width: width ?? null }]).map(token => {
    const base = width || sourceWidth;
    const targetWidth = token.kind === 'scale'
      ? (base ? Math.max(1, Math.round(base * token.factor)) : null)
      : token.width;
    if (targetWidth !== null && !Number.isSafeInteger(targetWidth)) {
      throw new Error('El ancho solicitado es demasiado grande.');
    }
    const dest = path.join(output, 'optimized', dir, name + token.suffix + '.' + ext);
    return { dest, suffix: token.suffix, targetWidth };
  });
  return {
    relativePath,
    originalDest: keepOriginals ? path.join(output, 'originals', relativePath) : null,
    variants,
  };
}
