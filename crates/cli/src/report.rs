use crate::Mode;
use anyhow::Result;
use jammmoptimizer_core::{Format, Outcome, Progress, Report, msg, tr};
use serde::Serialize;
use std::io;

pub fn plan(p: &jammmoptimizer_core::Preview, quiet: bool) {
    for item in &p.results {
        if let Some(error) = &item.error {
            eprintln!("{} · {error}", item.relative_path.display());
        }
        if !quiet && let Some(plan) = &item.plan {
            if let Some(dest) = &plan.original {
                println!("{}", msg!("Copia → {}", "Copy → {}", dest.display()));
            }
            for target in &plan.targets {
                println!(
                    "{} → {} ({} px)",
                    item.relative_path.display(),
                    target.dest.display(),
                    target.planned_width
                );
            }
        }
    }
    if !quiet {
        println!(
            "{}",
            msg!(
                "Simulación sin escritura · {} imágenes · {} variantes previstas · {} fallidas",
                "Dry run, nothing written · {} images · {} variants planned · {} failed",
                p.total,
                p.variants_planned,
                p.failed
            )
        );
    }
}

pub fn estimate(e: &jammmoptimizer_core::Estimate, quiet: bool) {
    if e.failed > 0 {
        eprintln!(
            "{}",
            msg!(
                "{} imágenes con un plan fallido no entran en la estimación.",
                "{} images with a failed plan are not part of the estimate.",
                e.failed
            )
        );
    }
    if let Some(conflict) = &e.output_conflict {
        eprintln!("{conflict}");
    }
    for error in e.plan_errors.iter().chain(&e.sample_errors) {
        eprintln!("{} · {}", error.relative_path.display(), error.error);
    }
    if quiet {
        return;
    }
    println!(
        "{}",
        msg!(
            "Estimación sin escritura · {} imágenes · {} variantes previstas · {} fallidas",
            "Estimate, nothing written · {} images · {} variants planned · {} failed",
            e.total_images,
            e.variants_planned,
            e.failed
        )
    );
    let coverage = match e.sample_fraction {
        Some(fraction) => {
            let share = fraction * 100.;
            msg!(
                "{share:.1}% de los bytes originales",
                "{share:.1}% of the original bytes"
            )
        }
        None => tr("sin datos", "no data").into(),
    };
    println!(
        "{}",
        msg!(
            "Muestra: {} de {} imágenes ({} fallidas) · {}",
            "Sample: {} of {} images ({} failed) · {}",
            e.sampled_images,
            e.total_images,
            e.sample_failed,
            coverage
        )
    );
    for image in &e.sample {
        println!(
            "{} · {} → {} · {}",
            image.relative_path.display(),
            bytes(image.original_bytes),
            bytes(image.optimized_bytes),
            change(Some(image.reduction_percent))
        );
        for v in &image.measurements {
            let quality = v.quality.map(|q| format!(" · q{q}")).unwrap_or_default();
            let target = if v.target_met == Some(false) {
                tr(" · objetivo no alcanzado", " · target not reached")
            } else {
                ""
            };
            let omitted = if v.omitted {
                tr(" · omitida", " · skipped")
            } else {
                ""
            };
            println!(
                "  {}×{}{} · {} · {}{}{}",
                v.width,
                v.height,
                quality,
                bytes(v.optimized_bytes),
                change(Some(v.reduction_percent)),
                target,
                omitted
            );
        }
    }
    if e.low_coverage {
        eprintln!(
            "{}",
            tr(
                "Cobertura baja. Amplía la muestra.",
                "Low coverage. Increase the sample size."
            )
        );
    }
    match e.estimated_optimized_bytes {
        Some(optimized) => println!(
            "{} → {} | {}{}",
            bytes(e.total_original_bytes),
            bytes(optimized),
            change(e.estimated_reduction_percent),
            if e.exact {
                tr(
                    " (exacto: se codificaron todas)",
                    " (exact: every image was encoded)",
                )
            } else if !e.succeeded() {
                tr(
                    " (parcial: hay imágenes fallidas)",
                    " (partial: some images failed)",
                )
            } else {
                tr(
                    " (aproximado: se extrapoló desde la muestra)",
                    " (approximate: extrapolated from the sample)",
                )
            }
        ),
        None => println!(
            "{}",
            tr(
                "No hay datos suficientes para estimar.",
                "Not enough data to estimate."
            )
        ),
    }
}

fn bytes(n: u64) -> String {
    match n {
        0..1000 => format!("{n} B"),
        1000..1_000_000 => format!("{:.2} KB ({n} B)", n as f64 / 1000.),
        _ => format!("{:.2} MB ({n} B)", n as f64 / 1e6),
    }
}

fn change(p: Option<f64>) -> String {
    match p {
        None => tr("sin datos", "no data").into(),
        Some(0.) => tr("sin cambio", "no change").into(),
        Some(n) if n > 0. => msg!("reducción {n:.1}%", "reduction {n:.1}%"),
        Some(n) => {
            let n = -n;
            msg!("aumento {n:.1}%", "increase {n:.1}%")
        }
    }
}

pub fn progress(event: Progress<'_>, mode: Mode, format: Format, _quality: u8) {
    let log = |msg: String| {
        if mode == Mode::Text {
            println!("{msg}")
        } else {
            eprintln!("{msg}")
        }
    };
    match event {
        Progress::Started { .. } => {}
        Progress::Image {
            completed,
            total,
            result,
        } => {
            let label = format!("[{completed}/{total}] {}", result.relative_path.display());
            match &result.outcome {
                Outcome::Failure { error } => eprintln!("❌ {label} → {error}"),
                Outcome::Success(ok) => {
                    for v in &ok.variants {
                        let codec = if let Some(q) = v.quality {
                            let name = format.name().to_uppercase();
                            msg!("{name} calidad {q}", "{name} quality {q}")
                        } else {
                            tr("PNG sin pérdida", "PNG lossless").into()
                        };
                        if v.target_met == Some(false) {
                            eprintln!(
                                "{} · {}",
                                v.path.display(),
                                tr("No se alcanzó el peso objetivo", "Target size not reached")
                            );
                        }
                        if v.omitted {
                            log(msg!(
                                "{label} → {} omitida por ahorro insuficiente",
                                "{label} → {} skipped due to insufficient savings",
                                v.path.display()
                            ));
                            continue;
                        }
                        let note = if v.was_clamped_by_enlargement {
                            tr(" (sin ampliar)", " (not enlarged)")
                        } else {
                            ""
                        };
                        let dest = v
                            .path
                            .ancestors()
                            .nth(result.relative_path.components().count() + 1)
                            .and_then(|root| v.path.strip_prefix(root).ok())
                            .unwrap_or(&v.path);
                        log(format!(
                            "✅ {label} → {} | {codec} | {}×{}{note} | {} → {} | {}",
                            dest.display(),
                            v.width,
                            v.height,
                            bytes(result.original_bytes.unwrap_or(0)),
                            bytes(v.optimized_bytes),
                            change(Some(v.reduction_percent))
                        ));
                    }
                }
            }
        }
        Progress::Finished { summary: s } => {
            log(format!(
                "\n{}",
                msg!(
                    "JammmOptimizer · {:.2} s · {} procesadas · {} fallidas ({}) · {} variantes",
                    "JammmOptimizer · {:.2} s · {} processed · {} failed ({}) · {} variants",
                    s.elapsed_seconds,
                    s.processed,
                    s.failed,
                    bytes(s.failed_bytes),
                    s.variants_created
                )
            ));
            log(msg!(
                "Fuentes procesadas → todas las variantes | {} → {} | {}",
                "Processed sources → all variants | {} → {} | {}",
                bytes(s.original_bytes),
                bytes(s.delivery_bytes),
                change(s.reduction_percent)
            ));
            log(msg!(
                "Copias {} · escritos {} · variantes omitidas {}",
                "Backups {} · written {} · omitted variants {}",
                bytes(s.backup_bytes),
                bytes(s.written_bytes),
                s.omitted_variants
            ));
            if s.deduplicated_variants > 0 {
                log(msg!(
                    "Variantes redundantes evitadas · {}",
                    "Redundant variants avoided · {}",
                    s.deduplicated_variants
                ));
            }
            if s.cancelled {
                log(msg!(
                    "Lote cancelado · {} pendientes",
                    "Batch cancelled · {} pending",
                    s.skipped
                ));
            }
            if s.unmet_targets > 0 {
                log(msg!(
                    "Variantes por encima del peso objetivo · {}",
                    "Variants above the target size · {}",
                    s.unmet_targets
                ));
            }
            if s.reused_variants > 0 {
                log(msg!(
                    "Variantes ya guardadas: {}",
                    "Previously saved variants: {}",
                    s.reused_variants
                ));
            }
            if let Some(dir) = &s.originals_dir {
                log(msg!("Originales en {}", "Originals in {}", dir.display()))
            }
            log(msg!(
                "Resultados en {}",
                "Results in {}",
                s.optimized_dir.display()
            ));
        }
    }
}

#[derive(Serialize)]
struct Json<'a> {
    options: serde_json::Value,
    results: &'a [jammmoptimizer_core::ImageResult],
    summary: &'a jammmoptimizer_core::Summary,
}

pub fn write(r: &Report, mode: Mode) -> Result<()> {
    let opts = &r.options;
    match mode {
        Mode::Text => {}
        Mode::Json => {
            let mut options = serde_json::to_value(opts)?;
            options["quality"] = serde_json::to_value(opts.effective_quality())?;
            options["sizes"] = serde_json::to_value((!r.sizes.is_empty()).then_some(&r.sizes))?;
            options["reportFormat"] = "json".into();
            serde_json::to_writer_pretty(
                io::stdout().lock(),
                &Json {
                    options,
                    results: &r.results,
                    summary: &r.summary,
                },
            )?;
            println!();
        }
        Mode::Csv => {
            let mut csv = csv::Writer::from_writer(io::stdout().lock());
            csv.write_record([
                "source",
                "output",
                "format",
                "quality",
                "originalBytes",
                "optimizedBytes",
                "reductionPercent",
                "width",
                "height",
                "wasClampedByEnlargement",
                "error",
            ])?;
            for item in &r.results {
                let path = item.relative_path.to_string_lossy();
                match &item.outcome {
                    Outcome::Failure { error } => csv.serialize((
                        &path,
                        "",
                        opts.format.name(),
                        opts.effective_quality(),
                        item.original_bytes,
                        "",
                        "",
                        "",
                        "",
                        "",
                        error,
                    ))?,
                    Outcome::Success(ok) => {
                        for v in &ok.variants {
                            csv.serialize((
                                &path,
                                v.path.to_string_lossy(),
                                opts.format.name(),
                                v.quality,
                                item.original_bytes,
                                v.optimized_bytes,
                                v.reduction_percent,
                                v.width,
                                v.height,
                                v.was_clamped_by_enlargement,
                                if v.omitted {
                                    "omitted"
                                } else if v.target_met == Some(false) {
                                    "target_unmet"
                                } else {
                                    ""
                                },
                            ))?;
                        }
                    }
                }
            }
            csv.flush()?;
        }
    }
    Ok(())
}
