import path from 'node:path';
import { access, lstat, realpath, constants } from 'node:fs/promises';
import { glob } from 'glob';

export function contains(parent, file) {
  const rel = path.relative(parent, file);
  return rel !== '..' && !rel.startsWith('..' + path.sep) && !path.isAbsolute(rel);
}

async function inspect(file) {
  try {
    const info = await lstat(file);
    if (info.isSymbolicLink()) throw new Error(`Enlace simbólico no permitido en la ruta «${file}».`);
    return info;
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    throw error;
  }
}

// Resuelve también la parte existente de una ruta de salida aún sin crear.
async function outputRoot(dir) {
  const info = await inspect(dir);
  if (!info) return path.join(await outputRoot(path.dirname(dir)), path.basename(dir));
  if (!info.isDirectory()) throw new Error(`La salida «${dir}» debe ser un directorio.`);
  return realpath(dir);
}

export async function scan(options) {
  const source = path.resolve(options.input);
  const info = await inspect(source);
  if (!info?.isDirectory()) throw new Error(`La entrada «${source}» no existe o no es un directorio.`);
  const input = await realpath(source);
  await access(input, constants.R_OK);
  const output = await outputRoot(path.resolve(options.output));
  if (!path.relative(input, output)) throw new Error('Entrada y salida deben ser carpetas distintas.');

  const nested = contains(input, output);
  const ignore = entry => entry.isSymbolicLink() || (nested && contains(output, entry.fullpath()));
  const files = await glob('**/*.{jpg,jpeg,png,webp,avif,tif,tiff}', {
    cwd: input,
    nocase: true,
    dot: true,
    follow: false,
    nodir: true,
    withFileTypes: true,
    ignore: { ignored: ignore, childrenIgnored: ignore },
  });
  const paths = files.filter(file => file.isFile() && !ignore(file))
    .map(file => path.relative(input, file.fullpath())).sort();
  return { input, output, paths };
}

export async function checkDestinations(destinations, { input, output, overwrite }) {
  const checked = new Set([output]);
  async function checkParent(dir) {
    if (checked.has(dir)) return;
    await checkParent(path.dirname(dir));
    const info = await inspect(dir);
    if (info && !info.isDirectory()) throw new Error(`Se esperaba una carpeta en «${dir}».`);
    checked.add(dir);
  }
  for (const file of destinations) {
    if (!contains(output, file) || (contains(output, input) && contains(input, file))) {
      throw new Error(`Destino inseguro para la entrada «${file}».`);
    }
    await checkParent(path.dirname(file));
    const info = await inspect(file);
    if (!info) continue;
    if (!info.isFile()) throw new Error(`El destino «${file}» no es un archivo regular.`);
    if (!overwrite) throw new Error(`El destino «${file}» ya existe. Usa otra salida o --overwrite para reemplazarlo.`);
  }
}
