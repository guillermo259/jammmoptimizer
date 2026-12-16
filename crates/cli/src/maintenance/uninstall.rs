//! `jammm uninstall`: quita solo lo que instalaron los scripts de instalación.
use super::{
    COMMANDS, Outcome, bin_dir, display, finish, install_dir, installed_files, ps_quote,
    spawn_after_exit, wait_for_exit_script,
};
use anyhow::{Context, Result, ensure};
use clap::Parser;
use serde_json::json;
use std::{
    collections::HashSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Parser)]
#[command(
    name = "jammm uninstall",
    about = "Elimina la instalación de usuario de JammmOptimizer. Sin --yes solo muestra qué se quitaría"
)]
struct Args {
    /// Confirma y elimina los archivos
    #[arg(long)]
    yes: bool,
    /// Un único objeto JSON en la salida estándar
    #[arg(long)]
    ai: bool,
}

#[derive(Default)]
struct Plan {
    dir: PathBuf,
    installed: bool,
    files: Vec<PathBuf>,
    links: Vec<PathBuf>,
    keep: Vec<(PathBuf, String)>,
    notes: Vec<String>,
}

fn walk(dir: &Path, found: &mut Vec<(PathBuf, bool)>) -> Result<()> {
    for entry in fs::read_dir(dir).with_context(|| format!("No se pudo leer {}", dir.display()))? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(&entry.path(), found)?;
        } else {
            found.push((entry.path(), kind.is_symlink()));
        }
    }
    Ok(())
}

fn profile_notes(notes: &mut Vec<String>) {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return;
    };
    let zsh = std::env::var_os("ZDOTDIR").map_or_else(|| home.clone(), PathBuf::from);
    for profile in [home.join(".bashrc"), zsh.join(".zshrc")] {
        if fs::read_to_string(&profile).is_ok_and(|text| text.contains("# JammmOptimizer")) {
            notes.push(format!(
                "El instalador añadió el PATH a {}. No lo modifico: borra a mano las líneas «# JammmOptimizer» y «export PATH=...» si quieres quitarlo.",
                display(&profile)
            ));
        }
    }
}

fn plan() -> Result<Plan> {
    let dir = install_dir().context("No se pudo determinar la carpeta de instalación")?;
    let mut plan = Plan {
        dir: dir.clone(),
        ..Plan::default()
    };
    match fs::symlink_metadata(&dir) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(plan),
        Err(error) => return Err(error).context("No se pudo revisar la carpeta de instalación"),
        Ok(meta) => {
            ensure!(
                !meta.file_type().is_symlink(),
                "La carpeta de instalación es un enlace simbólico: {}",
                display(&dir)
            );
            ensure!(meta.is_dir(), "{} no es una carpeta", display(&dir));
        }
    }
    plan.installed = true;
    let known: HashSet<PathBuf> = installed_files()
        .iter()
        .map(|name| dir.join(name))
        .collect();
    let mut found = vec![];
    walk(&dir, &mut found)?;
    found.sort();
    for (path, symlink) in found {
        if symlink {
            plan.keep.push((path, "enlace simbólico".into()));
        } else if known.contains(&path) {
            plan.files.push(path);
        } else {
            plan.keep
                .push((path, "no lo instaló JammmOptimizer".into()));
        }
    }
    if !cfg!(windows)
        && let Some(bin) = bin_dir()
    {
        for name in COMMANDS {
            let link = bin.join(name);
            match fs::symlink_metadata(&link) {
                Ok(meta) if meta.file_type().is_symlink() => {
                    if fs::read_link(&link).is_ok_and(|target| target == dir.join(name)) {
                        plan.links.push(link);
                    } else {
                        plan.keep.push((link, "apunta a otra instalación".into()));
                    }
                }
                Ok(_) => plan
                    .keep
                    .push((link, "no es un enlace de JammmOptimizer".into())),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error).context("No se pudo revisar ~/.local/bin"),
            }
        }
        profile_notes(&mut plan.notes);
    }
    if cfg!(windows) {
        plan.notes
            .push("También se quitará la carpeta de instalación del PATH del usuario.".into());
    }
    Ok(plan)
}

/// Borra las carpetas vacías de abajo arriba, incluida la raíz si queda vacía.
fn remove_empty_dirs(dir: &Path) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                remove_empty_dirs(&entry.path());
            }
        }
    }
    let _ = fs::remove_dir(dir);
}

fn windows_script(plan: &Plan) -> String {
    let files: Vec<String> = installed_files()
        .iter()
        .map(|name| ps_quote(&name.replace('/', "\\")))
        .collect();
    let dest = ps_quote(&display(&plan.dir));
    format!(
        "{wait}$dest = {dest}\n\
         $log = Join-Path ([IO.Path]::GetTempPath()) 'jammm-uninstall.log'\n\
         try {{\n\
         \x20 foreach ($f in @({files})) {{ Remove-Item -LiteralPath (Join-Path $dest $f) -Force -ErrorAction SilentlyContinue }}\n\
         \x20 foreach ($d in @('skills\\jammmoptimizer\\agents','skills\\jammmoptimizer','skills','docs')) {{\n\
         \x20   $p = Join-Path $dest $d\n\
         \x20   if ((Test-Path -LiteralPath $p) -and -not (Get-ChildItem -LiteralPath $p -Force | Select-Object -First 1)) {{ Remove-Item -LiteralPath $p -Force }}\n\
         \x20 }}\n\
         \x20 if ((Test-Path -LiteralPath $dest) -and -not (Get-ChildItem -LiteralPath $dest -Force | Select-Object -First 1)) {{ Remove-Item -LiteralPath $dest -Force }}\n\
         \x20 $userPath = [Environment]::GetEnvironmentVariable('Path','User')\n\
         \x20 if ($userPath) {{\n\
         \x20   $kept = @($userPath -split ';' | Where-Object {{ $_ -and ($_.TrimEnd('\\') -ne $dest.TrimEnd('\\')) }})\n\
         \x20   [Environment]::SetEnvironmentVariable('Path', ($kept -join ';'), 'User')\n\
         \x20 }}\n\
         \x20 'ok' | Out-File -LiteralPath $log\n\
         }} catch {{ $_ | Out-File -LiteralPath $log }}\n\
         Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue\n",
        wait = wait_for_exit_script(),
        files = files.join(","),
    )
}

fn run(args: &Args) -> Result<Outcome> {
    let plan = plan()?;
    let paths = |items: &[PathBuf]| items.iter().map(|p| display(p)).collect::<Vec<_>>();
    let keep: Vec<_> = plan
        .keep
        .iter()
        .map(|(path, reason)| json!({"path": display(path), "reason": reason}))
        .collect();
    let mut json = json!({
        "schemaVersion": 1, "success": true, "command": "uninstall",
        "dryRun": !args.yes, "installed": plan.installed, "installDir": display(&plan.dir),
        "remove": paths(&plan.files), "removeLinks": paths(&plan.links),
        "keep": keep, "notes": plan.notes, "removed": false, "deferred": false,
    });
    let mut text = vec![];
    if !plan.installed {
        text.push(format!(
            "No hay una instalación de JammmOptimizer en {}.",
            display(&plan.dir)
        ));
        json["message"] = "No hay instalación de usuario.".into();
        return Ok(Outcome {
            json,
            text,
            success: true,
        });
    }
    text.push(format!(
        "{} {} archivos y {} enlaces de {}",
        if args.yes {
            "Se eliminan"
        } else {
            "Se eliminarían"
        },
        plan.files.len(),
        plan.links.len(),
        display(&plan.dir)
    ));
    for path in plan.files.iter().chain(&plan.links) {
        text.push(format!("  - {}", display(path)));
    }
    if !plan.keep.is_empty() {
        text.push("Se conservan estos elementos:".into());
        for (path, reason) in &plan.keep {
            text.push(format!("  · {} ({reason})", display(path)));
        }
    }
    text.extend(plan.notes.iter().map(|note| format!("Nota: {note}")));
    if !args.yes {
        text.push("No se cambió nada. Ejecuta jammm uninstall --yes para confirmar.".into());
        json["message"] = "Simulación. Usa --yes para eliminar.".into();
        return Ok(Outcome {
            json,
            text,
            success: true,
        });
    }
    if cfg!(windows) {
        spawn_after_exit(&windows_script(&plan))?;
        json["deferred"] = true.into();
        json["message"] = "La eliminación termina cuando se cierra este comando.".into();
        text.push("La eliminación termina en unos segundos, cuando este comando se cierre.".into());
    } else {
        for path in plan.files.iter().chain(&plan.links) {
            fs::remove_file(path)
                .with_context(|| format!("No se pudo borrar {}", display(path)))?;
        }
        remove_empty_dirs(&plan.dir);
        json["removed"] = true.into();
        json["message"] = "JammmOptimizer se desinstaló.".into();
        text.push("JammmOptimizer se desinstaló.".into());
    }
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
