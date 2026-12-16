//! Session metadata and byte-bounded disk previews for desktop clients.
use crate::{Format, Metadata, Options, Preset, check_cancel, msg, paths, sha256_hex, vips};
use anyhow::{Result, ensure};
use std::{
    collections::{HashMap, VecDeque},
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock, atomic::AtomicBool},
    time::SystemTime,
};

type Entry = (u64, SystemTime, Metadata);
static HEADERS: OnceLock<Mutex<HashMap<PathBuf, Entry>>> = OnceLock::new();

pub fn metadata(path: &Path) -> Result<Metadata> {
    let stat = fs::metadata(path)?;
    let Ok(time) = stat.modified() else {
        return vips::metadata(path);
    };
    let cache = HEADERS.get_or_init(Default::default);
    if let Some(&(bytes, mtime, info)) = cache.lock().unwrap().get(path)
        && time == mtime
        && bytes == stat.len()
    {
        return Ok(info);
    }
    let info = vips::metadata(path)?;
    let mut entries = cache.lock().unwrap();
    if entries.len() >= 8192 {
        entries.clear();
    }
    entries.insert(path.to_owned(), (stat.len(), time, info));
    Ok(info)
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub relative_path: PathBuf,
    pub bytes: Option<u64>,
    pub metadata: Option<Metadata>,
    pub error: Option<String>,
}

/// Send rows as headers become available. Pass their relative paths to
/// Options.files for later plans without another recursive scan.
pub fn catalog(
    mut options: Options,
    cancel: &AtomicBool,
    mut receive: impl FnMut(Source),
) -> Result<()> {
    for relative in paths::scan(&mut options, cancel)? {
        check_cancel(cancel)?;
        let path = options.input.join(&relative);
        let info = metadata(&path);
        let error = info.as_ref().err().map(|e| format!("{e:#}"));
        receive(Source {
            relative_path: crate::printable(relative),
            bytes: fs::metadata(&path).ok().map(|m| m.len()),
            metadata: info.ok(),
            error,
        });
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub enum View {
    Original,
    Compressed,
    Variant(u32),
}

/// One cache per open workspace. Files are valid until eviction or drop.
/// A UI can use its own bounded worker queue and cancel obsolete requests.
pub struct ThumbnailCache {
    directory: tempfile::TempDir,
    budget: u64,
    used: u64,
    files: VecDeque<(PathBuf, u64)>,
}
impl ThumbnailCache {
    pub fn new(budget: u64) -> Result<Self> {
        Ok(Self {
            directory: tempfile::tempdir()?,
            budget,
            used: 0,
            files: VecDeque::new(),
        })
    }
    pub fn bytes(&self) -> u64 {
        self.used
    }
    pub fn preview(
        &mut self,
        path: &Path,
        options: &Options,
        width: u32,
        view: View,
        cancel: &AtomicBool,
    ) -> Result<PathBuf> {
        check_cancel(cancel)?;
        options.validate()?;
        ensure!(
            width > 0 && width <= 4096,
            msg!(
                "Ancho de miniatura fuera de rango",
                "Thumbnail width out of range"
            )
        );
        let path = fs::canonicalize(path)?;
        let stat = fs::metadata(&path)?;
        let info = metadata(&path)?;
        ensure!(
            !info.sequence || options.first_frame,
            msg!(
                "Activa la extracción del primer fotograma",
                "Enable first-frame extraction"
            )
        );
        let w = width.min(info.width);
        let key = sha256_hex(
            format!(
                "{:?}",
                (
                    env!("CARGO_PKG_VERSION"),
                    vips::version()?,
                    &path,
                    stat.len(),
                    stat.modified()?,
                    view,
                    w,
                    (
                        options.format,
                        options.preset,
                        options.quality,
                        options.target_size,
                        options.min_quality
                    )
                )
            )
            .as_bytes(),
        );
        let dest = self.directory.path().join(format!("{key}.png"));
        if let Some(index) = self.files.iter().position(|(p, _)| p == &dest) {
            let entry = self.files.remove(index).unwrap();
            if dest.is_file() {
                self.files.push_back(entry);
                return Ok(dest);
            }
            self.used -= entry.1;
        }
        let tmp = tempfile::Builder::new()
            .suffix(".png")
            .tempfile_in(self.directory.path())?
            .into_temp_path();
        match view {
            View::Original => {
                vips::encode(&path, &tmp, w, Format::Png, 75, Preset::Fast)?;
            }
            View::Compressed | View::Variant(_) => {
                let requested = if let View::Variant(n) = view {
                    n.clamp(1, info.width)
                } else {
                    w
                };
                let sample = self
                    .directory
                    .path()
                    .join(format!("sample.{}", options.format.extension()));
                let mut opts = options.clone();
                if matches!(view, View::Compressed) {
                    opts.target_size = None;
                    opts.min_quality = None;
                }
                let encoded = crate::process::encode(&path, &sample, requested, &opts, cancel)?;
                check_cancel(cancel)?;
                vips::encode(
                    &encoded.file,
                    &tmp,
                    w.min(requested),
                    Format::Png,
                    75,
                    Preset::Fast,
                )?;
            }
        }
        check_cancel(cancel)?;
        let bytes = fs::metadata(&tmp)?.len();
        ensure!(
            bytes <= self.budget,
            msg!(
                "Miniatura mayor que el presupuesto de caché",
                "Thumbnail exceeds the cache budget"
            )
        );
        while self.used > self.budget - bytes {
            let (old, size) = self.files.pop_front().unwrap();
            self.used -= size;
            if old.exists() {
                fs::remove_file(old)?;
            }
        }
        tmp.persist(&dest)?;
        self.used += bytes;
        self.files.push_back((dest.clone(), bytes));
        Ok(dest)
    }
}
