use crate::{Options, i18n::tr, msg};
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{ErrorKind, Write},
    path::{Component, Path, PathBuf},
};
use unicode_normalization::UnicodeNormalization;
use walkdir::WalkDir;

const MARK: &[u8] = b"{\"application\":\"JammmOptimizer\",\"markerVersion\":2}\n";
/// Nombre del archivo que identifica las carpetas generadas por JammmOptimizer.
/// Solo se escribe dentro de `optimized/` y `originals/`, nunca en la raíz de la salida,
/// porque esa raíz puede contener imágenes originales del usuario.
pub const OUTPUT_MARKER: &str = ".jammmoptimizer-output";

/// Una carpeta se considera generada si se llama `optimized` u `originals` y lleva el marcador.
fn is_generated(dir: &Path) -> bool {
    matches!(
        dir.file_name().and_then(|name| name.to_str()),
        Some("optimized" | "originals")
    ) && inspect(&dir.join(OUTPUT_MARKER))
        .is_ok_and(|m| m.is_some_and(|m| m.is_file() && m.len() < 256))
        && fs::read(dir.join(OUTPUT_MARKER)).is_ok_and(|b| b == MARK)
}

#[cfg(windows)]
fn reparse_point(info: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

pub(crate) fn inspect(path: &Path) -> Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(info) => {
            #[cfg(windows)]
            ensure!(
                !reparse_point(&info),
                msg!(
                    "Punto de reanálisis no permitido en «{}»",
                    "Reparse point not allowed in «{}»",
                    path.display()
                )
            );
            ensure!(
                !info.is_symlink(),
                msg!(
                    "Enlace simbólico no permitido en «{}»",
                    "Symbolic link not allowed in «{}»",
                    path.display()
                )
            );
            Ok(Some(info))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| {
            msg!(
                "No se pudo revisar {}",
                "Could not inspect {}",
                path.display()
            )
        }),
    }
}

// Resolver los componentes existentes y normalizar los que aún no se han creado.
fn resolve_dir(path: &Path) -> Result<PathBuf> {
    let mut dir = PathBuf::new();
    for part in std::path::absolute(path)?.components() {
        match part {
            Component::ParentDir => {
                dir.pop();
            }
            Component::CurDir => {}
            Component::Normal(segment) => {
                dir.push(segment);
                if let Some(meta) = inspect(&dir)? {
                    ensure!(
                        meta.is_dir(),
                        msg!(
                            "«{}» no es un directorio",
                            "«{}» is not a directory",
                            dir.display()
                        )
                    );
                }
            }
            other => dir.push(other),
        }
    }
    // Canonicalizar el antecesor existente también normaliza la unidad en Windows.
    let mut parent = dir.as_path();
    while !parent.try_exists()? {
        parent = parent.parent().context(tr(
            "No se pudo resolver la carpeta",
            "Could not resolve the folder",
        ))?;
    }
    let root = fs::canonicalize(parent)?;
    Ok(if dir == parent {
        root
    } else {
        root.join(dir.strip_prefix(parent)?)
    })
}

fn supported(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "jpg" | "jpeg" | "webp" | "png" | "avif" | "tiff" | "tif"
    )
}
pub fn scan(options: &mut Options, cancel: &std::sync::atomic::AtomicBool) -> Result<Vec<PathBuf>> {
    let input = resolve_dir(&options.input)?;
    ensure!(
        input.is_dir(),
        msg!(
            "La entrada «{}» no existe o no es un directorio",
            "Input «{}» does not exist or is not a directory",
            input.display()
        )
    );
    let output = resolve_dir(&options.output)?;
    ensure!(
        input.to_str().is_some() && output.to_str().is_some(),
        msg!("Ruta sin codificación UTF-8", "Path is not valid UTF-8")
    );
    ensure!(
        input != output,
        msg!(
            "Entrada y salida deben ser carpetas distintas",
            "Input and output must be different folders"
        )
    );
    let mut files = vec![];
    // Use one relative spelling for selection, exclusions and resume keys.
    // Only drop current-directory components, never resolve parent traversal.
    fn normalize(path: &mut PathBuf) -> bool {
        if path.to_str().is_none_or(|s| s.contains(':')) {
            return false;
        }
        let mut clean = PathBuf::new();
        for component in path.components() {
            match component {
                Component::CurDir => continue,
                Component::Normal(name) => clean.push(name),
                _ => return false,
            }
        }
        *path = clean;
        !path.as_os_str().is_empty()
    }
    ensure!(
        options.exclude.iter_mut().all(normalize),
        msg!("Exclusión inválida", "Invalid exclusion")
    );
    let excluded = |p: &Path| options.exclude.iter().any(|x| p.starts_with(input.join(x)));
    if let Some(selected) = &mut options.files {
        for rel in selected {
            crate::check_cancel(cancel)?;
            ensure!(
                normalize(rel) && supported(rel),
                msg!("Selección de archivo inválida", "Invalid file selection")
            );
            let file = input.join(&*rel);
            if excluded(&file) {
                continue;
            }
            let dir = resolve_dir(file.parent().unwrap())?;
            ensure!(
                dir.starts_with(&input)
                    && !(output.starts_with(&input) && dir.starts_with(&output))
                    && inspect(&file)?.is_some_and(|m| m.is_file()),
                msg!(
                    "Archivo no disponible: {}",
                    "Unavailable file: {}",
                    rel.display()
                )
            );
            if !options.include_generated
                && dir
                    .ancestors()
                    .take_while(|p| *p != input)
                    .any(is_generated)
            {
                continue;
            }
            files.push(rel.clone());
        }
    } else {
        for entry in WalkDir::new(&input)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| {
                #[cfg(windows)]
                if e.metadata().is_ok_and(|m| reparse_point(&m)) {
                    return false;
                }
                if cancel.load(std::sync::atomic::Ordering::Relaxed)
                    || e.path() == output
                    || excluded(e.path())
                {
                    return false;
                }
                if !options.include_generated
                    && e.depth() > 0
                    && e.file_type().is_dir()
                    && is_generated(e.path())
                {
                    return false;
                }
                true
            })
        {
            let e = entry?;
            if !e.file_type().is_file() {
                continue;
            }
            if supported(e.path()) {
                files.push(e.path().strip_prefix(&input)?.to_path_buf());
            }
        }
    }
    crate::check_cancel(cancel)?;
    files.sort();
    files.dedup();
    options.input = input;
    options.output = output;
    Ok(files)
}

/// Marca las carpetas que JammmOptimizer va a generar para que los lotes siguientes no las procesen.
pub fn mark_output(options: &Options) -> Result<()> {
    let mut dirs = vec![options.output.join("optimized")];
    if options.keep_originals {
        dirs.push(options.output.join("originals"));
    }
    for dir in dirs {
        fs::create_dir_all(&dir).with_context(|| {
            msg!(
                "No se pudo crear la carpeta {}",
                "Could not create folder {}",
                dir.display()
            )
        })?;
        let marker = dir.join(OUTPUT_MARKER);
        if inspect(&marker)?.is_some() {
            ensure!(
                marker.is_file(),
                msg!(
                    "El marcador de salida «{}» no es un archivo",
                    "Output marker «{}» is not a file",
                    marker.display()
                )
            );
            continue;
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&marker)
            .with_context(|| {
                msg!(
                    "No se pudo marcar la salida en {}",
                    "Could not mark the output at {}",
                    marker.display()
                )
            })?;
        file.write_all(MARK)?;
    }
    Ok(())
}

fn key(path: &Path) -> String {
    path.to_string_lossy()
        .nfc()
        .collect::<String>()
        .to_lowercase()
}

pub fn check<'a>(
    options: &Options,
    cancel: &std::sync::atomic::AtomicBool,
    files: impl Iterator<Item = (&'a Path, &'a Path)>,
) -> Result<()> {
    for name in ["optimized", "originals"] {
        if name == "originals" && !options.keep_originals {
            continue;
        }
        let dir = options.output.join(name);
        if inspect(&dir)?.is_some() {
            let marker = dir.join(OUTPUT_MARKER);
            let valid = inspect(&marker)?.is_some_and(|m| m.is_file() && m.len() < 256)
                && fs::read(&marker)? == MARK;
            ensure!(
                valid || fs::read_dir(&dir)?.next().is_none(),
                msg!(
                    "La carpeta {} contiene archivos sin una marca válida. Elige otra salida",
                    "Folder {} contains files without a valid marker. Choose another output",
                    dir.display()
                )
            );
        }
    }
    let mut owners = HashMap::new();
    let mut directories = HashSet::new();
    let mut conflicts = vec![];
    let mut destinations = vec![];
    for (src, file) in files {
        crate::check_cancel(cancel)?;
        destinations.push(file);
        ensure!(
            file.starts_with(&options.output)
                && !(options.input.starts_with(&options.output)
                    && file.starts_with(&options.input)),
            msg!(
                "Destino inseguro para la entrada «{}»",
                "Unsafe destination for input «{}»",
                file.display()
            )
        );
        if let Some(prev) = owners.insert(key(file), src) {
            conflicts.push(msg!(
                "{} y {} → {}",
                "{} and {} → {}",
                prev.display(),
                src.display(),
                file.display()
            ));
        }
        for dir in file
            .ancestors()
            .skip(1)
            .take_while(|d| *d != options.output)
        {
            if !directories.insert(dir) {
                break;
            }
        }
    }
    for dir in &directories {
        crate::check_cancel(cancel)?;
        if let Some(owner) = owners.get(&key(dir)) {
            conflicts.push(msg!(
                "{} ocupa la carpeta {}",
                "{} occupies folder {}",
                owner.display(),
                dir.display()
            ));
        }
    }
    if !conflicts.is_empty() {
        bail!(msg!(
            "Colisión de destinos\n{}",
            "Destination collision\n{}",
            conflicts.join("\n")
        ))
    }
    for dir in directories {
        crate::check_cancel(cancel)?;
        if let Some(meta) = inspect(dir)? {
            ensure!(
                meta.is_dir(),
                msg!(
                    "Se esperaba una carpeta en «{}»",
                    "Expected a folder at «{}»",
                    dir.display()
                )
            );
        }
    }
    for path in destinations {
        crate::check_cancel(cancel)?;
        if let Some(meta) = inspect(path)? {
            ensure!(
                meta.is_file(),
                msg!(
                    "El destino «{}» no es un archivo regular",
                    "Destination «{}» is not a regular file",
                    path.display()
                )
            );
            ensure!(
                options.overwrite || options.resume,
                msg!(
                    "El destino «{}» ya existe. Elige otra salida o usa --overwrite",
                    "Destination «{}» already exists. Choose another output or use --overwrite",
                    path.display()
                )
            );
        }
    }
    Ok(())
}
