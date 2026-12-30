// Todo el contenido visible vive aquí. Los datos salen del README y del CHANGELOG del repositorio.
// El único dato inventado es el ejemplo del informe (`weighIn`), que se marca como ilustrativo en pantalla.

export type Lang = 'es' | 'en';

export const repo = 'https://github.com/guillermo259/jammmoptimizer';
export const releases = `${repo}/releases/latest`;
export const version = '1.9.2';
export const license = 'AGPL-3.0-or-later';

type Copy = {
  htmlLang: string;
  title: string;
  description: string;
  skip: string;
  nav: { how: string; control: string; agents: string; install: string };
  navLabel: string;
  hero: {
    lines: [string, string];
    lede: string;
    cta: string;
    ctaSecondary: string;
    platforms: string;
    terminalLabel: string;
  };
  weigh: {
    kicker: string;
    heading: string;
    sampleNote: string;
    original: string;
    result: string;
    saving: string;
    savedLabel: string;
    caption: string;
    staticNote: string;
  };
  how: {
    heading: string;
    steps: { name: string; text: string }[];
    footnote: string;
  };
  control: {
    heading: string;
    lede: string;
    rows: { flag: string; text: string }[];
  };
  formats: { heading: string; items: { name: string; note: string }[] };
  agents: {
    heading: string;
    text: string;
    tools: { name: string; text: string }[];
    configLabel: string;
  };
  install: {
    heading: string;
    windowsTitle: string;
    windowsText: string;
    linuxTitle: string;
    linuxText: string;
    check: string;
    checkText: string;
    copy: string;
    copied: string;
    release: string;
  };
  footer: { tagline: string; changelog: string; issues: string; readme: string; other: string; otherHref: string; license: string };
};

export const copy: Record<Lang, Copy> = {
  es: {
    htmlLang: 'es',
    title: 'JammmOptimizer | Comprime carpetas de imágenes desde la terminal',
    description:
      'JammmOptimizer comprime carpetas completas de imágenes a WebP, AVIF, JPEG y PNG desde la terminal, con el ahorro medido en bytes reales. Funciona en tu equipo, en paralelo, y con servidor MCP para agentes de IA.',
    skip: 'Saltar al contenido',
    navLabel: 'Principal',
    nav: { how: 'Cómo funciona', control: 'Control', agents: 'Agentes', install: 'Instalar' },
    hero: {
      lines: ['Pesa cada', 'byte.'],
      lede: 'JammmOptimizer convierte y comprime carpetas completas de imágenes desde la terminal: WebP, AVIF, JPEG y PNG, con el ahorro medido en bytes reales.',
      cta: 'Descargar la última versión',
      ctaSecondary: 'Ver en GitHub',
      platforms: 'Windows x64 y Linux x86_64',
      terminalLabel: 'Ejemplo de uso',
    },
    weigh: {
      kicker: 'Informe de ejemplo',
      heading: 'El informe dice cuánto pesaba y cuánto pesa.',
      sampleNote:
        'Muestra ilustrativa con el formato del informe. No es un benchmark: el ahorro depende de cada imagen.',
      original: 'Original',
      result: 'Resultado',
      saving: 'reducción',
      savedLabel: 'Bytes ahorrados',
      caption: 'Cada variante compara los bytes del original con los del archivo generado.',
      staticNote: 'Valores finales de la muestra.',
    },
    how: {
      heading: 'Cuatro pasos, sin tocar tus originales.',
      steps: [
        {
          name: 'Escaneo',
          text: 'Recorre la carpeta y sus subcarpetas. Omite los enlaces simbólicos y los resultados de lotes anteriores.',
        },
        {
          name: 'Planificación',
          text: 'Calcula cada variante según --sizes, corrige la orientación EXIF y nunca amplía una imagen.',
        },
        {
          name: 'Procesamiento',
          text: 'Convierte varias imágenes a la vez, hasta el número de -c. Por defecto son 5.',
        },
        {
          name: 'Informe',
          text: 'Publica los archivos de cada imagen cuando todas sus variantes están listas y muestra el ahorro.',
        },
      ],
      footnote:
        'Si la configuración o los destinos tienen un problema, se detiene antes de escribir. Si falla una sola imagen, el resto del lote continúa.',
    },
    control: {
      heading: 'Mide antes de escribir. Reanuda si paras.',
      lede: 'Las opciones que más se usan en lotes grandes.',
      rows: [
        { flag: '--estimate', text: 'Estima el ahorro con una muestra, sin guardar resultados. Con --all mide cada imagen.' },
        { flag: '--target-size 150kb', text: 'Busca la calidad más alta que cabe en el peso objetivo, entre --min-quality y -q.' },
        { flag: '--dry-run', text: 'Muestra destinos y tamaños sin crear ningún archivo.' },
        { flag: '--resume', text: 'Tras Ctrl+C, repite el comando y completa solo lo pendiente.' },
        { flag: '--skip-larger', text: 'Omite las variantes que no ahorran bytes.' },
        { flag: '-c auto --memory-limit 512mb', text: 'Ajusta el paralelismo según procesadores, formato y la imagen más grande.' },
      ],
    },
    formats: {
      heading: 'Formatos',
      items: [
        { name: 'WebP', note: 'Predeterminado. Con transparencia.' },
        { name: 'AVIF', note: 'Con transparencia.' },
        { name: 'JPEG', note: 'MozJPEG. Fondo blanco donde había transparencia.' },
        { name: 'PNG', note: 'Sin pérdida. Ignora -q.' },
      ],
    },
    agents: {
      heading: 'Un agente de IA puede usarlo.',
      text: 'jammm incluye un servidor MCP local y salida JSON con --ai. El agente planifica, estima y optimiza dentro de la carpeta que le indiques.',
      tools: [
        { name: 'jammm_capabilities', text: 'Formatos y opciones disponibles.' },
        { name: 'jammm_plan', text: 'Vista previa del lote, sin escribir archivos.' },
        { name: 'jammm_estimate', text: 'Ahorro estimado con una muestra.' },
        { name: 'jammm_optimize', text: 'Ejecuta el lote y envía el progreso.' },
      ],
      configLabel: 'Configuración MCP',
    },
    install: {
      heading: 'Instalación',
      windowsTitle: 'Windows',
      windowsText: 'Incluye los ejecutables y libvips. No necesita WSL, Rust, Node.js ni permisos de administrador.',
      linuxTitle: 'Linux',
      linuxText: 'Instalador autónomo, sin sudo ni conexión a Internet. Instala jammm, jammmoptimizer e imgopt en ~/.local/bin.',
      check: 'Comprueba',
      checkText: 'jammm doctor carga libvips como lo haría una conversión y no modifica nada.',
      copy: 'Copiar',
      copied: 'Copiado',
      release: 'Descargar el instalador de la última versión',
    },
    footer: {
      tagline: 'Hecho con Rust y libvips.',
      changelog: 'Changelog',
      issues: 'Reportar un error',
      readme: 'Documentación',
      other: 'English',
      otherHref: 'en/',
      license: 'Licencia',
    },
  },
  en: {
    htmlLang: 'en',
    title: 'JammmOptimizer | Compress whole image folders from the terminal',
    description:
      'JammmOptimizer compresses whole folders of images to WebP, AVIF, JPEG and PNG from the terminal, with savings measured in real bytes. It runs on your machine, in parallel, with an MCP server for AI agents.',
    skip: 'Skip to content',
    navLabel: 'Main',
    nav: { how: 'How it works', control: 'Control', agents: 'Agents', install: 'Install' },
    hero: {
      lines: ['Weigh every', 'byte.'],
      lede: 'JammmOptimizer converts and compresses whole folders of images from the terminal: WebP, AVIF, JPEG and PNG, with savings measured in real bytes.',
      cta: 'Download the latest release',
      ctaSecondary: 'View on GitHub',
      platforms: 'Windows x64 and Linux x86_64',
      terminalLabel: 'Usage example',
    },
    weigh: {
      kicker: 'Sample report',
      heading: 'The report says what it weighed and what it weighs now.',
      sampleNote:
        'Illustrative sample in the report format. It is not a benchmark: savings depend on each image.',
      original: 'Original',
      result: 'Result',
      saving: 'reduction',
      savedLabel: 'Bytes saved',
      caption: 'Each variant compares the bytes of the original with the bytes of the generated file.',
      staticNote: 'Final values of the sample.',
    },
    how: {
      heading: 'Four steps, and your originals stay untouched.',
      steps: [
        {
          name: 'Scan',
          text: 'Walks the folder and its subfolders. Skips symlinks and the results of earlier batches.',
        },
        {
          name: 'Plan',
          text: 'Works out each variant from --sizes, fixes EXIF orientation and never upscales an image.',
        },
        {
          name: 'Process',
          text: 'Converts several images at once, up to the -c value. The default is 5.',
        },
        {
          name: 'Report',
          text: 'Publishes each image’s files when all its variants are ready, then shows the savings.',
        },
      ],
      footnote:
        'If the configuration or the destinations have a problem, it stops before writing. If a single image fails, the rest of the batch continues.',
    },
    control: {
      heading: 'Measure before writing. Resume if you stop.',
      lede: 'The options used most on large batches.',
      rows: [
        { flag: '--estimate', text: 'Estimates the savings from a sample, without saving results. With --all it measures every image.' },
        { flag: '--target-size 150kb', text: 'Finds the highest quality that fits the target weight, between --min-quality and -q.' },
        { flag: '--dry-run', text: 'Shows destinations and sizes without creating any file.' },
        { flag: '--resume', text: 'After Ctrl+C, repeat the command and it finishes only what is pending.' },
        { flag: '--skip-larger', text: 'Skips variants that do not save bytes.' },
        { flag: '-c auto --memory-limit 512mb', text: 'Tunes parallelism to processors, format and the largest image.' },
      ],
    },
    formats: {
      heading: 'Formats',
      items: [
        { name: 'WebP', note: 'Default. Supports transparency.' },
        { name: 'AVIF', note: 'Supports transparency.' },
        { name: 'JPEG', note: 'MozJPEG. White background where there was transparency.' },
        { name: 'PNG', note: 'Lossless. Ignores -q.' },
      ],
    },
    agents: {
      heading: 'An AI agent can run it.',
      text: 'jammm ships a local MCP server and JSON output with --ai. The agent plans, estimates and optimizes inside the folder you point it to.',
      tools: [
        { name: 'jammm_capabilities', text: 'Available formats and options.' },
        { name: 'jammm_plan', text: 'Batch preview, without writing files.' },
        { name: 'jammm_estimate', text: 'Estimated savings from a sample.' },
        { name: 'jammm_optimize', text: 'Runs the batch and reports progress.' },
      ],
      configLabel: 'MCP configuration',
    },
    install: {
      heading: 'Install',
      windowsTitle: 'Windows',
      windowsText: 'Includes the executables and libvips. It needs no WSL, Rust, Node.js or administrator rights.',
      linuxTitle: 'Linux',
      linuxText: 'Self-contained installer, with no sudo and no Internet connection. Installs jammm, jammmoptimizer and imgopt in ~/.local/bin.',
      check: 'Check',
      checkText: 'jammm doctor loads libvips the way a conversion would and changes nothing.',
      copy: 'Copy',
      copied: 'Copied',
      release: 'Download the latest release installer',
    },
    footer: {
      tagline: 'Built with Rust and libvips.',
      changelog: 'Changelog',
      issues: 'Report a bug',
      readme: 'Documentation',
      other: 'Español',
      otherHref: '../',
      license: 'License',
    },
  },
};

// Ejemplo ilustrativo con el formato del informe (README: "reducción 65.8%").
// 2480 KB -> 848 KB: 1 - 848/2480 = 65.8 %.
export const weighIn = {
  originalName: 'portada.jpg',
  resultName: 'portada-800w.webp',
  originalKb: 2480,
  resultKb: 848,
};

export const commands = {
  usage: 'jammm webp -q 75 --sizes 480,800',
  windows: '.\\install.ps1',
  linux: 'bash instalar-jammm.sh',
  check: 'jammm doctor',
  mcp: (lang: Lang) => `{
  "mcpServers": {
    "jammmoptimizer": {
      "command": "jammm",
      "args": ["mcp", "--root", "${lang === 'es' ? '/ruta/a/tus/imagenes' : '/path/to/your/images'}"]
    }
  }
}`,
};
