use crate::Options;
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{ErrorKind, Write},
    path::{Component, Path, PathBuf},
};
use unicode_normalization::UnicodeNormalization;
use walkdir::WalkDir;

/// Nombre del archivo que identifica las carpetas generadas por JammmOptimizer.
/// Solo se escribe dentro de `optimized/` y `originals/`, nunca en la raíz de la salida,
/// porque esa raíz puede contener imágenes originales del usuario.
pub const OUTPUT_MARKER: &str = ".jammmoptimizer-output";

/// Una carpeta se considera generada si se llama `optimized` u `originals` y lleva el marcador.
fn is_generated(dir: &Path) -> bool {
    matches!(
        dir.file_name().and_then(|name| name.to_str()),
        Some("optimized" | "originals")
    ) && dir.join(OUTPUT_MARKER).is_file()
}

#[cfg(windows)]
fn reparse_point(info: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

fn inspect(path: &Path) -> Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(info) => {
            #[cfg(windows)]
            ensure!(
                !reparse_point(&info),
                "Punto de reanálisis no permitido en «{}»",
                path.display()
            );
            ensure!(
                !info.is_symlink(),
                "Enlace simbólico no permitido en «{}»",
                path.display()
            );
            Ok(Some(info))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("No se pudo revisar {}", path.display())),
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
                    ensure!(meta.is_dir(), "«{}» no es un directorio", dir.display());
                }
            }
            other => dir.push(other),
        }
    }
    // Canonicalizar el antecesor existente también normaliza la unidad en Windows.
    let mut parent = dir.as_path();
    while !parent.try_exists()? {
        parent = parent.parent().context("No se pudo resolver la carpeta")?;
    }
    let root = fs::canonicalize(parent)?;
    Ok(if dir == parent {
        root
    } else {
        root.join(dir.strip_prefix(parent)?)
    })
}

pub fn scan(options: &mut Options) -> Result<Vec<PathBuf>> {
    let input = resolve_dir(&options.input)?;
    ensure!(
        input.is_dir(),
        "La entrada «{}» no existe o no es un directorio",
        input.display()
    );
    let output = resolve_dir(&options.output)?;
    ensure!(
        input != output,
        "Entrada y salida deben ser carpetas distintas"
    );
    let mut files = vec![];
    for entry in WalkDir::new(&input)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            #[cfg(windows)]
            if e.metadata().is_ok_and(|m| reparse_point(&m)) {
                return false;
            }
            if e.path() == output {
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
        let ext = e
            .path()
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(
            ext.as_str(),
            "jpg" | "jpeg" | "webp" | "png" | "avif" | "tiff" | "tif"
        ) {
            files.push(e.path().strip_prefix(&input)?.to_path_buf());
        }
    }
    files.sort();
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
        fs::create_dir_all(&dir)
            .with_context(|| format!("No se pudo crear la carpeta {}", dir.display()))?;
        let marker = dir.join(OUTPUT_MARKER);
        if inspect(&marker)?.is_some() {
            ensure!(
                marker.is_file(),
                "El marcador de salida «{}» no es un archivo",
                marker.display()
            );
            continue;
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&marker)
            .with_context(|| format!("No se pudo marcar la salida en {}", marker.display()))?;
        file.write_all(b"{\"application\":\"JammmOptimizer\",\"markerVersion\":2}\n")?;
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
    files: impl Iterator<Item = (&'a Path, &'a Path)>,
) -> Result<()> {
    let mut owners = HashMap::new();
    let mut directories = HashSet::new();
    let mut conflicts = vec![];
    let mut destinations = vec![];
    for (src, file) in files {
        destinations.push(file);
        ensure!(
            file.starts_with(&options.output)
                && !(options.input.starts_with(&options.output)
                    && file.starts_with(&options.input)),
            "Destino inseguro para la entrada «{}»",
            file.display()
        );
        if let Some(prev) = owners.insert(key(file), src) {
            conflicts.push(format!(
                "{} y {} → {}",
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
        if let Some(owner) = owners.get(&key(dir)) {
            conflicts.push(format!(
                "{} ocupa la carpeta {}",
                owner.display(),
                dir.display()
            ));
        }
    }
    if !conflicts.is_empty() {
        bail!("Colisión de destinos\n{}", conflicts.join("\n"))
    }
    for dir in directories {
        if let Some(meta) = inspect(dir)? {
            ensure!(
                meta.is_dir(),
                "Se esperaba una carpeta en «{}»",
                dir.display()
            );
        }
    }
    for path in destinations {
        if let Some(meta) = inspect(path)? {
            ensure!(
                meta.is_file(),
                "El destino «{}» no es un archivo regular",
                path.display()
            );
            ensure!(
                options.overwrite,
                "El destino «{}» ya existe. Elige otra salida o usa --overwrite",
                path.display()
            );
        }
    }
    Ok(())
}
