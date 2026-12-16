//! A receipt is committed before publishing a group. Its keys come from the
//! current plan, never from user-controlled file paths in the receipt.
use crate::{Options, Plan, catalog::SourceVersion, msg, paths::inspect, sha256_hex};
use anyhow::{Result, ensure};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::TempPath;

fn folder(opts: &Options) -> PathBuf {
    opts.output.join(".jammm-resume")
}
pub fn validate(opts: &Options) -> Result<()> {
    let dir = folder(opts);
    if let Some(m) = inspect(&dir)? {
        ensure!(
            m.is_dir(),
            msg!("Ruta de reanudación ocupada", "Resume path is occupied")
        );
    }
    ensure!(
        !opts.input.starts_with(&dir),
        msg!(
            "La entrada está dentro del registro",
            "Input is inside the resume directory"
        )
    );
    Ok(())
}

// Keep disjoint conversions of the same file independently resumable.
// The key is stable across source edits. The signature below is not.
fn receipt(opts: &Options, relative: &Path, source: SourceVersion) -> Result<(PathBuf, String)> {
    let settings = format!(
        "{:?}",
        (
            opts.input.join(relative),
            opts.format,
            opts.quality,
            opts.preset,
            opts.target_size,
            opts.min_quality,
            opts.min_saving,
            opts.skip_larger,
            opts.width,
            &opts.sizes,
            opts.deduplicate,
            (opts.first_frame, opts.keep_originals)
        )
    );
    let key = sha256_hex(settings.as_bytes());
    let signature = format!(
        "{:?}",
        (
            env!("CARGO_PKG_VERSION"),
            crate::libvips_version()?,
            &key,
            source
        )
    );
    Ok((folder(opts).join(key), sha256_hex(signature.as_bytes())))
}
fn stamp(dest: &Path, file: &Path) -> Result<String> {
    let m = fs::metadata(file)?;
    Ok(sha256_hex(
        format!("{:?}", (dest, m.len(), m.modified()?)).as_bytes(),
    ))
}

pub fn pending(opts: &Options, relative: &Path, plan: &mut Plan) -> Result<()> {
    let (path, id) = receipt(opts, relative, plan.source)?;
    let verified = plan
        .destinations()
        .filter(|p| p.exists())
        .map(Path::to_owned)
        .collect::<std::collections::HashSet<_>>();
    if verified.is_empty() {
        return Ok(());
    }
    let valid = inspect(&path)?.is_some_and(|m| m.is_file() && m.len() < 16 * 1024 * 1024);
    let text = if valid {
        fs::read_to_string(path)?
    } else {
        String::new()
    };
    let mut lines = text.lines();
    let matches = lines.next() == Some(id.as_str());
    let stamps = lines.collect::<std::collections::HashSet<_>>();
    for file in &verified {
        ensure!(
            matches && stamps.contains(stamp(file, file)?.as_str()),
            msg!(
                "No se puede verificar {} para reanudar. Elige otra salida",
                "Cannot verify {} for resume. Choose another output",
                file.display()
            )
        );
    }
    for t in &plan.targets {
        if verified.contains(&t.dest) {
            plan.reused += 1;
            let bytes = fs::metadata(&t.dest)?.len();
            plan.reused_bytes += bytes;
            if opts.target_size.is_some_and(|limit| bytes > limit) {
                plan.reused_unmet_targets += 1;
            }
        }
    }
    plan.targets.retain(|t| !verified.contains(&t.dest));
    if plan.original.as_ref().is_some_and(|p| verified.contains(p)) {
        plan.original = None;
    }
    Ok(())
}

pub fn record(
    opts: &Options,
    relative: &Path,
    source: SourceVersion,
    staged: &[(TempPath, PathBuf)],
) -> Result<()> {
    let src = opts.input.join(relative);
    if staged.is_empty() {
        return source.verify(&src);
    }
    let dir = folder(opts);
    fs::create_dir_all(&dir)?;
    let (dest, id) = receipt(opts, relative, source)?;
    let mut stamps = std::collections::BTreeSet::new();
    if let Some(m) = inspect(&dest)? {
        ensure!(
            m.is_file() && m.len() < 16 * 1024 * 1024,
            msg!("Registro inválido", "Invalid resume record")
        );
        let text = fs::read_to_string(&dest)?;
        let mut lines = text.lines();
        let first = lines.next().unwrap_or_default();
        ensure!(
            first.len() == 64 && first.bytes().all(|b| b.is_ascii_hexdigit()),
            msg!("Registro ajeno", "Unrecognized resume record")
        );
        if opts.resume && first == id {
            stamps.extend(lines.map(str::to_owned));
        }
    }
    for (file, target) in staged {
        stamps.insert(stamp(target, file)?);
    }
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    writeln!(tmp, "{id}")?;
    for key in stamps {
        writeln!(tmp, "{key}")?;
    }
    source.verify(&src)?;
    tmp.persist(dest)?;
    Ok(())
}
