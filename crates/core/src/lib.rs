//! Motor de JammmOptimizer.
mod model;
mod options;
mod paths;
mod process;
mod vips;
use anyhow::{Context, Result};
pub use model::*;
pub use options::*;
pub use paths::OUTPUT_MARKER;

/// Carga libvips igual que una conversión y devuelve su versión.
pub fn libvips_version() -> Result<String> {
    vips::version()
}
pub use process::{Plan, Target};
use rayon::prelude::*;
use serde::Serialize;
use std::{fs, path::PathBuf, sync::Mutex, time::Instant};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedImage {
    pub relative_path: PathBuf,
    pub original_bytes: Option<u64>,
    #[serde(flatten)]
    pub plan: Option<Plan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub options: Options,
    pub results: Vec<PlannedImage>,
    pub failed: usize,
    pub variants_planned: usize,
}

type Job = (PathBuf, Option<u64>, Result<Plan>);
struct Batch {
    options: Options,
    sizes: Vec<Size>,
    pool: rayon::ThreadPool,
    jobs: Vec<Job>,
}

/// Calcula destinos y dimensiones sin crear directorios, copias ni archivos de salida.
pub fn preview(options: Options) -> Result<Preview> {
    let Batch { options, jobs, .. } = prepare(options, |_| {})?;
    let mut failed = 0;
    let mut variants_planned = 0;
    let results = jobs
        .into_iter()
        .map(|(relative_path, original_bytes, result)| {
            let (plan, error) = match result {
                Ok(plan) => {
                    variants_planned += plan.targets.len();
                    (Some(plan), None)
                }
                Err(e) => {
                    failed += 1;
                    (None, Some(format!("{e:#}")))
                }
            };
            PlannedImage {
                relative_path,
                original_bytes,
                plan,
                error,
            }
        })
        .collect();
    Ok(Preview {
        options,
        results,
        failed,
        variants_planned,
    })
}

fn prepare(mut options: Options, mut notify: impl FnMut(Progress<'_>)) -> Result<Batch> {
    let sizes = options.validate()?;
    let paths = paths::scan(&mut options)?;
    let total = paths.len();
    if total > 0 {
        vips::init()?
    }
    notify(Progress::Started { total });
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(options.concurrency.min(total.max(1)))
        .build()?;
    let jobs = pool.install(|| {
        paths
            .into_par_iter()
            .map(|path| {
                let bytes = fs::metadata(options.input.join(&path)).map(|m| m.len());
                let original = bytes.as_ref().ok().copied();
                let plan = bytes
                    .context("No se pudo leer la fuente")
                    .and_then(|_| process::prepare(&path, &options, &sizes));
                (path, original, plan)
            })
            .collect::<Vec<_>>()
    });
    paths::check(
        &options,
        jobs.iter().flat_map(|(src, _, plan)| {
            plan.iter()
                .flat_map(process::Plan::destinations)
                .map(move |file| (src.as_path(), file))
        }),
    )?;
    Ok(Batch {
        options,
        sizes,
        pool,
        jobs,
    })
}

/// Procesa el lote de forma bloqueante. El consumidor recibe eventos en serie
/// desde los trabajadores, con resultados finales ordenados por ruta.
pub fn optimize(options: Options, mut notify: impl FnMut(Progress<'_>) + Send) -> Result<Report> {
    let start = Instant::now();
    let Batch {
        options,
        sizes,
        pool,
        jobs,
    } = prepare(options, &mut notify)?;
    let total = jobs.len();
    // Marca antes de escribir para proteger también las salidas parciales
    // si el proceso se interrumpe.
    if total > 0 {
        paths::mark_output(&options)?;
    }
    let progress = Mutex::new((0, &mut notify));
    let results = pool.install(|| {
        jobs.into_par_iter()
            .map(|(relative_path, original_bytes, plan)| {
                let result = plan.and_then(|plan| {
                    process::process(
                        plan,
                        &relative_path,
                        original_bytes.unwrap_or_default(),
                        &options,
                    )
                });
                let outcome = match result {
                    Ok(data) => Outcome::Success(data),
                    Err(e) => Outcome::Failure {
                        error: format!("{e:#}"),
                    },
                };
                let row = ImageResult {
                    relative_path,
                    original_bytes,
                    outcome,
                };
                let mut state = progress.lock().unwrap();
                state.0 += 1;
                let completed = state.0;
                state.1(Progress::Image {
                    completed,
                    total,
                    result: &row,
                });
                row
            })
            .collect::<Vec<_>>()
    });
    let summary = Summary::new(&options, &results, start.elapsed().as_secs_f64());
    notify(Progress::Finished { summary: &summary });
    Ok(Report {
        options,
        sizes,
        results,
        summary,
    })
}
