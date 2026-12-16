//! Diseño de la instalación de usuario y utilidades compartidas por `doctor`,
//! `update` y `uninstall`.
use std::{
    collections::HashSet,
    env,
    ffi::OsString,
    path::{Path, PathBuf},
};

/// Comandos que instalan los scripts de instalación.
pub const COMMANDS: [&str; 3] = ["jammm", "jammmoptimizer", "imgopt"];
/// Recursos de Linux junto a los ejecutables.
pub const LINUX_RESOURCES: [&str; 3] = [
    "libvips-cpp.so.42",
    "libvips-LICENSES.md",
    "libvips-versions.json",
];
/// Documentos que ambos instaladores copian junto a la aplicación.
pub const DOCUMENTS: [&str; 8] = [
    "README.md",
    "AGENTS.md",
    "LICENSE",
    "THIRD_PARTY_NOTICES.md",
    "docs/agentes.md",
    "docs/motor-rust.md",
    "skills/jammmoptimizer/SKILL.md",
    "skills/jammmoptimizer/agents/openai.yaml",
];
/// Archivos propios de la instalación de Windows, además de los documentos.
pub const WINDOWS_BINARIES: [&str; 7] = [
    "jammm.exe",
    "jammmoptimizer.exe",
    "imgopt.exe",
    "libvips-42.dll",
    "libvips-LICENSES.md",
    "libvips-versions.json",
    "libvips-LICENSE.txt",
];

/// Carpeta de instalación de usuario que crean los instaladores.
pub fn install_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|dir| dir.join("Programs").join("JammmOptimizer"))
    } else {
        env::var_os("HOME")
            .map(PathBuf::from)
            .map(|dir| dir.join(".local/opt/JammmOptimizer"))
    }
}

/// Carpeta con los enlaces a los comandos en Linux.
pub fn bin_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .map(|dir| dir.join(".local/bin"))
}

/// Nombre del ejecutable principal en esta plataforma.
pub fn command_file() -> &'static str {
    if cfg!(windows) { "jammm.exe" } else { "jammm" }
}

/// Todos los archivos que el instalador de esta plataforma coloca en la carpeta de instalación.
pub fn installed_files() -> Vec<String> {
    let mut files: Vec<String> = if cfg!(windows) {
        WINDOWS_BINARIES.iter().map(|s| (*s).to_owned()).collect()
    } else {
        COMMANDS
            .iter()
            .chain(LINUX_RESOURCES.iter())
            .map(|s| (*s).to_owned())
            .collect()
    };
    files.extend(DOCUMENTS.iter().map(|s| (*s).to_owned()));
    files
}

/// Ubicaciones únicas de un ejecutable dentro de una lista de carpetas tipo PATH.
pub fn find_in_path(name: &str, path: Option<OsString>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    path.map(|value| env::split_paths(&value).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .map(|dir| dir.join(name))
        .filter(|candidate| candidate.is_file() && seen.insert(candidate.clone()))
        .collect()
}

/// Resuelve una ruta para mostrarla sin romper si no existe.
pub fn display(path: &Path) -> String {
    path.display().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeSet, fs};

    fn script(name: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(name);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn words(text: &str, prefix: &str) -> BTreeSet<String> {
        let line = text
            .lines()
            .find(|line| line.starts_with(prefix))
            .unwrap_or_else(|| panic!("falta {prefix} en install.sh"));
        line[prefix.len()..]
            .trim_end_matches(')')
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn linux_layout_matches_install_sh() {
        let text = script("install.sh");
        let set = |items: &[&str]| {
            items
                .iter()
                .map(|s| (*s).to_owned())
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(words(&text, "commands=("), set(&COMMANDS));
        assert_eq!(words(&text, "resources=("), set(&LINUX_RESOURCES));
        assert_eq!(words(&text, "documents=("), set(&DOCUMENTS));
    }

    #[test]
    fn windows_layout_matches_install_ps1() {
        let text = script("install.ps1");
        let start = text
            .find("$files = @(")
            .expect("falta $files en install.ps1");
        let block = &text[start..];
        let block = &block[..block.find(')').unwrap()];
        let listed: BTreeSet<String> = block
            .split('\'')
            .skip(1)
            .step_by(2)
            .map(|name| name.replace('\\', "/"))
            .collect();
        let expected: BTreeSet<String> = WINDOWS_BINARIES
            .iter()
            .chain(DOCUMENTS.iter())
            .map(|s| (*s).to_owned())
            .collect();
        assert_eq!(listed, expected);
    }
}
