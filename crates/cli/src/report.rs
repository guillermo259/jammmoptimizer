use crate::Mode;
use anyhow::Result;
use jammmoptimizer_core::{Format, Outcome, Progress, Report};
use serde::Serialize;
use std::io;

pub fn plan(p: &jammmoptimizer_core::Preview, quiet: bool) {
    for item in &p.results {
        if let Some(error) = &item.error {
            eprintln!("{} · {error}", item.relative_path.display());
        }
        if !quiet && let Some(plan) = &item.plan {
            if let Some(dest) = &plan.original {
                println!("Copia → {}", dest.display());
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
            "Simulación sin escritura · {} imágenes · {} variantes previstas · {} fallidas",
            p.results.len(),
            p.variants_planned,
            p.failed
        );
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
        None => "sin datos".into(),
        Some(0.) => "sin cambio".into(),
        Some(n) if n > 0. => format!("reducción {n:.1}%"),
        Some(n) => format!("aumento {:.1}%", -n),
    }
}

pub fn progress(event: Progress<'_>, mode: Mode, format: Format, quality: u8) {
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
                    let codec = if format == Format::Png {
                        "PNG sin pérdida".into()
                    } else {
                        format!("{} calidad {quality}", format.name().to_uppercase())
                    };
                    for v in &ok.variants {
                        let note = if v.was_clamped_by_enlargement {
                            " (sin ampliar)"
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
                "\nJammmOptimizer · {:.2} s · {} procesadas · {} fallidas ({}) · {} variantes",
                s.elapsed_seconds,
                s.processed,
                s.failed,
                bytes(s.failed_bytes),
                s.variants_created
            ));
            log(format!(
                "Fuentes procesadas → todas las variantes | {} → {} | {}",
                bytes(s.original_bytes),
                bytes(s.optimized_bytes),
                change(s.reduction_percent)
            ));
            if let Some(dir) = &s.originals_dir {
                log(format!("Originales en {}", dir.display()))
            }
            log(format!("Resultados en {}", s.optimized_dir.display()));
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
    let quality = opts.effective_quality();
    match mode {
        Mode::Text => {}
        Mode::Json => {
            let mut options = serde_json::to_value(opts)?;
            options["quality"] = serde_json::to_value(quality)?;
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
                        quality,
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
                                quality,
                                item.original_bytes,
                                v.optimized_bytes,
                                v.reduction_percent,
                                v.width,
                                v.height,
                                v.was_clamped_by_enlargement,
                                "",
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
