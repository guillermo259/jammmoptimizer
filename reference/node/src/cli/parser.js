import { Command, Option } from 'commander';
import { parseSizes } from '../core/planner.js';

function integer(flag, max = Number.MAX_SAFE_INTEGER) {
  return value => {
    const n = Number(value);
    if (!/^\d+$/.test(value) || n < 1 || n > max) {
      const range = max === 100 ? 'entre 1 y 100' : 'positivo';
      throw new Error(`${flag} requiere un entero ${range}.`);
    }
    return n;
  };
}

export function parseArgs(argv) {
  const cli = new Command()
    .name('jammmoptimizer')
    .description('JammmOptimizer · Convierte y comprime carpetas de imágenes.\nMide el cambio de tamaño de cada resultado y del lote completo.')
    .version('1.2.0', '-V, --version', 'Mostrar la versión')
    .helpOption('-h, --help', 'Mostrar la ayuda')
    .argument('<input>', 'Carpeta con las imágenes originales')
    .allowExcessArguments(false)
    .option('-o, --output <dir>', 'Carpeta de resultados', './resultado')
    .addOption(new Option('-f, --format <type>', 'Formato del lote')
      .choices(['webp', 'avif', 'jpeg', 'jpg', 'png']).default('webp'))
    .option('-q, --quality <number>', 'Calidad del codificador de 1 a 100. PNG la ignora', integer('--quality', 100), 75)
    .option('-w, --width <number>', 'Ancho base en píxeles, sin ampliar', integer('--width'), null)
    .option('-s, --sizes <list>', 'Escalas o anchos separados por comas', parseSizes, null)
    .option('-c, --concurrency <number>', 'Imágenes en paralelo', integer('--concurrency'), 5)
    .option('--no-keep-originals', 'Omitir la copia de los originales')
    .option('--overwrite', 'Reemplazar los destinos existentes', false)
    .addOption(new Option('--report-format <type>', 'Formato del informe')
      .choices(['text', 'csv', 'json']).default('text'))
    .addHelpText('after', `
Ejemplos
  jammmoptimizer ./fotos -f webp -q 75
  jammmoptimizer ./fotos -w 480 -s 1x,2x,3x -o ./web
  jammmoptimizer ./fotos -s 480,800,1200 --report-format csv > informe.csv

La calidad controla el codificador. El ahorro se calcula con los bytes reales.`)
    .exitOverride()
    .configureOutput({ writeErr: () => {} });

  try {
    cli.parse(argv, { from: 'user' });
  } catch (error) {
    if (error.exitCode === 0) return null;
    throw error;
  }
  const options = cli.opts();
  const [input] = cli.args;
  if (!input.trim() || !options.output.trim()) throw new Error('Indica carpetas de entrada y salida válidas.');
  if (options.format === 'jpg') options.format = 'jpeg';
  return { input, ...options };
}
