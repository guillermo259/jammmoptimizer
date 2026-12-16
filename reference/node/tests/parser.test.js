import test from 'node:test';
import assert from 'node:assert/strict';
import { parseArgs } from '../src/cli/parser.js';

test('valores predeterminados de JammmOptimizer', () => {
  assert.deepEqual(parseArgs(['fotos']), {
    input: 'fotos', output: './resultado', format: 'webp', quality: 75, width: null,
    sizes: null, concurrency: 5, keepOriginals: true, overwrite: false, reportFormat: 'text',
  });
});

test('valida parámetros sin consultar el sistema de archivos', () => {
  for (const args of [
    ['--quality', '0'], ['-q', '101'], ['-q', '2.1'], ['--width', '0'], ['-w', '1px'],
    ['-c', '0'], ['--concurrency', '-1'], ['-f', 'gif'], ['--report-format', 'xml'],
    ['-s', '2x,,3x'], ['--unknown'], ['-o', '  '],
  ]) assert.throws(() => parseArgs(['inexistente', ...args]), undefined, args.join(' '));
  assert.throws(() => parseArgs([]));
});

test('alias de JPEG y opciones del lote', () => {
  const opts = parseArgs(['fotos', '-f', 'jpg', '-q', '100', '--no-keep-originals',
    '--overwrite', '--report-format', 'csv', '-s', '2x,800w']);
  assert.equal(opts.format, 'jpeg');
  assert.equal(opts.quality, 100);
  assert.equal(opts.reportFormat, 'csv');
  assert.equal(opts.keepOriginals, false);
  assert.equal(opts.overwrite, true);
  assert.equal(opts.sizes.length, 2);
});
