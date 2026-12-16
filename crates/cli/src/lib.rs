mod agent;
mod doctor;
mod help;
mod maintenance;
mod mcp;
mod report;
use anyhow::Result;
use clap::{Args, Parser, ValueEnum};
use jammmoptimizer_core::{Format, Options, msg, optimize_with};
mod interrupt;
use std::{path::PathBuf, process::ExitCode};

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Mode {
    Text,
    Csv,
    Json,
}

#[derive(Parser)]
#[command(version, args_override_self = true)]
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
#[command(version)]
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
    #[arg(long, requires = "estimate")]
    sample: Option<usize>,
    #[arg(long, requires = "estimate", conflicts_with = "sample")]
    all: bool,
    #[arg(long)]
    summary: bool,
    #[arg(long,conflicts_with_all=["ai","estimate","dry_run","summary","report_format"])]
    jsonl: bool,
    #[arg(long = "file")]
    files: Vec<PathBuf>,
    #[arg(long)]
    exclude: Vec<PathBuf>,
    /// Carpeta de resultados
    #[arg(short, long)]
    output: Option<PathBuf>,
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
    #[arg(short, long, default_value = "5")]
    concurrency: String,
    #[arg(long, value_parser=parse_bytes)]
    memory_limit: Option<u64>,
    #[arg(long)]
    deduplicate: bool,
    #[arg(long, default_value = "maximum")]
    preset: jammmoptimizer_core::Preset,
    #[arg(long,value_parser=parse_bytes)]
    target_size: Option<u64>,
    #[arg(long)]
    min_quality: Option<u8>,
    #[arg(long)]
    skip_larger: bool,
    #[arg(long)]
    min_saving: Option<f64>,
    /// Omitir la copia de originales
    #[arg(long)]
    no_keep_originals: bool,
    /// Reemplazar destinos existentes
    #[arg(long)]
    overwrite: bool,
    /// Incluir carpetas de resultados generadas por JammmOptimizer
    #[arg(long)]
    include_generated: bool,
    #[arg(long)]
    first_frame: bool,
    #[arg(long,conflicts_with_all=["overwrite","estimate"])]
    resume: bool,
    /// Formato del informe
    #[arg(long, value_enum, default_value = "text")]
    report_format: Mode,
}

fn parse_bytes(value: &str) -> Result<u64, String> {
    let value = value.to_ascii_lowercase();
    let (digits, scale) = [
        ("gb", 1_000_000_000),
        ("mb", 1_000_000),
        ("kb", 1000),
        ("mib", 1048576),
        ("kib", 1024),
        ("b", 1),
    ]
    .into_iter()
    .find_map(|(suffix, n)| value.strip_suffix(suffix).map(|s| (s, n)))
    .unwrap_or((&value, 1));
    digits
        .parse::<u64>()
        .ok()
        .and_then(|v| v.checked_mul(scale))
        .filter(|v| *v > 0)
        .ok_or_else(|| {
            jammmoptimizer_core::tr(
                "Usa bytes, KB, MB o GB positivos",
                "Use positive bytes, KB, MB or GB",
            )
            .to_owned()
        })
}

fn run(input: PathBuf, format: Format, cli: Settings) -> Result<ExitCode> {
    if cli.capabilities {
        agent::emit(&agent::capabilities())?;
        return Ok(ExitCode::SUCCESS);
    }
    let mode = cli.report_format;
    anyhow::ensure!(
        !(mode == Mode::Csv && (cli.ai || cli.dry_run)),
        msg!(
            "CSV solo está disponible al procesar sin --ai",
            "CSV is only available when processing without --ai"
        )
    );
    anyhow::ensure!(
        !(cli.summary && mode == Mode::Csv),
        msg!("El resumen no admite CSV", "Summary does not support CSV")
    );
    let cancel = interrupt::install();
    let opts = Options {
        input,
        output: cli
            .output
            .unwrap_or_else(jammmoptimizer_core::default_output),
        format,
        quality: cli.quality,
        width: cli.width,
        sizes: cli.sizes,
        concurrency: if cli.concurrency == "auto" {
            5
        } else {
            cli.concurrency
                .parse()
                .map_err(|_| {
                    msg!(
                        "Usa un entero positivo o auto",
                        "Use a positive integer or auto"
                    )
                })
                .map_err(anyhow::Error::msg)?
        },
        auto_concurrency: cli.concurrency == "auto",
        memory_limit: cli.memory_limit,
        deduplicate: cli.deduplicate,
        preset: cli.preset,
        target_size: cli.target_size,
        min_quality: cli.min_quality,
        skip_larger: cli.skip_larger,
        min_saving: cli.min_saving,
        keep_originals: !cli.no_keep_originals,
        overwrite: cli.overwrite,
        include_generated: cli.include_generated,
        first_frame: cli.first_frame,
        resume: cli.resume,
        files: (!cli.files.is_empty()).then_some(cli.files),
        exclude: cli.exclude,
        summary_only: cli.summary
            || cli.jsonl
            || (mode == Mode::Text && !cli.ai && !cli.estimate && !cli.dry_run),
    };
    if cli.estimate {
        anyhow::ensure!(
            !cli.dry_run && mode != Mode::Csv,
            msg!(
                "--estimate no se combina con --dry-run ni con CSV",
                "--estimate cannot be combined with --dry-run or CSV"
            )
        );
        let sample = if cli.all {
            None
        } else {
            Some(cli.sample.unwrap_or(5))
        };
        let estimate = jammmoptimizer_core::estimate_with(opts, sample, cancel)?;
        if cli.summary {
            agent::emit(&agent::estimated_summary(&estimate))?
        } else if cli.ai || mode == Mode::Json {
            agent::emit(&agent::estimated(&estimate))?
        } else {
            report::estimate(&estimate, cli.quiet)
        }
        return Ok(if estimate.succeeded() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        });
    }
    if cli.dry_run {
        let plan = jammmoptimizer_core::preview_with(opts, cancel)?;
        if cli.summary {
            agent::emit(&agent::planned_summary(&plan))?
        } else if cli.ai || mode == Mode::Json {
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
    let mut stream_error = None;
    let report = optimize_with(opts, cancel, |event| {
        if cli.jsonl {
            if let Err(e) = serde_json::to_value(event)
                .map_err(anyhow::Error::from)
                .and_then(|value| agent::emit(&value))
            {
                stream_error = Some(e);
                cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            return;
        }
        if cli.summary {
            return;
        }
        if !cli.ai && !cli.quiet {
            report::progress(event, mode, format, cli.quality)
        } else if !cli.ai
            && let jammmoptimizer_core::Progress::Image { result, .. } = event
            && let jammmoptimizer_core::Outcome::Failure { error } = &result.outcome
        {
            eprintln!("{} · {error}", result.relative_path.display());
        }
    })?;
    if let Some(e) = stream_error {
        return Err(e);
    }
    if cli.summary {
        agent::emit(&agent::completed_summary(&report))?
    } else if cli.ai {
        agent::emit(&agent::completed(&report))?
    } else {
        report::write(&report, mode)?;
    }
    Ok(if report.summary.failed == 0 && !report.summary.cancelled {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

pub fn main() -> ExitCode {
    execute(
        help::try_parse_with::<Cli>(help::legacy).map(|cli| (cli.input, cli.format, cli.settings)),
    )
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
    execute(
        help::try_parse_with::<Quick>(help::quick).map(|cli| (cli.input, cli.format, cli.settings)),
    )
}

fn execute(parsed: Result<(PathBuf, Format, Settings), clap::Error>) -> ExitCode {
    let ai = std::env::args_os()
        .skip(1)
        .take_while(|a| a != "--")
        .any(|a| a == "--ai" || a == "--summary" || a == "--jsonl");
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
