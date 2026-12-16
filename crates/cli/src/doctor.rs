use crate::maintenance::{
    self, Outcome, command_file, find_in_path, finish, install_dir, release::curl_available,
};
use clap::Parser;
use serde_json::{Value, json};
use std::{env, process::ExitCode};

#[derive(Parser)]
#[command(
    name = "jammm doctor",
    about = "Revisa la instalación y el motor libvips sin modificar archivos"
)]
struct Args {
    /// Un único objeto JSON en la salida estándar
    #[arg(long)]
    ai: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Ok,
    Info,
    Warning,
    Error,
}

impl Level {
    fn icon(self) -> &'static str {
        match self {
            Self::Ok => "✅",
            Self::Info => "ℹ️ ",
            Self::Warning => "⚠️ ",
            Self::Error => "❌",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

struct Check {
    id: &'static str,
    level: Level,
    detail: String,
}

fn check(id: &'static str, level: Level, detail: impl Into<String>) -> Check {
    Check {
        id,
        level,
        detail: detail.into(),
    }
}

fn engine_check() -> Check {
    let configured = env::var("JAMMM_LIBVIPS").ok();
    match jammmoptimizer_core::libvips_version() {
        Ok(version) => check(
            "libvips",
            Level::Ok,
            match configured {
                Some(path) => format!("libvips {version} cargada desde JAMMM_LIBVIPS={path}"),
                None => format!("libvips {version} cargada correctamente"),
            },
        ),
        Err(error) => check("libvips", Level::Error, format!("{error:#}")),
    }
}

fn run_checks() -> Vec<Check> {
    let mut checks = vec![check(
        "version",
        Level::Ok,
        format!("JammmOptimizer {}", env!("CARGO_PKG_VERSION")),
    )];
    checks.push(match env::current_exe() {
        Ok(path) => check("executable", Level::Ok, maintenance::display(&path)),
        Err(error) => check(
            "executable",
            Level::Warning,
            format!("No se pudo determinar el ejecutable: {error}"),
        ),
    });
    checks.push(engine_check());
    let commands = find_in_path(command_file(), env::var_os("PATH"));
    checks.push(if commands.is_empty() {
        check(
            "path",
            Level::Warning,
            "El comando jammm no está en PATH. Abre una terminal nueva o revisa la instalación.",
        )
    } else {
        check(
            "path",
            Level::Ok,
            commands
                .iter()
                .map(|p| maintenance::display(p))
                .collect::<Vec<_>>()
                .join(", "),
        )
    });
    match install_dir() {
        Some(dir) if dir.is_dir() => {
            checks.push(check("install", Level::Ok, maintenance::display(&dir)));
            let missing: Vec<_> = ["LICENSE", "THIRD_PARTY_NOTICES.md"]
                .into_iter()
                .filter(|name| !dir.join(name).is_file())
                .collect();
            checks.push(if missing.is_empty() {
                check(
                    "notices",
                    Level::Ok,
                    "LICENSE y THIRD_PARTY_NOTICES.md instalados",
                )
            } else {
                check(
                    "notices",
                    Level::Warning,
                    format!("Faltan en la instalación: {}", missing.join(", ")),
                )
            });
        }
        _ => checks.push(check(
            "install",
            Level::Info,
            "No hay instalación de usuario (es normal si ejecutas target/release).",
        )),
    }
    checks.push(if curl_available() {
        check("updater", Level::Ok, "curl disponible para jammm update")
    } else {
        check(
            "updater",
            Level::Info,
            "curl no está en PATH. jammm update lo necesita.",
        )
    });
    checks
}

fn outcome(checks: &[Check]) -> Outcome {
    let success = checks.iter().all(|item| item.level != Level::Error);
    let mut text = vec![format!(
        "JammmOptimizer doctor · {}",
        env!("CARGO_PKG_VERSION")
    )];
    text.extend(
        checks
            .iter()
            .map(|item| format!("{} {}: {}", item.level.icon(), item.id, item.detail)),
    );
    text.push(if success {
        "Diagnóstico: componentes necesarios encontrados.".into()
    } else {
        "Diagnóstico: hay errores. Vuelve a ejecutar el instalador o revisa JAMMM_LIBVIPS.".into()
    });
    let list: Vec<Value> = checks
        .iter()
        .map(|item| json!({"id": item.id, "level": item.level.name(), "detail": item.detail}))
        .collect();
    Outcome {
        json: json!({
            "schemaVersion": 1, "success": success, "command": "doctor",
            "version": env!("CARGO_PKG_VERSION"), "checks": list,
        }),
        text,
        success,
    }
}

pub fn main() -> ExitCode {
    let args = Args::parse_from(env::args_os().skip(1));
    finish(args.ai, Ok(outcome(&run_checks())))
}
