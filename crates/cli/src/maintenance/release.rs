//! Acceso a GitHub Releases para `jammm update`. Usa `curl`, que ya viene con Windows 10
//! y con la mayoría de distribuciones, para no añadir un cliente HTTP al ejecutable.
use anyhow::{Context, Result, bail, ensure};
use jammmoptimizer_core::sha256_hex;
use jammmoptimizer_core::{msg, tr};
use std::{env, fs, path::Path, process::Command};

pub const DEFAULT_BASE: &str = "https://github.com/guillermo259/jammmoptimizer/releases";

/// Base de las releases. `JAMMM_RELEASES_URL` permite usar un espejo o pruebas locales,
/// pero solo con https, salvo en la propia máquina.
pub fn releases_base() -> Result<String> {
    let base = env::var("JAMMM_RELEASES_URL").unwrap_or_else(|_| DEFAULT_BASE.to_owned());
    let base = base.trim_end_matches('/').to_owned();
    let local = base.starts_with("http://127.0.0.1") || base.starts_with("http://localhost");
    ensure!(
        base.starts_with("https://") || local,
        msg!(
            "JAMMM_RELEASES_URL debe usar https, salvo en localhost",
            "JAMMM_RELEASES_URL must use https, except on localhost"
        )
    );
    Ok(base)
}

/// Interpreta `1.4.0` o `v1.4.0`. Rechaza cualquier otra forma.
pub fn parse_version(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = text.trim().trim_start_matches('v').split('.');
    let mut next = || {
        let part = parts.next()?;
        (!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse::<u64>().ok())
            .flatten()
    };
    let version = (next()?, next()?, next()?);
    parts.next().is_none().then_some(version)
}

/// Etiqueta normalizada, por ejemplo `v1.4.0`. Es el único texto que llega a URLs y scripts.
pub fn normalize_tag(text: &str) -> Result<String> {
    let (major, minor, patch) = parse_version(text).with_context(|| {
        msg!(
            "Versión inválida «{text}». Usa el formato v1.4.0",
            "Invalid version «{text}». Use the format v1.4.0"
        )
    })?;
    Ok(format!("v{major}.{minor}.{patch}"))
}

/// Extrae la etiqueta de una URL como `.../releases/tag/v1.4.0`.
pub fn tag_from_url(url: &str) -> Option<String> {
    let (_, tag) = url.trim().rsplit_once("/tag/")?;
    let tag = tag.split(['?', '#', '/']).next()?;
    normalize_tag(tag).ok()
}

fn curl_program() -> &'static str {
    if cfg!(windows) { "curl.exe" } else { "curl" }
}

fn null_device() -> &'static str {
    if cfg!(windows) { "NUL" } else { "/dev/null" }
}

pub fn curl_available() -> bool {
    Command::new(curl_program())
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
}

/// Etiqueta de la última release, a partir de la redirección de `/releases/latest`.
pub fn latest_tag(base: &str) -> Result<String> {
    let out = Command::new(curl_program())
        .args(["-fsSL", "--max-time", "60", "-o", null_device()])
        .args(["-w", "%{url_effective}"])
        .arg(format!("{base}/latest"))
        .output()
        .context(tr("No se pudo ejecutar curl", "Could not run curl"))?;
    ensure!(
        out.status.success(),
        msg!(
            "No se pudo consultar la última release: {}",
            "Could not query the latest release: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )
    );
    let url = String::from_utf8_lossy(&out.stdout).into_owned();
    tag_from_url(&url).with_context(|| {
        msg!(
            "La respuesta no indica una versión: {url}",
            "The response does not name a version: {url}"
        )
    })
}

pub fn download(url: &str, dest: &Path) -> Result<()> {
    let out = Command::new(curl_program())
        .args(["-fsSL", "--retry", "2", "--max-time", "900", "-o"])
        .arg(dest)
        .arg(url)
        .output()
        .context(tr("No se pudo ejecutar curl", "Could not run curl"))?;
    ensure!(
        out.status.success(),
        msg!(
            "No se pudo descargar {url}: {}",
            "Could not download {url}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )
    );
    Ok(())
}

/// Comprueba un archivo contra el contenido de `SHA256SUMS`.
pub fn verify_checksum(sums: &str, name: &str, file: &Path) -> Result<()> {
    let expected = sums
        .lines()
        .filter_map(|line| {
            let (hash, rest) = line.trim().split_once(char::is_whitespace)?;
            (rest.trim().trim_start_matches('*') == name).then(|| hash.to_ascii_lowercase())
        })
        .next()
        .with_context(|| {
            msg!(
                "SHA256SUMS no incluye {name}",
                "SHA256SUMS does not include {name}"
            )
        })?;
    ensure!(
        !name.is_empty() && !name.contains(['/', '\\']),
        msg!("Nombre de archivo no válido", "Invalid file name")
    );
    ensure!(
        fs::symlink_metadata(file)
            .with_context(|| msg!("No se pudo leer {name}", "Could not read {name}"))?
            .file_type()
            .is_file(),
        msg!(
            "{name} no es un archivo regular",
            "{name} is not a regular file"
        )
    );
    let actual = sha256_hex(
        &fs::read(file).with_context(|| msg!("No se pudo leer {name}", "Could not read {name}"))?,
    );
    if actual != expected {
        bail!(msg!(
            "La huella SHA-256 de {name} no coincide. Se canceló la actualización.",
            "The SHA-256 checksum of {name} does not match. The update was cancelled."
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_strict_versions() {
        assert_eq!(parse_version("v1.4.0"), Some((1, 4, 0)));
        assert_eq!(parse_version("1.10.2"), Some((1, 10, 2)));
        for bad in [
            "1.4",
            "v1.4.0.1",
            "v1.x.0",
            "v+1.4.0",
            "1..0",
            "",
            "v1.4.0-rc1",
            "1.4.0; rm",
        ] {
            assert_eq!(parse_version(bad), None, "{bad}");
        }
        assert!(parse_version("v1.5.0") > parse_version("v1.4.9"));
        assert_eq!(normalize_tag("01.4.0").unwrap(), "v1.4.0");
        assert!(normalize_tag("latest").is_err());
    }

    #[test]
    fn extracts_the_tag_from_the_release_url() {
        let base = "https://github.com/guillermo259/jammmoptimizer/releases/tag/v1.4.0";
        assert_eq!(tag_from_url(base).as_deref(), Some("v1.4.0"));
        assert_eq!(
            tag_from_url(&format!("{base}?x=1\n")).as_deref(),
            Some("v1.4.0")
        );
        assert_eq!(tag_from_url("https://github.com/x/y/releases"), None);
        assert_eq!(
            tag_from_url("https://github.com/x/y/releases/tag/nightly"),
            None
        );
    }

    #[test]
    fn checksum_file_is_matched_by_name() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("instalar-jammm.sh");
        fs::write(&file, b"abc").unwrap();
        let good = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let sums = format!("{good}  instalar-jammm.sh\n{}  otro\n", "0".repeat(64));
        verify_checksum(&sums, "instalar-jammm.sh", &file).unwrap();
        verify_checksum(
            &format!("{} *instalar-jammm.sh", good.to_uppercase()),
            "instalar-jammm.sh",
            &file,
        )
        .unwrap();
        assert!(verify_checksum(&sums, "install.ps1", &file).is_err());
        let bad = format!("{}  instalar-jammm.sh", "1".repeat(64));
        assert!(verify_checksum(&bad, "instalar-jammm.sh", &file).is_err());
    }

    #[test]
    fn remote_mirrors_must_use_https() {
        // SAFETY: las pruebas de este módulo no leen el entorno en paralelo.
        unsafe { env::set_var("JAMMM_RELEASES_URL", "http://example.com/releases") };
        assert!(releases_base().is_err());
        unsafe { env::set_var("JAMMM_RELEASES_URL", "http://127.0.0.1:9/releases/") };
        assert_eq!(releases_base().unwrap(), "http://127.0.0.1:9/releases");
        unsafe { env::remove_var("JAMMM_RELEASES_URL") };
        assert_eq!(releases_base().unwrap(), DEFAULT_BASE);
    }
}
