import test from 'node:test';
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import os from 'node:os';
import { chmod, mkdtemp, mkdir, readFile, readdir, rm, stat, symlink, writeFile } from 'node:fs/promises';
import sharp from 'sharp';

const bin = fileURLToPath(new URL('../bin/imgopt.js', import.meta.url));
const run = promisify(execFile);
const native = process.env.JAMMM_TEST_BIN;
const marker = '.jammmoptimizer-output';
const markerData = { application: 'JammmOptimizer', markerVersion: 2 };

async function workspace(t) {
  const root = await mkdtemp(path.join(os.tmpdir(), 'jammm-'));
  t.after(() => rm(root, { recursive: true, force: true }));
  const input = path.join(root, 'fotos');
  const output = path.join(input, 'resultados [web]');
  await mkdir(input);
  async function cli(...args) {
    try {
      const params = [input, '-o', output, ...args];
      const result = await run(native || process.execPath, native ? params : [bin, ...params], {
        cwd: root, env: { ...process.env, JAMMM_LANG: 'es' },
      });
      return { ...result, code: 0 };
    } catch (error) {
      if (error.code !== 1) throw error;
      return error;
    }
  }
  return { input, output, cli };
}

function image(width = 128, height = 96) {
  return sharp({ create: { width, height, channels: 4, background: '#2388aa80' } });
}

test('conserva originales, excluye salida anidada y calcula el ahorro del lote', async t => {
  const { input, output, cli } = await workspace(t);
  await mkdir(path.join(input, 'viaje'));
  const file = path.join(input, 'viaje', 'foto.PNG');
  await image().png().toFile(file);
  const original = await readFile(file);
  const args = ['-w', '64', '-s', '1x,2x,3x', '--report-format', 'json'];
  const first = await cli(...args);
  assert.equal(first.code, 0, first.stderr);
  const { summary, results } = JSON.parse(first.stdout);
  assert.deepEqual(await readFile(path.join(output, 'originals/viaje/foto.PNG')), original);
  assert.equal(summary.originalBytes, original.length);
  assert.equal(summary.variantsCreated, 3);
  assert.equal(summary.processed, 1);
  assert.deepEqual(results[0].variants.map(v => v.width), [64, 128, 128]);
  assert.equal(results[0].variants[2].wasClampedByEnlargement, true);
  let total = 0;
  for (const [i,v] of results[0].variants.entries()) {
    assert.equal(v.path, path.join(output, 'optimized/viaje', 'foto@' + (i+1) + 'x.webp'));
    const { size } = await stat(v.path);
    assert.equal(v.optimizedBytes, size);
    assert.equal(v.reductionPercent, (original.length - size) / original.length * 100);
    total += size;
  }
  assert.equal(total, summary.optimizedBytes);
  assert.equal(summary.reductionPercent, (original.length - total) / original.length * 100);
  const existing = await cli(...args);
  assert.equal(existing.code, 1);
  assert.match(existing.stderr, /--overwrite/);
  await writeFile(results[0].variants[0].path, 'anterior');
  const second = await cli(...args, '--overwrite');
  assert.equal(second.code, 0, second.stderr);
  assert.equal(JSON.parse(second.stdout).summary.total, 1);
  assert.equal((await sharp(results[0].variants[0].path).metadata()).width, 64);
  assert.deepEqual(await readFile(file), original);
});

test('usa el ancho orientado, quita EXIF y omite la copia cuando se solicita', async t => {
  const { input, output, cli } = await workspace(t);
  await image(180, 100).withMetadata({ orientation: 6 }).jpeg().toFile(path.join(input,'foto.jpeg'));
  const result = await cli('--no-keep-originals', '-s', '0.5x,1x', '-f', 'jpg');
  assert.equal(result.code, 0, result.stderr);
  assert.deepEqual((await readdir(output)).sort(), native ? ['.jammm-resume', 'optimized'] : ['optimized']);
  if (native) {
    const receipts = await readdir(path.join(output, '.jammm-resume'));
    assert.equal(receipts.length, 1);
    assert.match(receipts[0], /^[0-9a-f]{64}$/);
  }
  const meta = await sharp(path.join(output,'optimized/foto@0.5x.jpg')).metadata();
  assert.equal(meta.width, 50);
  assert.equal(meta.height, 90);
  assert.equal(meta.exif, undefined);
});

test('un archivo corrupto no impide la conversión de TIFF, AVIF y WebP', async t => {
  const { input, output, cli } = await workspace(t);
  await writeFile(path.join(input,'cero.jpg'), '');
  await image().tiff().toFile(path.join(input,'a.TIF'));
  await image().tiff().toFile(path.join(input,'b.tiff'));
  await image().avif().toFile(path.join(input,'c.avif'));
  await image().webp().toFile(path.join(input,'d.webp'));
  const result = await cli('-f', 'png', '--report-format', 'json');
  assert.equal(result.code, 1);
  const { summary, results, options } = JSON.parse(result.stdout);
  assert.equal(summary.processed, 4, result.stderr);
  assert.equal(summary.failed, 1);
  assert.equal(summary.failedBytes, 0);
  assert.equal(options.quality, null);
  assert.match(result.stderr, /cero.jpg/);
  assert.ok(results.find(row => row.relativePath === 'cero.jpg').error);
  const optimized = path.join(output, 'optimized');
  const expected = ['a.png', 'b.png', 'c.png', 'd.png'];
  if (native) {
    assert.deepEqual(JSON.parse(await readFile(path.join(optimized, marker), 'utf8')), markerData);
    expected.unshift(marker);
  }
  assert.deepEqual((await readdir(optimized)).sort(), expected);
});

test('CSV con comas en los nombres, anchos fijos y salida AVIF', async t => {
  const { input, cli } = await workspace(t);
  await image().png().toFile(path.join(input,'a,b.png'));
  const result = await cli('-f', 'avif', '--report-format', 'csv', '-s', '480,800,1200');
  assert.equal(result.code, 0, result.stderr);
  const lines = result.stdout.trim().split('\n');
  assert.equal(lines.length, 4);
  assert.match(lines[0], /originalBytes,optimizedBytes,reductionPercent/);
  assert.match(lines[1], /^"a,b.png",.*-480w\.avif/);
  assert.match(lines[3], /-1200w\.avif/);
  assert.match(result.stderr, /JammmOptimizer/);
});

test('bloquea colisiones antes de escribir incluso con --overwrite', async t => {
  const { input, output, cli } = await workspace(t);
  await image().png().toFile(path.join(input,'logo.png'));
  await image().jpeg().toFile(path.join(input,'LOGO.jpg'));
  const result = await cli('--overwrite');
  assert.equal(result.code, 1);
  assert.match(result.stderr, /Colisión/);
  await assert.rejects(stat(output), { code: 'ENOENT' });
});

test('rechaza entrada y salida iguales, y archivos en lugar de carpetas', async t => {
  const { input, output, cli } = await workspace(t);
  const same = await cli('-o', input);
  assert.equal(same.code, 1);
  assert.match(same.stderr, /distintas/);
  await writeFile(output, 'conservar');
  assert.equal((await cli('--overwrite')).code, 1);
  assert.equal(await readFile(output, 'utf8'), 'conservar');
});

test('omite enlaces de entrada y rechaza una salida que redirige al origen', { skip: process.platform === 'win32' }, async t => {
  const { input, output, cli } = await workspace(t);
  const src = path.join(input,'real.png');
  await image().png().toFile(src);
  await symlink(src, path.join(input,'alias.png'));
  await mkdir(output);
  await symlink(input, path.join(output, 'optimized'));
  const result = await cli('--overwrite');
  assert.equal(result.code, 1);
  assert.match(result.stderr, /simbólico/);
  await assert.rejects(stat(path.join(input,'real.webp')), { code:'ENOENT' });
  const good = await cli('-o', path.join(input,'otro'), '--report-format', 'json');
  assert.equal(JSON.parse(good.stdout).summary.total, 1);
});

test('muestra aumento cuando la salida pesa más y evita dividir por cero en lotes vacíos', async t => {
  const { input, cli } = await workspace(t);
  const empty = await cli('--report-format', 'json');
  assert.equal(JSON.parse(empty.stdout).summary.reductionPercent, null);
  await image(1,1).webp().toFile(path.join(input,'mini.webp'));
  const larger = await cli('-f','jpeg');
  assert.equal(larger.code, 0, larger.stderr);
  assert.match(larger.stdout, /aumento/);
});

test('un destino sin permisos conserva el resultado anterior y no bloquea otras fotos', {
  skip: process.platform === 'win32' || process.getuid?.() === 0,
}, async t => {
  const { input, output, cli } = await workspace(t);
  await mkdir(path.join(input, 'privado'));
  await image().png().toFile(path.join(input,'privado/a.png'));
  await image().png().toFile(path.join(input,'b.png'));
  const locked = path.join(output, 'optimized/privado');
  await mkdir(locked, { recursive: true });
  // Exercise a write failure inside managed output, after the safety checks.
  if (native) {
    await writeFile(path.join(output, 'optimized', marker), JSON.stringify(markerData) + '\n');
  }
  const existing = path.join(locked,'a.webp');
  await writeFile(existing, 'anterior');
  await chmod(locked, 0o555);
  try {
    const result = await cli('--overwrite', '--report-format', 'json');
    assert.equal(result.code, 1);
    const { summary } = JSON.parse(result.stdout);
    assert.equal(summary.processed, 1);
    assert.equal(summary.failed, 1);
    assert.equal(await readFile(existing, 'utf8'), 'anterior');
    assert.deepEqual(await readdir(locked), ['a.webp']);
    await assert.rejects(stat(path.join(output, 'originals/privado/a.png')), { code: 'ENOENT' });
  } finally {
    await chmod(locked, 0o755);
  }
});
