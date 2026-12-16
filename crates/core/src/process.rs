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
    let metadata = vips::metadata(&opts.input.join(relative))?;
    anyhow::ensure!(
        metadata.pages <= 1 || opts.first_frame,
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
    if opts.deduplicate {
        let mut widths = std::collections::HashSet::new();
        targets.retain(|t| widths.insert(t.planned_width));
    }
    Ok(Plan {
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
        let tmp = if let Some(dir) = scratch {
            stage(&dir.join(target.dest.file_name().unwrap()))?
        } else {
            stage(&target.dest)?
        };
        let (width, height, optimized_bytes) = if let Some(&index) =
            widths.get(&target.planned_width)
        {
            let v = &variants[index];
            if scratch.is_none() {
                fs::copy(&staged[index].0, &tmp)?;
            }
            (v.width, v.height, v.optimized_bytes)
        } else {
            let (w, h) = vips::encode(&src, &tmp, target.planned_width, opts.format, opts.quality)?;
            widths.insert(target.planned_width, variants.len());
            (w, h, fs::metadata(&tmp)?.len())
        };
        staged.push((tmp, target.dest.clone()));
        variants.push(Variant {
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
    if let Some(original) = &plan.original {
        let tmp = stage(original)?;
        fs::copy(opts.input.join(relative), &tmp)?;
        staged.push((tmp, original.clone()));
    }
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
        original_dest: plan.original,
        source_width: plan.width,
        variants_created: variants.len(),
        optimized_bytes: variants.iter().map(|v| v.optimized_bytes).sum(),
        was_clamped_by_enlargement: variants.iter().any(|v| v.was_clamped_by_enlargement),
        variants,
    })
}
