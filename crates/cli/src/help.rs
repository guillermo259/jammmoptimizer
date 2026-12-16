//! Textos de ayuda en el idioma activo. Clap fija los comentarios `///` al compilar,
//! así que aquí se sustituyen al construir el comando.
use clap::{Command, Parser};
use jammmoptimizer_core::tr;
use std::ffi::OsString;

/// Analiza argumentos con la ayuda localizada. Igual que `Parser::parse_from`.
pub fn parse_with<T: Parser>(
    args: impl IntoIterator<Item = OsString>,
    localize: impl FnOnce(Command) -> Command,
) -> T {
    let command = localize(T::command());
    match command
        .try_get_matches_from(args)
        .and_then(|matches| T::from_arg_matches(&matches))
    {
        Ok(parsed) => parsed,
        Err(error) => error.exit(),
    }
}

/// Igual que `parse_with`, pero devuelve el error para mostrarlo según el modo (`--ai`).
pub fn try_parse_with<T: Parser>(
    localize: impl FnOnce(Command) -> Command,
) -> Result<T, clap::Error> {
    let matches = localize(T::command()).try_get_matches_from(std::env::args_os())?;
    T::from_arg_matches(&matches)
}

fn help(command: Command, id: &str, es: &'static str, en: &'static str) -> Command {
    command.mut_arg(id, |arg| arg.help(tr(es, en)))
}

/// Opciones comunes de `jammm` y de los comandos heredados.
fn settings(command: Command) -> Command {
    let command = help(
        command,
        "summary",
        "Resumen JSON sin filas correctas",
        "JSON summary without successful rows",
    );
    let command = help(
        command,
        "jsonl",
        "Un evento JSON por línea durante la conversión",
        "One JSON event per line during conversion",
    );
    let command = help(
        command,
        "all",
        "Mide todas las imágenes con --estimate",
        "Measure every image with --estimate",
    );
    let command = help(
        command,
        "files",
        "Selecciona una ruta relativa a la entrada, repetible",
        "Select an input-relative path, repeatable",
    );
    let command = help(
        command,
        "exclude",
        "Excluye una ruta relativa a la entrada, repetible",
        "Exclude an input-relative path, repeatable",
    );
    let command = help(
        command,
        "resume",
        "Reanuda el lote sin reemplazar archivos",
        "Resume without replacing files",
    );
    let command = help(
        command,
        "preset",
        "Perfil de esfuerzo (fast, balanced, maximum)",
        "Effort profile (fast, balanced, maximum)",
    );
    let command = help(
        command,
        "target_size",
        "Peso objetivo por variante, ej. 150kb",
        "Target per variant, e.g. 150kb",
    );
    let command = help(
        command,
        "min_quality",
        "Calidad mínima para el peso objetivo",
        "Minimum quality for the target size",
    );
    let command = help(
        command,
        "skip_larger",
        "Omite las variantes sin ahorro",
        "Skip variants without savings",
    );
    let command = help(
        command,
        "min_saving",
        "Porcentaje de ahorro mínimo por variante",
        "Minimum savings percentage per variant",
    );
    let command = help(
        command,
        "deduplicate",
        "Omite los anchos efectivos repetidos",
        "Skip repeated effective widths",
    );
    let command = help(
        command,
        "memory_limit",
        "Presupuesto de memoria para el paralelismo, ej. 512mb",
        "Memory budget for parallelism, e.g. 512mb",
    );
    let command = help(
        command,
        "first_frame",
        "Extrae solo el primer fotograma o página",
        "Extract only the first frame or page",
    );
    let command = help(
        command,
        "ai",
        "Un objeto JSON para agentes, incluidos errores",
        "A single JSON object for agents, including errors",
    );
    let command = help(
        command,
        "capabilities",
        "Describe capacidades en JSON sin procesar imágenes",
        "Describe the capabilities as JSON without processing images",
    );
    let command = help(
        command,
        "dry_run",
        "Calcula tamaños y destinos sin escribir archivos",
        "Plan sizes and destinations without writing files",
    );
    let command = help(
        command,
        "quiet",
        "Oculta el progreso y el resumen de texto",
        "Hide progress and the text summary",
    );
    let command = help(
        command,
        "estimate",
        "Estima el ahorro codificando una muestra, sin escribir resultados",
        "Estimate the savings by encoding a sample, without writing results",
    );
    let command = help(
        command,
        "sample",
        "Imágenes de la muestra para --estimate, de 1 a 200",
        "Images in the --estimate sample, from 1 to 200",
    );
    let command = help(
        command,
        "output",
        "Carpeta de resultados [por defecto: ./resultado]",
        "Results folder [default: ./output]",
    );
    let command = help(
        command,
        "quality",
        "Calidad entre 1 y 100. Se ignora para PNG",
        "Quality from 1 to 100. Ignored for PNG",
    );
    let command = help(
        command,
        "width",
        "Ancho base en píxeles, sin ampliar",
        "Base width in pixels, never enlarged",
    );
    let command = help(
        command,
        "sizes",
        "Anchos o escalas separados por comas",
        "Comma-separated widths or scales",
    );
    let command = help(
        command,
        "concurrency",
        "Máximo de imágenes en paralelo o auto",
        "Maximum concurrent images or auto",
    );
    let command = help(
        command,
        "no_keep_originals",
        "Omitir la copia de originales",
        "Skip the copy of the originals",
    );
    let command = help(
        command,
        "overwrite",
        "Reemplazar destinos existentes",
        "Replace existing destinations",
    );
    let command = help(
        command,
        "include_generated",
        "Incluir carpetas de resultados generadas por JammmOptimizer",
        "Include result folders generated by JammmOptimizer",
    );
    help(
        command,
        "report_format",
        "Formato del informe",
        "Report format",
    )
}

/// `jammm [formato] [carpeta] [opciones]`
pub fn quick(command: Command) -> Command {
    let command = settings(command)
        .about(tr(
            "JammmOptimizer · Optimiza las imágenes de la carpeta actual y sus subcarpetas",
            "JammmOptimizer · Optimizes the images in the current folder and its subfolders",
        ))
        .after_help(tr(
            "Ejemplos\n  jammm webp -q 75 --sizes 480,800\n  jammm avif -q 60\n  jammm webp ./fotos --dry-run --ai\n  jammm webp ./fotos --estimate --sample 10\n  jammm mcp --root ./fotos\n\nMantenimiento\n  jammm doctor [--ai]\n  jammm update [--yes] [--version v1.9.0] [--force]\n  jammm uninstall [--yes]\n\nLa calidad controla el codificador. El ahorro se mide en bytes reales.",
            "Examples\n  jammm webp -q 75 --sizes 480,800\n  jammm avif -q 60\n  jammm webp ./photos --dry-run --ai\n  jammm webp ./photos --estimate --sample 10\n  jammm mcp --root ./photos\n\nMaintenance\n  jammm doctor [--ai]\n  jammm update [--yes] [--version v1.9.0] [--force]\n  jammm uninstall [--yes]\n\nQuality controls the encoder. Savings are measured in real bytes.",
        ));
    let command = command.mut_arg("format", |arg| {
        arg.help(tr(
            "Formato de salida (webp, avif, jpeg, jpg, png)",
            "Output format (webp, avif, jpeg, jpg, png)",
        ))
        .value_name(tr("FORMATO", "FORMAT"))
    });
    command.mut_arg("input", |arg| {
        arg.help(tr(
            "Carpeta de imágenes originales",
            "Folder with the original images",
        ))
        .value_name(tr("CARPETA", "FOLDER"))
    })
}

/// `jammmoptimizer <carpeta> -f formato` y `imgopt`, con la sintaxis anterior.
pub fn legacy(command: Command) -> Command {
    let command = settings(command)
        .about(tr(
            "JammmOptimizer · Convierte y comprime carpetas de imágenes",
            "JammmOptimizer · Converts and compresses image folders",
        ))
        .after_help(tr(
            "Ejemplos\n  jammmoptimizer ./fotos -f webp -q 75\n  jammmoptimizer ./fotos -w 480 -s 1x,2x,3x -o ./web\n  jammmoptimizer ./fotos -s 480,800,1200 --report-format csv > informe.csv\n\nLa calidad controla el codificador. El ahorro se mide en bytes reales.",
            "Examples\n  jammmoptimizer ./photos -f webp -q 75\n  jammmoptimizer ./photos -w 480 -s 1x,2x,3x -o ./web\n  jammmoptimizer ./photos -s 480,800,1200 --report-format csv > report.csv\n\nQuality controls the encoder. Savings are measured in real bytes.",
        ));
    let command = help(
        command,
        "format",
        "Formato del lote (webp, avif, jpeg, jpg, png)",
        "Batch format (webp, avif, jpeg, jpg, png)",
    );
    help(
        command,
        "input",
        "Carpeta de imágenes originales",
        "Folder with the original images",
    )
}
