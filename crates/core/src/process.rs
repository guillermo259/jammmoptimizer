use crate::{Options, Size, model::*, vips};
use anyhow::{Context, Result};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::{Builder, TempPath};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    #[serde(rename = "path")]
    pub dest: PathBuf,
    pub suffix: String,
    #[serde(rename = "targetWidth")]
    pub width: Option<u64>,
    pub planned_width: u32,
    pub was_clamped_by_enlargement: bool,
}
#[derive(Debug, Serialize)]
pub struct Plan {
    #[serde(rename = "originalDest")]
    pub original: Option<PathBuf>,
    #[serde(rename = "sourceWidth")]
    pub width: u32,
    pub metadata: vips::Metadata,
    pub reused: usize,
    #[serde(rename = "reusedBytes")]
    pub reused_bytes: u64,
    #[serde(rename = "deduplicatedVariants")]
    pub deduplicated_variants: usize,
    #[serde(rename = "variants")]
    pub targets: Vec<Target>,
}

impl Plan {
    pub fn destinations(&self) -> impl Iterator<Item = &Path> {
        self.original
            .iter()
            .chain(self.targets.iter().map(|v| &v.dest))
            .map(PathBuf::as_path)
    }
}

pub fn prepare(relative: &Path, opts: &Options, sizes: &[Size]) -> Result<Plan> {
    let metadata = crate::catalog::metadata(&opts.input.join(relative))?;
    anyhow::ensure!(
        !metadata.sequence || opts.first_frame,
        crate::msg!(
            "Imagen animada o multipágina. Usa --first-frame para extraer el primer fotograma",
            "Animated or multipage image. Use --first-frame to extract the first frame"
        )
    );
    let width = metadata.width;
    let original = opts
        .keep_originals
        .then(|| opts.output.join("originals").join(relative));
    let dir = opts
        .output
        .join("optimized")
        .join(relative.parent().unwrap());
    let name = relative.file_stem().unwrap().to_string_lossy();
    let target = |suffix: &str, requested: Option<u64>| Target {
        dest: dir.join(format!("{name}{suffix}.{}", opts.format.extension())),
        suffix: suffix.to_owned(),
        width: requested,
        planned_width: requested.unwrap_or(width.into()).min(width.into()) as u32,
        was_clamped_by_enlargement: requested.is_some_and(|w| w > width.into()),
    };
    let mut targets = vec![];
    if sizes.is_empty() {
        targets.push(target("", opts.width.map(u64::from)))
    }
    for size in sizes {
        targets.push(target(
            size.suffix(),
            Some(size.target(opts.width.unwrap_or(width))?),
        ));
    }
    let requested = targets.len();
    if opts.deduplicate {
        let mut widths = std::collections::HashSet::new();
        targets.retain(|t| widths.insert(t.planned_width));
    }
    Ok(Plan {
        reused: 0,
        reused_bytes: 0,
        deduplicated_variants: requested - targets.len(),
        original,
        metadata,
        width,
        targets,
    })
}

fn stage(dest: &Path) -> Result<TempPath> {
    let dir = dest.parent().unwrap();
    fs::create_dir_all(dir)?;
    let suffix = format!(".{}", dest.extension().unwrap().to_string_lossy());
    Ok(Builder::new()
        .prefix(".jammm-")
        .suffix(&suffix)
        .tempfile_in(dir)?
        .into_temp_path())
}

type Staged = Vec<(TempPath, PathBuf)>;

pub(crate) struct Encoded {
    pub(crate) file: TempPath,
    width: u32,
    height: u32,
    bytes: u64,
    quality: u8,
}

// Keep the best measured candidate. With q in 1..=100 there are at most
// nine encodes: the ceiling, the floor and at most seven bisections.
pub(crate) fn encode(
    src: &Path,
    dest: &Path,
    width: u32,
    opts: &Options,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<Encoded> {
    let measure = |quality| {
        crate::check_cancel(cancel)?;
        let file = stage(dest)?;
        let (width, height) = vips::encode(src, &file, width, opts.format, quality, opts.preset)?;
        let bytes = fs::metadata(&file)?.len();
        Ok::<_, anyhow::Error>(Encoded {
            file,
            width,
            height,
            bytes,
            quality,
        })
    };
    let top = measure(opts.quality)?;
    let Some(limit) = opts.target_size else {
        return Ok(top);
    };
    let floor = opts.min_quality.unwrap_or(1);
    if top.bytes <= limit || floor == opts.quality {
        return Ok(top);
    }
    let mut best = measure(floor)?;
    if best.bytes > limit {
        return Ok(if top.bytes < best.bytes { top } else { best });
    }
    let mut high = opts.quality;
    while high > best.quality + 1 {
        let q = (best.quality + high) / 2;
        let attempt = measure(q)?;
        if attempt.bytes <= limit {
            best = attempt;
        } else {
            high = q;
        }
    }
    Ok(best)
}

/// Share the encoding path between estimates and delivery. TempPath owns cleanup.
pub fn render(
    plan: &Plan,
    relative: &Path,
    bytes: u64,
    opts: &Options,
    scratch: Option<&Path>,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<(Staged, Vec<Variant>)> {
    let src = opts.input.join(relative);
    let mut staged: Staged = vec![];
    let mut variants: Vec<Variant> = vec![];
    let mut widths = std::collections::HashMap::<u32, usize>::new();
    for target in &plan.targets {
        crate::check_cancel(cancel)?;
        let dest = scratch
            .map(|dir| dir.join(target.dest.file_name().unwrap()))
            .unwrap_or_else(|| target.dest.clone());
        let Encoded {
            file,
            width,
            height,
            bytes: optimized_bytes,
            quality,
        } = if let Some(&index) = widths.get(&target.planned_width) {
            let v = &variants[index];
            let file = stage(&dest)?;
            if scratch.is_none() && !v.omitted {
                fs::copy(&staged[index].0, &file)?;
            }
            Encoded {
                file,
                width: v.width,
                height: v.height,
                bytes: v.optimized_bytes,
                quality: v.quality.unwrap_or(opts.quality),
            }
        } else {
            widths.insert(target.planned_width, variants.len());
            encode(&src, &dest, target.planned_width, opts, cancel)?
        };
        staged.push((file, target.dest.clone()));
        variants.push(Variant {
            quality: opts.effective_quality().map(|_| quality),
            target_met: opts.target_size.map(|n| optimized_bytes <= n),
            omitted: (opts.skip_larger && optimized_bytes >= bytes)
                || opts
                    .min_saving
                    .is_some_and(|min| reduction(bytes, optimized_bytes) < min),
            path: target.dest.clone(),
            suffix: target.suffix.clone(),
            target_width: target.width,
            width,
            height,
            was_clamped_by_enlargement: target.was_clamped_by_enlargement,
            optimized_bytes,
            reduction_percent: reduction(bytes, optimized_bytes),
        });
    }
    Ok((staged, variants))
}

pub fn process(
    plan: Plan,
    relative: &Path,
    bytes: u64,
    opts: &Options,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<Success> {
    let (mut staged, variants) = render(&plan, relative, bytes, opts, None, cancel)?;
    crate::check_cancel(cancel)?;
    let mut iter = variants.iter();
    staged.retain(|_| !iter.next().unwrap().omitted);
    let count = staged.len();
    let original_dest = plan.original.filter(|_| count > 0 || plan.reused > 0);
    if let Some(original) = &original_dest {
        let tmp = stage(original)?;
        fs::copy(opts.input.join(relative), &tmp)?;
        staged.push((tmp, original.clone()));
    }
    crate::check_cancel(cancel)?;
    crate::resume::record(opts, relative, &staged)?;
    // TempPath limpia automáticamente los temporales si alguna codificación falla.
    for (tmp, dest) in staged {
        if opts.overwrite {
            tmp.persist(&dest)
        } else {
            tmp.persist_noclobber(&dest)
        }
        .with_context(|| {
            crate::msg!("No se pudo guardar {}", "Could not save {}", dest.display())
        })?;
    }
    Ok(Success {
        reused: plan.reused,
        reused_bytes: plan.reused_bytes,
        deduplicated_variants: plan.deduplicated_variants,
        original_dest,
        source_width: plan.width,
        variants_created: count,
        optimized_bytes: variants
            .iter()
            .filter(|v| !v.omitted)
            .map(|v| v.optimized_bytes)
            .sum(),
        was_clamped_by_enlargement: variants.iter().any(|v| v.was_clamped_by_enlargement),
        variants,
    })
}
