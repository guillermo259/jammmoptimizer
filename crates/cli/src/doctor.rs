use std::{
    collections::HashSet,
    env,
    ffi::OsString,
    path::{Path, PathBuf},
    process::ExitCode,
};

fn status(ok: bool) -> &'static str {
    if ok { "correcto" } else { "no encontrado" }
}

fn library_name() -> &'static str {
    if cfg!(windows) {
        "libvips-42.dll"
    } else {
        "libvips-cpp.so.42"
    }
}

fn command_name() -> &'static str {
    if cfg!(windows) { "jammm.exe" } else { "jammm" }
}

fn find_in_path(name: &str, path: Option<OsString>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    path.map(|value| env::split_paths(&value).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .map(|dir| dir.join(name))
        .filter(|candidate| candidate.is_file() && seen.insert(candidate.clone()))
        .collect()
}

fn install_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|dir| dir.join("Programs").join("JammmOptimizer"))
    }
    #[cfg(not(windows))]
    {
        env::var_os("HOME")
            .map(PathBuf::from)
            .map(|dir| dir.join(".local/opt/JammmOptimizer"))
    }
}

fn check_library(exe: Option<&Path>) -> (PathBuf, bool) {
    let dir = exe
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let lib = dir.join(library_name());
    let ok = lib.is_file();
    (lib, ok)
}

pub fn main() -> ExitCode {
    println!("JammmOptimizer doctor · {}", env!("CARGO_PKG_VERSION"));
    let exe = env::current_exe().ok();
    match &exe {
        Some(path) => println!("Ejecutable: {}", path.display()),
        None => println!("Ejecutable: no se pudo determinar"),
    }

    let (library, library_ok) = check_library(exe.as_deref());
    println!(
        "Biblioteca {}: {} ({})",
        library_name(),
        status(library_ok),
        library.display()
    );

    let commands = find_in_path(command_name(), env::var_os("PATH"));
    if commands.is_empty() {
        println!(
            "Comando jammm en PATH: no encontrado. Abre una terminal nueva o revisa la instalación."
        );
    } else {
        for command in &commands {
            println!("Comando jammm en PATH: correcto ({})", command.display());
        }
    }

    match install_dir() {
        Some(dir) if dir.is_dir() => {
            let license = dir.join("LICENSE").is_file();
            println!("Instalación de usuario: {}", dir.display());
            println!("Aviso de licencia instalado: {}", status(license));
        }
        _ => println!("Instalación de usuario: no detectada (normal si ejecutas target/release)."),
    }

    if library_ok {
        println!("Diagnóstico: componentes necesarios encontrados.");
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "Diagnóstico: falta {}. Vuelve a ejecutar el instalador o copia la biblioteca junto al ejecutable.",
            library_name()
        );
        ExitCode::FAILURE
    }
}
