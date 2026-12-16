//! `jammm update`: descarga el instalador de una release, comprueba su huella SHA-256
//! contra `SHA256SUMS` y lo ejecuta.
use super::{
    Outcome, display, finish, install_dir, ps_quote,
    release::{
        curl_available, download, latest_tag, normalize_tag, parse_version, releases_base,
        verify_checksum,
    },
    spawn_after_exit, wait_for_exit_script,
};
use anyhow::{Context, Result, bail, ensure};
use clap::Parser;
use serde_json::json;
use std::{
    fs,
    path::Path,
    process::{Command, ExitCode},
};

#[derive(Parser)]
#[command(
    name = "jammm update",
    about = "Actualiza JammmOptimizer desde GitHub Releases. Sin --yes solo informa de la versión disponible"
)]
struct Args {
    /// Descarga e instala la versión indicada
    #[arg(long)]
    yes: bool,
    /// Versión concreta, por ejemplo v1.5.0. Sin ella se usa la última release
    #[arg(long = "version", value_name = "VERSION")]
    target: Option<String>,
    /// Permite reinstalar la misma versión o instalar una anterior
    #[arg(long)]
    force: bool,
    /// Un único objeto JSON en la salida estándar
    #[arg(long)]
    ai: bool,
}

fn installer_name() -> &'static str {
    if cfg!(windows) {
        "install.ps1"
    } else {
        "instalar-jammm.sh"
    }
}

fn windows_script(installer: &Path, tag: &str, folder: &Path, log: &Path) -> String {
    format!(
        "{wait}$log = {log}\n\
         \"inicio $(Get-Date -Format o)\" | Out-File -LiteralPath $log\n\
         try {{ & {installer} -Version {tag} *>> $log; \"fin con código $LASTEXITCODE\" | Out-File -Append -LiteralPath $log }} catch {{ $_ | Out-File -Append -LiteralPath $log }}\n\
         Remove-Item -LiteralPath {folder} -Recurse -Force -ErrorAction SilentlyContinue\n\
         Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue\n",
        wait = wait_for_exit_script(),
        log = ps_quote(&display(log)),
        installer = ps_quote(&display(installer)),
        tag = ps_quote(tag),
        folder = ps_quote(&display(folder)),
    )
}

/// Descarga y verifica el instalador. Devuelve la carpeta temporal que lo contiene.
fn fetch_installer(base: &str, tag: &str) -> Result<std::path::PathBuf> {
    let folder = tempfile::Builder::new()
        .prefix("jammm-update-")
        .tempdir()
        .context("No se pudo crear una carpeta temporal")?
        .keep();
    let result = (|| {
        let name = installer_name();
        let sums = folder.join("SHA256SUMS");
        download(&format!("{base}/download/{tag}/SHA256SUMS"), &sums)?;
        let installer = folder.join(name);
        download(&format!("{base}/download/{tag}/{name}"), &installer)?;
        verify_checksum(&fs::read_to_string(&sums)?, name, &installer)
    })();
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&folder);
        return Err(error);
    }
    Ok(folder)
}

fn run(args: &Args) -> Result<Outcome> {
    ensure!(
        curl_available(),
        "jammm update necesita curl, que no se encontró en PATH"
    );
    let base = releases_base()?;
    let current_text = env!("CARGO_PKG_VERSION");
    let current = parse_version(current_text).context("Versión actual inválida")?;
    let tag = match &args.target {
        Some(version) => normalize_tag(version)?,
        None => latest_tag(&base)?,
    };
    let target = parse_version(&tag).context("Versión de destino inválida")?;
    let newer = target > current;
    let mut json = json!({
        "schemaVersion": 1, "success": true, "command": "update",
        "currentVersion": current_text, "targetVersion": tag.trim_start_matches('v'),
        "updateAvailable": newer, "dryRun": !args.yes, "applied": false, "deferred": false,
        "installDir": install_dir().map(|dir| display(&dir)),
    });
    let say = |json: &mut serde_json::Value, line: String| -> Vec<String> {
        json["message"] = line.clone().into();
        vec![line]
    };
    if !newer && !args.force {
        let line = format!(
            "Ya tienes la versión {current_text}. Usa --force para reinstalar o cambiar a otra."
        );
        let text = say(&mut json, line);
        return Ok(Outcome {
            json,
            text,
            success: true,
        });
    }
    if !args.yes {
        let line = format!(
            "{} {current_text} → {}. Ejecuta jammm update --yes para instalarla.",
            if newer {
                "Hay una versión nueva:"
            } else {
                "Se instalaría:"
            },
            tag.trim_start_matches('v')
        );
        let text = say(&mut json, line);
        return Ok(Outcome {
            json,
            text,
            success: true,
        });
    }
    let folder = fetch_installer(&base, &tag)?;
    let installer = folder.join(installer_name());
    if cfg!(windows) {
        let log = std::env::temp_dir().join("jammm-update.log");
        spawn_after_exit(&windows_script(&installer, &tag, &folder, &log))?;
        json["deferred"] = true.into();
        json["log"] = display(&log).into();
        let line = format!(
            "La actualización a {tag} termina en unos segundos, cuando este comando se cierre. Registro: {}",
            display(&log)
        );
        let text = say(&mut json, line);
        return Ok(Outcome {
            json,
            text,
            success: true,
        });
    }
    let run = if args.ai {
        Command::new("bash").arg(&installer).output().map(|out| {
            json["installerOutput"] = String::from_utf8_lossy(&out.stdout)
                .trim()
                .to_owned()
                .into();
            out.status
        })
    } else {
        Command::new("bash").arg(&installer).status()
    };
    let _ = fs::remove_dir_all(&folder);
    let status = run.context("No se pudo ejecutar bash")?;
    if !status.success() {
        bail!("El instalador terminó con error ({status})");
    }
    json["applied"] = true.into();
    let line = format!("JammmOptimizer se actualizó a {tag}.");
    let text = say(&mut json, line);
    Ok(Outcome {
        json,
        text,
        success: true,
    })
}

pub fn main() -> ExitCode {
    let args = Args::parse_from(std::env::args_os().skip(1));
    finish(args.ai, run(&args))
}
