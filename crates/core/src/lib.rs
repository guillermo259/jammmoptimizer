//! Motor de JammmOptimizer.
mod catalog;
pub mod i18n;
mod model;
pub use catalog::{Source, ThumbnailCache, View, catalog};

fn printable(path: PathBuf) -> PathBuf {
    if path.to_str().is_none() {
        PathBuf::from(format!("{:?}", path))
    } else {
        path
    }
}
mod options;
mod paths;
mod process;
mod resume;
mod sha256;
mod vips;
use anyhow::{Context, Result, ensure};
pub use i18n::{Lang, default_output, lang, tr};
pub use model::*;
pub use options::*;
pub use paths::OUTPUT_MARKER;
pub use sha256::sha256_hex;
pub use vips::Metadata;

/// Carga libvips igual que una conversión y devuelve su versión.
pub fn libvips_version() -> Result<String> {
    vips::version()
}
pub use process::{Plan, Target};
use rayon::prelude::*;
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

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
    pub total: usize,
    pub results: Vec<PlannedImage>,
    pub failed: usize,
    pub variants_planned: usize,
    pub deduplicated_variants: usize,
}

fn check_cancel(cancel: &AtomicBool) -> Result<()> {
    ensure!(
        !cancel.load(Ordering::Relaxed),
        msg!("Operación cancelada", "Operation cancelled")
    );
    Ok(())
}

type Job = (PathBuf, Option<u64>, Result<Plan>);
struct Batch {
    options: Options,
    sizes: Vec<Size>,
    pool: rayon::ThreadPool,
    jobs: Vec<Job>,
    conflict: Option<String>,
}

/// Calcula destinos y dimensiones sin crear directorios, copias ni archivos de salida.
pub fn preview(options: Options) -> Result<Preview> {
    preview_with(options, &AtomicBool::new(false))
}
pub fn preview_with(options: Options, cancel: &AtomicBool) -> Result<Preview> {
    let Batch { options, jobs, .. } = prepare(options, false, cancel, |_| {})?;
    let mut failed = 0;
    let total = jobs.len();
    let mut variants_planned = 0;
    let mut deduplicated_variants = 0;
    let results = jobs
        .into_iter()
        .filter_map(|(relative_path, original_bytes, result)| {
            let (plan, error) = match result {
                Ok(plan) => {
                    variants_planned += plan.targets.len();
                    deduplicated_variants += plan.deduplicated_variants;
                    if options.summary_only {
                        return None;
                    }
                    (Some(plan), None)
                }
                Err(e) => {
                    failed += 1;
                    (None, Some(format!("{e:#}")))
                }
            };
            Some(PlannedImage {
                relative_path,
                original_bytes,
                plan,
                error,
            })
        })
        .collect();
    Ok(Preview {
        total,
        options,
        results,
        failed,
        variants_planned,
        deduplicated_variants,
    })
}

fn prepare(
    mut options: Options,
    estimating: bool,
    cancel: &AtomicBool,
    mut notify: impl FnMut(Progress<'_>),
) -> Result<Batch> {
    let sizes = options.validate()?;
    let paths = paths::scan(&mut options, cancel)?;
    let total = paths.len();
    if total > 0 {
        vips::init()?
    }
    notify(Progress::Started { total });
    let available = std::thread::available_parallelism().map_or(1, usize::from);
    if options.auto_concurrency {
        options.concurrency = available.min(if options.format == Format::Avif { 2 } else { 8 });
    }
    let mut pool = rayon::ThreadPoolBuilder::new()
        .num_threads(
            options
                .concurrency
                .min(total.max(1))
                .min(available.saturating_mul(2)),
        )
        .build()?;
    let mut jobs = pool.install(|| {
        paths
            .into_par_iter()
            .map(|path| {
                check_cancel(cancel)?;
                let source = catalog::SourceVersion::read(&options.input.join(&path));
                let original = source.as_ref().ok().map(|v| v.bytes);
                let plan = source
                    .context(i18n::tr(
                        "No se pudo leer la fuente",
                        "Could not read the source",
                    ))
                    .and_then(|version| process::prepare(&path, &options, &sizes, version));
                // Preserve native paths for I/O. A failed path must still be printable in JSON.
                let path = printable(path);
                Ok((path, original, plan))
            })
            .collect::<Result<Vec<_>>>()
    })?;
    // Conservative per-worker budget for decoded source and codec workspace.
    if let Some(limit) = options.memory_limit {
        let largest = jobs
            .iter()
            .filter_map(|(_, _, r)| r.as_ref().ok())
            .map(|p| {
                let pixels = u64::from(p.width) * u64::from(p.metadata.height);
                if options.format == Format::Avif {
                    64 * 1024 * 1024 + pixels * 16
                } else {
                    16 * 1024 * 1024 + pixels * 8
                }
            })
            .max()
            .unwrap_or(1);
        let workers = (limit / largest).max(1) as usize;
        if workers < pool.current_num_threads() {
            pool = rayon::ThreadPoolBuilder::new()
                .num_threads(workers)
                .build()?;
        }
    }
    options.concurrency = pool.current_num_threads();
    let check = paths::check(
        &options,
        cancel,
        jobs.iter().flat_map(|(src, _, plan)| {
            plan.iter()
                .flat_map(process::Plan::destinations)
                .map(move |file| (src.as_path(), file))
        }),
    );
    check_cancel(cancel)?;
    let conflict = if estimating {
        check.err().map(|e| format!("{e:#}"))
    } else {
        check?;
        resume::validate(&options)?;
        if options.resume {
            for (path, _, plan) in &mut jobs {
                check_cancel(cancel)?;
                if let Ok(plan) = plan {
                    resume::pending(&options, path, plan)?;
                }
            }
        }
        None
    };
    Ok(Batch {
        conflict,
        options,
        sizes,
        pool,
        jobs,
    })
}

/// Procesa el lote de forma bloqueante. El consumidor recibe eventos en serie
/// desde los trabajadores, con resultados finales ordenados por ruta.
pub fn optimize(options: Options, notify: impl FnMut(Progress<'_>) + Send) -> Result<Report> {
    optimize_with(options, &AtomicBool::new(false), notify)
}

/// Igual que [`optimize`], pero se puede cancelar desde otro hilo activando `cancel`.
///
/// Se comprueba la señal durante el escaneo, la planificación y entre codificaciones.
/// Una vez iniciada la publicación de una imagen se termina ese grupo de archivos.
pub fn optimize_with(
    options: Options,
    cancel: &AtomicBool,
    mut notify: impl FnMut(Progress<'_>) + Send,
) -> Result<Report> {
    let start = Instant::now();
    if cancel.load(Ordering::Relaxed) {
        // Preserve the pre-cancelled report contract (count paths, never decode).
        let mut options = options;
        let sizes = options.validate()?;
        let skipped = paths::scan(&mut options, &AtomicBool::new(false))?.len();
        let summary = Summary::new(&options, &[], skipped, start.elapsed().as_secs_f64());
        notify(Progress::Finished { summary: &summary });
        return Ok(Report {
            options,
            sizes,
            summary,
            results: vec![],
        });
    }
    let Batch {
        options,
        sizes,
        pool,
        jobs,
        ..
    } = prepare(options, false, cancel, &mut notify)?;
    let total = jobs.len();
    // Marca antes de escribir para proteger también las salidas parciales
    // si el proceso se interrumpe. Un lote cancelado antes de empezar no escribe nada.
    if jobs.iter().any(|(_, _, plan)| plan.is_ok()) && !cancel.load(Ordering::Relaxed) {
        paths::mark_output(&options)?;
    }
    let progress = Mutex::new((0, &mut notify, Summary::new(&options, &[], 0, 0.)));
    let results = pool.install(|| {
        jobs.into_par_iter()
            .filter_map(|(relative_path, original_bytes, plan)| {
                if cancel.load(Ordering::Relaxed) {
                    return None;
                }
                let result = plan.and_then(|plan| {
                    process::process(
                        plan,
                        &relative_path,
                        original_bytes.unwrap_or_default(),
                        &options,
                        cancel,
                    )
                });
                if result.is_err() && cancel.load(Ordering::Relaxed) {
                    return None;
                }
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
                state.2.record(&row);
                state.0 += 1;
                let completed = state.0;
                state.1(Progress::Image {
                    completed,
                    total,
                    result: &row,
                });
                (!options.summary_only || matches!(row.outcome, Outcome::Failure { .. }))
                    .then_some(row)
            })
            .collect::<Vec<_>>()
    });
    let (completed, _, mut summary) = progress.into_inner().unwrap();
    summary.elapsed_seconds = start.elapsed().as_secs_f64();
    summary.total = total;
    summary.skipped = total - completed;
    summary.cancelled = summary.skipped > 0;
    summary.finish();
    notify(Progress::Finished { summary: &summary });
    Ok(Report {
        options,
        sizes,
        results,
        summary,
    })
}

/// Máximo de imágenes que puede codificar una estimación.
pub const MAX_SAMPLE: usize = 200;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SampledImage {
    pub relative_path: PathBuf,
    pub original_bytes: u64,
    pub optimized_bytes: u64,
    pub variants: usize,
    pub measurements: Vec<Variant>,
    pub reduction_percent: f64,
}

/// Imagen de la muestra que no se pudo codificar.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleError {
    pub relative_path: PathBuf,
    pub error: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Estimate {
    pub options: Options,
    /// Imágenes con un plan válido.
    pub total_images: usize,
    /// Imágenes cuyo plan falló y que no entran en la estimación.
    pub failed: usize,
    pub variants_planned: usize,
    pub deduplicated_variants: usize,
    pub total_original_bytes: u64,
    pub sample_requested: usize,
    pub sampled_images: usize,
    pub sample_failed: usize,
    /// Qué imágenes de la muestra fallaron y por qué. Un fallo hace la estimación parcial.
    pub sample_errors: Vec<SampleError>,
    pub plan_errors: Vec<SampleError>,
    pub output_conflict: Option<String>,
    pub sample_original_bytes: u64,
    pub sample_optimized_bytes: u64,
    /// Parte de los bytes originales que cubre la muestra, de 0 a 1.
    pub sample_fraction: Option<f64>,
    pub low_coverage: bool,
    /// `true` si se codificaron todas las imágenes: el resultado coincide con el de `optimize`.
    pub exact: bool,
    pub estimated_optimized_bytes: Option<u64>,
    pub estimated_reduction_percent: Option<f64>,
    pub sample: Vec<SampledImage>,
}

impl Estimate {
    /// `false` si falló algún plan o alguna imagen de la muestra: el resultado es parcial.
    pub fn succeeded(&self) -> bool {
        self.failed == 0 && self.sample_failed == 0
    }
}

/// Posiciones repartidas de forma uniforme y determinista dentro de `total` elementos.
fn pick_indices(total: usize, wanted: usize) -> Vec<usize> {
    if wanted >= total {
        return (0..total).collect();
    }
    (0..wanted)
        .map(|i| (2 * i + 1) * total / (2 * wanted))
        .collect()
}

/// Estima el ahorro codificando una muestra de imágenes en una carpeta temporal.
///
/// No escribe en la carpeta de salida ni crea marcadores. Con una muestra que cubre todo el
/// lote el resultado es exacto. En otro caso extrapola la proporción medida a los bytes
/// originales totales, y el error depende de cuánto se parezcan las imágenes entre sí.
pub fn estimate(options: Options, sample: usize) -> Result<Estimate> {
    estimate_with(options, Some(sample), &AtomicBool::new(false))
}
/// None means an exhaustive, cancellable measurement.
pub fn estimate_with(
    options: Options,
    sample: Option<usize>,
    cancel: &AtomicBool,
) -> Result<Estimate> {
    ensure!(
        !options.resume,
        msg!(
            "La estimación no admite reanudación",
            "Estimation does not support resume"
        )
    );
    ensure!(
        sample.is_none() || (1..=MAX_SAMPLE).contains(&sample.unwrap_or_default()),
        msg!(
            "--sample requiere un entero entre 1 y {MAX_SAMPLE}",
            "--sample requires an integer from 1 to {MAX_SAMPLE}"
        )
    );
    let Batch {
        options,
        pool,
        jobs,
        conflict,
        ..
    } = prepare(options, true, cancel, |_| {})?;
    let sample = sample.unwrap_or(jobs.len());
    let plan_errors = jobs
        .iter()
        .filter_map(|(path, _, r)| {
            r.as_ref().err().map(|e| SampleError {
                relative_path: path.clone(),
                error: format!("{e:#}"),
            })
        })
        .collect();
    let planned: Vec<(&PathBuf, u64, &Plan)> = jobs
        .iter()
        .filter_map(|(path, bytes, plan)| {
            plan.as_ref()
                .ok()
                .map(|plan| (path, bytes.unwrap_or_default(), plan))
        })
        .collect();
    let failed = jobs.len() - planned.len();
    let total_original_bytes: u64 = planned.iter().map(|(_, bytes, _)| bytes).sum();
    let variants_planned: usize = planned.iter().map(|(_, _, plan)| plan.targets.len()).sum();
    // Group by codec, byte order of magnitude and pixel count. Give each
    // represented group a slot before adding more samples to large groups.
    let mut strata = std::collections::BTreeMap::new();
    let mut keys = Vec::new();
    for (index, (_, bytes, plan)) in planned.iter().enumerate() {
        let pixels = u64::from(plan.width) * u64::from(plan.metadata.height);
        let key = (
            plan.metadata.format,
            bytes.max(&1).ilog2() / 2,
            pixels.ilog2() / 2,
        );
        keys.push(key);
        let (indices, volume, _) = strata.entry(key).or_insert((Vec::new(), 0u64, 0usize));
        indices.push(index);
        *volume += bytes;
    }
    let mut picks = vec![];
    if sample >= planned.len() {
        picks.extend(0..planned.len());
    } else {
        for _ in 0..sample {
            let Some((_, _, count)) = strata
                .values_mut()
                .filter(|(rows, _, count)| *count < rows.len())
                .max_by_key(|(_, bytes, count)| (*count == 0, *bytes / (*count as u64 + 1)))
            else {
                break;
            };
            *count += 1;
        }
        for (group, _, count) in strata.values() {
            picks.extend(
                pick_indices(group.len(), *count)
                    .into_iter()
                    .map(|i| group[i]),
            );
        }
        picks.sort_unstable();
    }
    let scratch = tempfile::tempdir().context(i18n::tr(
        "No se pudo crear una carpeta temporal",
        "Could not create a temporary folder",
    ))?;
    let mut sampled = vec![];
    let mut sample_errors = vec![];
    let mut ratios = std::collections::BTreeMap::new();
    let mut sample_original_bytes = 0u64;
    let mut sample_optimized_bytes = 0u64;
    for group in picks.chunks(256) {
        let rows: Vec<std::result::Result<SampledImage, SampleError>> = pool.install(|| {
            group
                .par_iter()
                .map(|&index| {
                    let (path, original_bytes, plan) = planned[index];
                    let (_, measurements) = process::render(
                        plan,
                        &options.input.join(path),
                        original_bytes,
                        &options,
                        Some(scratch.path()),
                        cancel,
                    )
                    .map_err(|e| SampleError {
                        relative_path: path.clone(),
                        error: format!("{e:#}"),
                    })?;
                    let kept = measurements.iter().filter(|v| !v.omitted).count();
                    let optimized_bytes = if kept == 0 {
                        original_bytes
                    } else {
                        measurements
                            .iter()
                            .filter(|v| !v.omitted)
                            .map(|v| v.optimized_bytes)
                            .sum()
                    };
                    Ok(SampledImage {
                        relative_path: path.clone(),
                        original_bytes,
                        optimized_bytes,
                        variants: kept,
                        measurements: if options.summary_only {
                            vec![]
                        } else {
                            measurements
                        },
                        reduction_percent: reduction(original_bytes, optimized_bytes),
                    })
                })
                .collect()
        });
        check_cancel(cancel)?;
        for (&index, row) in group.iter().zip(rows) {
            match row {
                Ok(image) => {
                    let (input, output) = ratios.entry(keys[index]).or_insert((0u64, 0u64));
                    *input += image.original_bytes;
                    *output += image.optimized_bytes;
                    sample_original_bytes += image.original_bytes;
                    sample_optimized_bytes += image.optimized_bytes;
                    if !options.summary_only {
                        sampled.push(image);
                    }
                }
                Err(error) => sample_errors.push(error),
            }
        }
    }
    check_cancel(cancel)?;
    let sample_failed = sample_errors.len();
    let sampled_images = picks.len() - sample_failed;
    let exact = failed == 0 && !planned.is_empty() && sampled_images == planned.len();
    let estimated_optimized_bytes = (sample_original_bytes > 0).then(|| {
        if exact {
            sample_optimized_bytes
        } else {
            strata
                .iter()
                .map(|(key, (_, volume, _))| {
                    let (input, output) = ratios
                        .get(key)
                        .copied()
                        .unwrap_or((sample_original_bytes, sample_optimized_bytes));
                    (*volume as f64 * output as f64 / input as f64).round() as u64
                })
                .sum()
        }
    });
    Ok(Estimate {
        total_images: planned.len(),
        failed,
        variants_planned,
        deduplicated_variants: planned
            .iter()
            .map(|(_, _, plan)| plan.deduplicated_variants)
            .sum(),
        total_original_bytes,
        sample_requested: sample,
        sampled_images,
        sample_failed,
        sample_errors,
        plan_errors,
        output_conflict: conflict,
        sample_original_bytes,
        sample_optimized_bytes,
        low_coverage: ratios.len() < strata.len()
            || sample_original_bytes.saturating_mul(10) < total_original_bytes,
        sample_fraction: (total_original_bytes > 0)
            .then(|| sample_original_bytes as f64 / total_original_bytes as f64),
        exact,
        estimated_reduction_percent: estimated_optimized_bytes
            .filter(|_| total_original_bytes > 0)
            .map(|bytes| reduction(total_original_bytes, bytes)),
        estimated_optimized_bytes,
        sample: sampled,
        options,
    })
}
