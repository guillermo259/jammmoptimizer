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
use clap::{Command as ClapCommand, Parser};
use jammmoptimizer_core::{Lang, lang, msg, tr};
use serde_json::json;
use std::{
    fs,
    path::Path,
    process::{Command, ExitCode},
};

#[derive(Parser)]
#[command(name = "jammm update")]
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

fn localize(command: ClapCommand) -> ClapCommand {
    command
        .about(tr(
            "Actualiza JammmOptimizer desde GitHub Releases. Sin --yes solo informa de la versión disponible",
            "Updates JammmOptimizer from GitHub Releases. Without --yes it only reports the available version",
        ))
        .mut_arg("yes", |arg| {
            arg.help(tr(
                "Descarga e instala la versión indicada",
                "Download and install the selected version",
            ))
        })
        .mut_arg("target", |arg| {
            arg.help(tr(
                "Versión concreta, por ejemplo v1.6.0. Sin ella se usa la última release",
                "A specific version, for example v1.6.0. Defaults to the latest release",
            ))
        })
        .mut_arg("force", |arg| {
            arg.help(tr(
                "Permite reinstalar la misma versión o instalar una anterior",
                "Allow reinstalling the same version or installing an older one",
            ))
        })
        .mut_arg("ai", |arg| {
            arg.help(tr(
                "Un único objeto JSON en la salida estándar",
                "A single JSON object on standard output",
            ))
        })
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
         \"{start} $(Get-Date -Format o)\" | Out-File -LiteralPath $log\n\
         try {{ & {installer} -Version {tag} *>> $log; \"{finish} $LASTEXITCODE\" | Out-File -Append -LiteralPath $log }} catch {{ $_ | Out-File -Append -LiteralPath $log }}\n\
         Remove-Item -LiteralPath {folder} -Recurse -Force -ErrorAction SilentlyContinue\n\
         Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue\n",
        wait = wait_for_exit_script(),
        start = tr("inicio", "start"),
        finish = tr("fin con código", "finished with code"),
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
        .context(tr(
            "No se pudo crear una carpeta temporal",
            "Could not create a temporary folder",
        ))?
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
        msg!(
            "jammm update necesita curl, que no se encontró en PATH",
            "jammm update needs curl, which was not found in PATH"
        )
    );
    let base = releases_base()?;
    let current_text = env!("CARGO_PKG_VERSION");
    let current = parse_version(current_text)
        .context(tr("Versión actual inválida", "Invalid current version"))?;
    let tag = match &args.target {
        Some(version) => normalize_tag(version)?,
        None => latest_tag(&base)?,
    };
    let target =
        parse_version(&tag).context(tr("Versión de destino inválida", "Invalid target version"))?;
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
        let line = msg!(
            "Ya tienes la versión {current_text}. Usa --force para reinstalar o cambiar a otra.",
            "You already have version {current_text}. Use --force to reinstall or switch to another."
        );
        let text = say(&mut json, line);
        return Ok(Outcome {
            json,
            text,
            success: true,
        });
    }
    if !args.yes {
        let heading = match (newer, lang()) {
            (true, Lang::Es) => "Hay una versión nueva:",
            (false, Lang::Es) => "Se instalaría:",
            (true, Lang::En) => "A new version is available:",
            (false, Lang::En) => "Would install:",
        };
        let target_text = tag.trim_start_matches('v');
        let force = if args.force { " --force" } else { "" };
        let line = msg!(
            "{heading} {current_text} → {target_text}. Ejecuta jammm update --yes --version {tag}{force} para instalarla.",
            "{heading} {current_text} → {target_text}. Run jammm update --yes --version {tag}{force} to install it."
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
        let log_path = display(&log);
        let line = msg!(
            "La actualización a {tag} termina en unos segundos, cuando este comando se cierre. Registro: {log_path}",
            "The update to {tag} finishes in a few seconds, once this command exits. Log: {log_path}"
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
    let status = run.context(tr("No se pudo ejecutar bash", "Could not run bash"))?;
    if !status.success() {
        bail!(msg!(
            "El instalador terminó con error ({status})",
            "The installer finished with an error ({status})"
        ));
    }
    json["applied"] = true.into();
    let line = msg!(
        "JammmOptimizer se actualizó a {tag}.",
        "JammmOptimizer was updated to {tag}."
    );
    let text = say(&mut json, line);
    Ok(Outcome {
        json,
        text,
        success: true,
    })
}

pub fn main() -> ExitCode {
    let args: Args = crate::help::parse_with(std::env::args_os().skip(1), localize);
    finish(args.ai, run(&args))
}
