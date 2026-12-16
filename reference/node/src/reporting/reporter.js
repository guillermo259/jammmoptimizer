import path from 'node:path';

export function collectDestinations(plans) {
  const owners = new Map();
  const conflicts = new Set();
  const destinations = [];
  for (const plan of plans) {
    const files = plan.variants.map(item => item.dest);
    if (plan.originalDest) files.push(plan.originalDest);
    for (const dest of files) {
      const key = dest.normalize('NFC').toLowerCase();
      const previous = owners.get(key);
      if (previous) conflicts.add(`${previous} y ${plan.relativePath} → ${dest}`);
      owners.set(key, plan.relativePath);
      // Detectar también cuando un archivo ocuparía la ruta de una carpeta.
      destinations.push(dest);
    }
  }
  for (const file of destinations) {
    let dir = path.dirname(file);
    while (dir !== path.dirname(dir)) {
      if (owners.has(dir.normalize('NFC').toLowerCase())) conflicts.add(`${dir} y ${file}`);
      dir = path.dirname(dir);
    }
  }
  if (conflicts.size) throw new Error('Colisión de destinos\n' + [...conflicts].join('\n'));
  return destinations;
}

function bytes(n) {
  if (n < 1000) return n + ' B';
  const unit = n < 1e6 ? 'KB' : 'MB';
  return `${(n / (unit === 'KB' ? 1000 : 1e6)).toFixed(2)} ${unit} (${n} B)`;
}

function change(percent) {
  if (percent == null) return 'sin datos';
  if (percent === 0) return 'sin cambio';
  return (percent > 0 ? 'reducción ' : 'aumento ') + Math.abs(percent).toFixed(1) + '%';
}

function csvCell(value) {
  return '"' + String(value ?? '').replaceAll('"', '""') + '"';
}

function writeCsv(results, options) {
  const columns = ['source', 'output', 'format', 'quality', 'originalBytes', 'optimizedBytes',
    'reductionPercent', 'width', 'height', 'wasClampedByEnlargement', 'error'];
  console.log(columns.join(','));
  for (const item of results) {
    for (const variant of item.variants ?? [{}]) {
      const row = [item.relativePath, variant.path, options.format, options.quality,
        item.originalBytes, variant.optimizedBytes, variant.reductionPercent,
        variant.width, variant.height, variant.wasClampedByEnlargement, item.error];
      console.log(row.map(csvCell).join(','));
    }
  }
}

export function createReporter(options, total) {
  const log = options.reportFormat === 'text' ? console.log : console.error;
  const quality = options.format === 'png' ? null : options.quality;
  let done = 0;

  function progress(item) {
    const label = `[${++done}/${total}] ${item.relativePath}`;
    if (item.error) {
      console.error(`❌ ${label} → ${item.error}`);
      return;
    }
    for (const v of item.variants) {
      const format = quality === null ? 'PNG sin pérdida' : `${options.format.toUpperCase()} calidad ${quality}`;
      const dimensions = `${v.width}×${v.height}` + (v.wasClampedByEnlargement ? ' (sin ampliar)' : '');
      log(`✅ ${label} → ${path.relative(options.output, v.path)} | ${format} | ${dimensions} | ${bytes(item.originalBytes)} → ${bytes(v.optimizedBytes)} | ${change(v.reductionPercent)}`);
    }
  }

  function finish(results, elapsedSeconds) {
    const ok = results.filter(item => !item.error);
    const failed = results.filter(item => item.error);
    const sum = (items, key) => items.reduce((n, item) => n + (item[key] ?? 0), 0);
    const originalBytes = sum(ok, 'originalBytes');
    const optimizedBytes = sum(ok, 'optimizedBytes');
    const summary = {
      elapsedSeconds, total, processed: ok.length, failed: failed.length,
      failedBytes: sum(failed, 'originalBytes'), variantsCreated: sum(ok, 'variantsCreated'),
      originalBytes, optimizedBytes,
      reductionPercent: originalBytes ? (originalBytes - optimizedBytes) / originalBytes * 100 : null,
      originalsDir: options.keepOriginals ? path.join(options.output, 'originals') : null,
      optimizedDir: path.join(options.output, 'optimized'),
    };
    log(`\nJammmOptimizer · ${elapsedSeconds.toFixed(2)} s · ${ok.length} procesadas · ${failed.length} fallidas (${bytes(summary.failedBytes)}) · ${summary.variantsCreated} variantes`);
    log(`Fuentes procesadas → todas las variantes | ${bytes(originalBytes)} → ${bytes(optimizedBytes)} | ${change(summary.reductionPercent)}`);
    if (summary.originalsDir) log('Originales en ' + summary.originalsDir);
    log('Resultados en ' + summary.optimizedDir);

    const effective = { ...options, quality };
    if (options.reportFormat === 'csv') writeCsv(results, effective);
    if (options.reportFormat === 'json') console.log(JSON.stringify({ options: effective, results, summary }, null, 2));
    return failed.length ? 1 : 0;
  }
  return { progress, finish };
}
