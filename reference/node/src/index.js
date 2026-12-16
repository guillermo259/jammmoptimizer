import { parseArgs } from './cli/parser.js';
import { scan, checkDestinations } from './core/scanner.js';
import { prepareImage, processImage } from './core/processor.js';
import { runWithConcurrency } from './core/scheduler.js';
import { collectDestinations, createReporter } from './reporting/reporter.js';

export async function main(argv = process.argv.slice(2)) {
  const started = performance.now();
  const parsed = parseArgs(argv);
  if (!parsed) return 0;
  const { input, output, paths } = await scan(parsed);
  const options = { ...parsed, input, output };
  const reporter = createReporter(options, paths.length);

  const prepared = await runWithConcurrency(paths, options.concurrency,
    file => prepareImage(file, options));
  const plans = prepared.filter(item => !item.error).map(item => item.value);
  await checkDestinations(collectDestinations(plans), options);

  const results = await runWithConcurrency(prepared, options.concurrency, async (item, index) => {
    let result;
    try {
      if (item.error) throw item.error;
      result = await processImage(item.value, options);
    } catch (error) {
      result = {
        relativePath: paths[index],
        originalBytes: item.value?.originalBytes ?? error.originalBytes ?? null,
        error: error.message,
      };
    }
    reporter.progress(result);
    return result;
  });
  const rows = results.map(item => {
    if (item.error) throw item.error;
    return item.value;
  });
  return reporter.finish(rows, (performance.now() - started) / 1000);
}
