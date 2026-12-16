//! A receipt is committed before publishing a group. Its keys come from the
//! current plan, never from user-controlled file paths in the receipt.
use crate::{Options, Plan, msg, paths::inspect, sha256_hex};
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
fn receipt(opts: &Options, relative: &Path) -> PathBuf {
    folder(opts).join(sha256_hex(relative.as_os_str().as_encoded_bytes()))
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

fn identity(opts: &Options, relative: &Path) -> Result<String> {
    let src = opts.input.join(relative);
    let m = fs::metadata(&src)?;
    let signature = format!(
        "{:?}",
        (
            env!("CARGO_PKG_VERSION"),
            crate::libvips_version()?,
            src,
            m.len(),
            m.modified()?,
            (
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
                opts.first_frame,
                opts.keep_originals
            )
        )
    );
    Ok(sha256_hex(signature.as_bytes()))
}
fn stamp(dest: &Path, file: &Path) -> Result<String> {
    let m = fs::metadata(file)?;
    Ok(sha256_hex(
        format!("{:?}", (dest, m.len(), m.modified()?)).as_bytes(),
    ))
}

pub fn pending(opts: &Options, relative: &Path, plan: &mut Plan) -> Result<()> {
    let path = receipt(opts, relative);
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
    let id = identity(opts, relative)?;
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
            plan.reused_bytes += fs::metadata(&t.dest)?.len();
        }
    }
    plan.targets.retain(|t| !verified.contains(&t.dest));
    if plan.original.as_ref().is_some_and(|p| verified.contains(p)) {
        plan.original = None;
    }
    Ok(())
}

pub fn record(opts: &Options, relative: &Path, staged: &[(TempPath, PathBuf)]) -> Result<()> {
    if staged.is_empty() {
        return Ok(());
    }
    let dir = folder(opts);
    fs::create_dir_all(&dir)?;
    let dest = receipt(opts, relative);
    let id = identity(opts, relative)?;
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
    tmp.persist(dest)?;
    Ok(())
}
