//! `jammm uninstall`: quita solo lo que instalaron los scripts de instalación.
use super::{
    COMMANDS, Outcome, bin_dir, display, finish, install_dir, installed_files, ps_quote,
    spawn_after_exit, wait_for_exit_script,
};
use anyhow::{Context, Result, ensure};
use clap::{Command, Parser};
use jammmoptimizer_core::{Lang, lang, msg, tr};
use serde_json::json;
use std::{
    collections::HashSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Parser)]
#[command(name = "jammm uninstall")]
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

fn localize(command: Command) -> Command {
    command
        .about(tr(
            "Elimina la instalación de usuario de JammmOptimizer. Sin --yes solo muestra qué se quitaría",
            "Removes the user installation of JammmOptimizer. Without --yes it only shows what would be removed",
        ))
        .mut_arg("yes", |arg| {
            arg.help(tr("Confirma y elimina los archivos", "Confirm and remove the files"))
        })
        .mut_arg("ai", |arg| {
            arg.help(tr(
                "Un único objeto JSON en la salida estándar",
                "A single JSON object on standard output",
            ))
        })
}

fn walk(dir: &Path, found: &mut Vec<(PathBuf, bool)>) -> Result<()> {
    for entry in fs::read_dir(dir)
        .with_context(|| msg!("No se pudo leer {}", "Could not read {}", dir.display()))?
    {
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
            notes.push(msg!(
                "El instalador añadió el PATH a {}. No lo modifico: borra a mano las líneas «# JammmOptimizer» y «export PATH=...» si quieres quitarlo.",
                "The installer added the PATH to {}. I do not edit it: delete the lines «# JammmOptimizer» and «export PATH=...» by hand if you want to remove it.",
                display(&profile)
            ));
        }
    }
}

fn plan() -> Result<Plan> {
    let dir = install_dir().context(tr(
        "No se pudo determinar la carpeta de instalación",
        "Could not determine the installation folder",
    ))?;
    let mut plan = Plan {
        dir: dir.clone(),
        ..Plan::default()
    };
    match fs::symlink_metadata(&dir) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(plan),
        Err(error) => {
            return Err(error).context(tr(
                "No se pudo revisar la carpeta de instalación",
                "Could not inspect the installation folder",
            ));
        }
        Ok(meta) => {
            ensure!(
                !meta.file_type().is_symlink(),
                msg!(
                    "La carpeta de instalación es un enlace simbólico: {}",
                    "The installation folder is a symbolic link: {}",
                    display(&dir)
                )
            );
            ensure!(
                meta.is_dir(),
                msg!("{} no es una carpeta", "{} is not a folder", display(&dir))
            );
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
            plan.keep
                .push((path, tr("enlace simbólico", "symbolic link").into()));
        } else if known.contains(&path) {
            plan.files.push(path);
        } else {
            plan.keep.push((
                path,
                tr(
                    "no lo instaló JammmOptimizer",
                    "not installed by JammmOptimizer",
                )
                .into(),
            ));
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
                        plan.keep.push((
                            link,
                            tr(
                                "apunta a otra instalación",
                                "points to another installation",
                            )
                            .into(),
                        ));
                    }
                }
                Ok(_) => plan.keep.push((
                    link,
                    tr(
                        "no es un enlace de JammmOptimizer",
                        "is not a JammmOptimizer link",
                    )
                    .into(),
                )),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(error).context(tr(
                        "No se pudo revisar ~/.local/bin",
                        "Could not inspect ~/.local/bin",
                    ));
                }
            }
        }
        profile_notes(&mut plan.notes);
    }
    if cfg!(windows) {
        plan.notes.push(
            tr(
                "También se quitará la carpeta de instalación del PATH del usuario.",
                "The installation folder will also be removed from the user PATH.",
            )
            .into(),
        );
    }
    Ok(plan)
}

// Only remove empty directories reserved by the installer.
fn remove_empty_dirs(dir: &Path) -> Result<()> {
    for name in [
        "skills/jammmoptimizer/agents",
        "skills/jammmoptimizer",
        "skills",
        "docs",
        "",
    ] {
        let path = dir.join(name);
        if path.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            match fs::remove_dir(&path) {
                Err(e)
                    if !matches!(e.kind(), ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty) =>
                {
                    return Err(e.into());
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn windows_script(plan: &Plan) -> String {
    let files: Vec<String> = plan
        .files
        .iter()
        .map(|name| ps_quote(&display(name)))
        .collect();
    let dest = ps_quote(&display(&plan.dir));
    format!(
        "{wait}$dest = {dest}\n\
         $log = Join-Path ([IO.Path]::GetTempPath()) 'jammm-uninstall.log'\n\
         try {{\n\
         \x20 foreach ($f in @({files})) {{ Remove-Item -LiteralPath  $f -Force -ErrorAction Stop }}\n\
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
        text.push(msg!(
            "No hay una instalación de JammmOptimizer en {}.",
            "There is no JammmOptimizer installation in {}.",
            display(&plan.dir)
        ));
        json["message"] = tr(
            "No hay instalación de usuario.",
            "There is no user installation.",
        )
        .into();
        return Ok(Outcome {
            json,
            text,
            success: true,
        });
    }
    let verb = match (args.yes, lang()) {
        (true, Lang::Es) => "Se eliminan",
        (false, Lang::Es) => "Se eliminarían",
        (true, Lang::En) => "Removing",
        (false, Lang::En) => "Would remove",
    };
    text.push(msg!(
        "{verb} {} archivos y {} enlaces de {}",
        "{verb} {} files and {} links from {}",
        plan.files.len(),
        plan.links.len(),
        display(&plan.dir)
    ));
    for path in plan.files.iter().chain(&plan.links) {
        text.push(format!("  - {}", display(path)));
    }
    if !plan.keep.is_empty() {
        text.push(tr("Se conservan estos elementos:", "These items are kept:").into());
        for (path, reason) in &plan.keep {
            text.push(format!("  · {} ({reason})", display(path)));
        }
    }
    text.extend(
        plan.notes
            .iter()
            .map(|note| msg!("Nota: {note}", "Note: {note}")),
    );
    if !args.yes {
        text.push(
            tr(
                "No se cambió nada. Ejecuta jammm uninstall --yes para confirmar.",
                "Nothing was changed. Run jammm uninstall --yes to confirm.",
            )
            .into(),
        );
        json["message"] = tr(
            "Simulación. Usa --yes para eliminar.",
            "Dry run. Use --yes to remove.",
        )
        .into();
        return Ok(Outcome {
            json,
            text,
            success: true,
        });
    }
    if cfg!(windows) {
        spawn_after_exit(&windows_script(&plan))?;
        json["deferred"] = true.into();
        json["message"] = tr(
            "La eliminación termina cuando se cierra este comando.",
            "Removal finishes when this command exits.",
        )
        .into();
        text.push(
            tr(
                "La eliminación termina en unos segundos, cuando este comando se cierre.",
                "Removal finishes in a few seconds, once this command exits.",
            )
            .into(),
        );
    } else {
        for path in plan.files.iter().chain(&plan.links) {
            fs::remove_file(path).with_context(|| {
                msg!("No se pudo borrar {}", "Could not delete {}", display(path))
            })?;
        }
        remove_empty_dirs(&plan.dir)?;
        json["removed"] = true.into();
        json["message"] = tr(
            "JammmOptimizer se desinstaló.",
            "JammmOptimizer was uninstalled.",
        )
        .into();
        text.push(
            tr(
                "JammmOptimizer se desinstaló.",
                "JammmOptimizer was uninstalled.",
            )
            .into(),
        );
    }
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
