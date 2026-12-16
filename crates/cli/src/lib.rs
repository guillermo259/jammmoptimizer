mod agent;
mod doctor;
mod maintenance;
mod mcp;
mod report;
use anyhow::Result;
use clap::{Args, Parser, ValueEnum};
use jammmoptimizer_core::{Format, Options, optimize};
use std::{path::PathBuf, process::ExitCode};

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Mode {
    Text,
    Csv,
    Json,
}

#[derive(Parser)]
#[command(
    version,
    about = "JammmOptimizer · Convierte y comprime carpetas de imágenes",
    args_override_self = true,
    after_help = "Ejemplos\n  jammmoptimizer ./fotos -f webp -q 75\n  jammmoptimizer ./fotos -w 480 -s 1x,2x,3x -o ./web\n  jammmoptimizer ./fotos -s 480,800,1200 --report-format csv > informe.csv\n\nLa calidad controla el codificador. El ahorro se mide en bytes reales."
)]
struct Cli {
    /// Carpeta de imágenes originales
    input: PathBuf,
    /// Formato del lote (webp, avif, jpeg, jpg, png)
    #[arg(short, long, default_value = "webp")]
    format: Format,
    #[command(flatten)]
    settings: Settings,
}

#[derive(Parser)]
#[command(
    version,
    about = "JammmOptimizer · Optimiza las imágenes de la carpeta actual y sus subcarpetas",
    after_help = "Ejemplos\n  jammm webp -q 75 --sizes 480,800\n  jammm avif -q 60\n  jammm webp ./fotos --dry-run --ai\n  jammm webp ./fotos --estimate --sample 10\n  jammm mcp --root ./fotos\n\nMantenimiento\n  jammm doctor [--ai]\n  jammm update [--yes] [--version v1.5.0] [--force]\n  jammm uninstall [--yes]\n\nLa calidad controla el codificador. El ahorro se mide en bytes reales."
)]
struct Quick {
    /// Formato de salida (webp, avif, jpeg, jpg, png)
    #[arg(value_name = "FORMATO", default_value = "webp")]
    format: Format,
    /// Carpeta de imágenes originales
    #[arg(value_name = "CARPETA", default_value = ".")]
    input: PathBuf,
    #[command(flatten)]
    settings: Settings,
}

#[derive(Args)]
struct Settings {
    /// Un objeto JSON para agentes, incluidos errores
    #[arg(long)]
    ai: bool,
    /// Describe capacidades en JSON sin procesar imágenes
    #[arg(long)]
    capabilities: bool,
    /// Calcula tamaños y destinos sin escribir archivos
    #[arg(long)]
    dry_run: bool,
    /// Oculta el progreso y el resumen de texto
    #[arg(long)]
    quiet: bool,
    /// Estima el ahorro codificando una muestra, sin escribir resultados
    #[arg(long)]
    estimate: bool,
    /// Imágenes de la muestra para --estimate, de 1 a 200
    #[arg(long, default_value_t = 5)]
    sample: usize,
    /// Carpeta de resultados
    #[arg(short, long, default_value = "./resultado")]
    output: PathBuf,
    /// Calidad entre 1 y 100. Se ignora para PNG
    #[arg(short, long, default_value_t = 75)]
    quality: u8,
    /// Ancho base en píxeles, sin ampliar
    #[arg(short, long)]
    width: Option<u32>,
    /// Anchos o escalas separados por comas
    #[arg(short, long)]
    sizes: Option<String>,
    /// Máximo de imágenes en paralelo
    #[arg(short, long, default_value_t = 5)]
    concurrency: usize,
    /// Omitir la copia de originales
    #[arg(long)]
    no_keep_originals: bool,
    /// Reemplazar destinos existentes
    #[arg(long)]
    overwrite: bool,
    /// Incluir carpetas de resultados generadas por JammmOptimizer
    #[arg(long)]
    include_generated: bool,
    /// Formato del informe
    #[arg(long, value_enum, default_value = "text")]
    report_format: Mode,
}

fn run(input: PathBuf, format: Format, cli: Settings) -> Result<ExitCode> {
    if cli.capabilities {
        agent::emit(&agent::capabilities())?;
        return Ok(ExitCode::SUCCESS);
    }
    let mode = cli.report_format;
    anyhow::ensure!(
        !(mode == Mode::Csv && (cli.ai || cli.dry_run)),
        "CSV solo está disponible al procesar sin --ai"
    );
    let opts = Options {
        input,
        output: cli.output,
        format,
        quality: cli.quality,
        width: cli.width,
        sizes: cli.sizes,
        concurrency: cli.concurrency,
        keep_originals: !cli.no_keep_originals,
        overwrite: cli.overwrite,
        include_generated: cli.include_generated,
    };
    if cli.estimate {
        anyhow::ensure!(
            !cli.dry_run && mode != Mode::Csv,
            "--estimate no se combina con --dry-run ni con CSV"
        );
        let estimate = jammmoptimizer_core::estimate(opts, cli.sample)?;
        if cli.ai || mode == Mode::Json {
            agent::emit(&agent::estimated(&estimate))?
        } else {
            report::estimate(&estimate, cli.quiet)
        }
        return Ok(if estimate.failed == 0 {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        });
    }
    if cli.dry_run {
        let plan = jammmoptimizer_core::preview(opts)?;
        if cli.ai || mode == Mode::Json {
            agent::emit(&agent::planned(&plan))?
        } else {
            report::plan(&plan, cli.quiet)
        }
        return Ok(if plan.failed == 0 {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        });
    }
    let report = optimize(opts, |event| {
        if !cli.ai && !cli.quiet {
            report::progress(event, mode, format, cli.quality)
        } else if !cli.ai
            && let jammmoptimizer_core::Progress::Image { result, .. } = event
            && let jammmoptimizer_core::Outcome::Failure { error } = &result.outcome
        {
            eprintln!("{} · {error}", result.relative_path.display());
        }
    })?;
    if cli.ai {
        agent::emit(&agent::completed(&report))?
    } else {
        report::write(&report, mode)?;
    }
    Ok(if report.summary.failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

pub fn main() -> ExitCode {
    execute(Cli::try_parse().map(|cli| (cli.input, cli.format, cli.settings)))
}

pub fn quick() -> ExitCode {
    match std::env::args_os()
        .nth(1)
        .as_deref()
        .and_then(|a| a.to_str())
    {
        Some("mcp") => return mcp::main(),
        Some("doctor") => return doctor::main(),
        Some("update") => return maintenance::update::main(),
        Some("uninstall") => return maintenance::uninstall::main(),
        _ => {}
    }
    execute(Quick::try_parse().map(|cli| (cli.input, cli.format, cli.settings)))
}

fn execute(parsed: Result<(PathBuf, Format, Settings), clap::Error>) -> ExitCode {
    let ai = std::env::args_os()
        .skip(1)
        .take_while(|a| a != "--")
        .any(|a| a == "--ai");
    let (input, format, settings) = match parsed {
        Ok(args) => args,
        Err(e) => {
            if ai && e.use_stderr() {
                let _ = agent::emit(&agent::error(&e.to_string()));
                return ExitCode::FAILURE;
            }
            let _ = e.print();
            return if e.use_stderr() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            };
        }
    };
    run(input, format, settings).unwrap_or_else(|e| {
        if ai {
            let _ = agent::emit(&agent::error(&format!("{e:#}")));
        } else {
            eprintln!("JammmOptimizer · {e:#}");
        }
        ExitCode::FAILURE
    })
}
