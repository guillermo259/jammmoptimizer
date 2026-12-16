#![cfg(unix)]
//! Pruebas de `doctor`, `uninstall` y `update` con un HOME aislado y un servidor de releases local.
use serde_json::Value;
use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
    net::TcpListener,
    os::unix::fs::symlink,
    path::Path,
    process::{Command, Output},
    thread,
};
use tempfile::tempdir;

fn jammm(home: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_jammm"));
    command.env("JAMMM_LANG", "es");
    command.args(args).env("HOME", home);
    for (key, value) in envs {
        command.env(key, value);
    }
    command.output().unwrap()
}

fn json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
        panic!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn doctor_ai_reports_every_check_and_fails_for_a_broken_engine() {
    let home = tempdir().unwrap();
    let ok = jammm(home.path(), &["doctor", "--ai"], &[]);
    assert!(ok.status.success());
    let report = json(&ok);
    assert_eq!(report["success"], true);
    assert_eq!(report["command"], "doctor");
    let checks = report["checks"].as_array().unwrap();
    let ids: Vec<_> = checks.iter().map(|c| c["id"].as_str().unwrap()).collect();
    for id in [
        "version",
        "executable",
        "libvips",
        "path",
        "install",
        "updater",
    ] {
        assert!(ids.contains(&id), "falta {id} en {ids:?}");
    }
    let libvips = checks.iter().find(|c| c["id"] == "libvips").unwrap();
    assert_eq!(libvips["level"], "ok");

    let missing = home.path().join("no-existe.so");
    let broken = jammm(
        home.path(),
        &["doctor", "--ai"],
        &[("JAMMM_LIBVIPS", missing.to_str().unwrap())],
    );
    assert_eq!(broken.status.code(), Some(1));
    let report = json(&broken);
    assert_eq!(report["success"], false);
    let libvips = report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "libvips")
        .unwrap();
    assert_eq!(libvips["level"], "error");
}

fn fake_install(home: &Path, extra: bool) {
    let apps = home.join(".local/opt/JammmOptimizer");
    let bin = home.join(".local/bin");
    for file in [
        "jammm",
        "jammmoptimizer",
        "imgopt",
        "libvips-cpp.so.42",
        "README.md",
        "LICENSE",
        "docs/agentes.md",
        "skills/jammmoptimizer/SKILL.md",
        "skills/jammmoptimizer/agents/openai.yaml",
    ] {
        let path = apps.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"x").unwrap();
    }
    if extra {
        fs::write(apps.join("notas-del-usuario.txt"), b"mis notas").unwrap();
    }
    fs::create_dir_all(&bin).unwrap();
    for name in ["jammm", "jammmoptimizer"] {
        symlink(apps.join(name), bin.join(name)).unwrap();
    }
    // Un enlace con el mismo nombre que apunta a otro programa no es nuestro.
    symlink("/usr/bin/env", bin.join("imgopt")).unwrap();
    fs::write(
        home.join(".bashrc"),
        "# JammmOptimizer\nexport PATH=\"$HOME/.local/bin:$PATH\"\n",
    )
    .unwrap();
}

#[test]
fn uninstall_without_yes_only_reports() {
    let home = tempdir().unwrap();
    fake_install(home.path(), true);
    let out = jammm(home.path(), &["uninstall", "--ai"], &[]);
    assert!(out.status.success());
    let report = json(&out);
    assert_eq!(report["dryRun"], true);
    assert_eq!(report["removed"], false);
    assert!(
        strings(&report["remove"])
            .iter()
            .any(|p| p.ends_with("/jammm"))
    );
    assert!(home.path().join(".local/opt/JammmOptimizer/jammm").exists());
    assert!(home.path().join(".local/bin/jammm").exists());
}

#[test]
fn uninstall_removes_only_what_the_installer_created() {
    let home = tempdir().unwrap();
    fake_install(home.path(), true);
    let personal = home.path().join(".local/opt/JammmOptimizer/personal");
    fs::create_dir(&personal).unwrap();
    let out = jammm(home.path(), &["uninstall", "--yes", "--ai"], &[]);
    assert!(personal.is_dir());
    assert!(out.status.success());
    let report = json(&out);
    assert_eq!(report["removed"], true);

    let apps = home.path().join(".local/opt/JammmOptimizer");
    let bin = home.path().join(".local/bin");
    assert!(!apps.join("jammm").exists());
    assert!(!apps.join("docs").exists(), "las carpetas vacías se quitan");
    assert!(!bin.join("jammm").exists() && !bin.join("jammmoptimizer").exists());
    // Lo ajeno se conserva y se informa.
    assert!(apps.join("notas-del-usuario.txt").exists());
    assert!(
        fs::symlink_metadata(bin.join("imgopt"))
            .unwrap()
            .is_symlink()
    );
    let kept = report["keep"].as_array().unwrap();
    assert!(kept.iter().any(|k| {
        k["path"]
            .as_str()
            .unwrap()
            .ends_with("notas-del-usuario.txt")
    }));
    assert!(
        kept.iter()
            .any(|k| k["path"].as_str().unwrap().ends_with("/imgopt"))
    );
    // El perfil del shell no se toca, pero se avisa.
    assert!(
        fs::read_to_string(home.path().join(".bashrc"))
            .unwrap()
            .contains("# JammmOptimizer")
    );
    assert!(
        strings(&report["notes"])
            .iter()
            .any(|n| n.contains(".bashrc"))
    );
}

#[test]
fn uninstall_removes_the_whole_folder_when_nothing_else_is_inside() {
    let home = tempdir().unwrap();
    fake_install(home.path(), false);
    let out = jammm(home.path(), &["uninstall", "--yes"], &[]);
    assert!(out.status.success());
    assert!(!home.path().join(".local/opt/JammmOptimizer").exists());
    let again = jammm(home.path(), &["uninstall", "--yes", "--ai"], &[]);
    let report = json(&again);
    assert_eq!(report["success"], true);
    assert_eq!(report["installed"], false);
}

/// Servidor HTTP mínimo que sirve rutas fijas. Vive hasta que termina el proceso de pruebas.
fn serve(files: HashMap<String, Vec<u8>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buffer = [0u8; 4096];
            let read = stream.read(&mut buffer).unwrap_or(0);
            let request = String::from_utf8_lossy(&buffer[..read]).into_owned();
            let path = request.split_whitespace().nth(1).unwrap_or("/").to_owned();
            let response = match files.get(&path) {
                Some(body) => {
                    let mut data = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .into_bytes();
                    data.extend_from_slice(body);
                    data
                }
                None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    .to_vec(),
            };
            let _ = stream.write_all(&response);
        }
    });
    format!("http://127.0.0.1:{}/releases", address.port())
}

fn sha256(data: &[u8]) -> String {
    let dir = tempdir().unwrap();
    let file = dir.path().join("data");
    fs::write(&file, data).unwrap();
    let out = Command::new("sha256sum").arg(&file).output().unwrap();
    String::from_utf8(out.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .to_owned()
}

const INSTALLER: &[u8] = b"#!/usr/bin/env bash\necho instalado > \"$HOME/marcador-instalador\"\necho salida-del-instalador\n";

fn releases() -> String {
    let mut files = HashMap::new();
    files.insert(
        "/releases/download/v9.9.9/instalar-jammm.sh".to_owned(),
        INSTALLER.to_vec(),
    );
    files.insert(
        "/releases/download/v9.9.9/SHA256SUMS".to_owned(),
        format!(
            "{}  instalar-jammm.sh\n{}  otro\n",
            sha256(INSTALLER),
            "0".repeat(64)
        )
        .into_bytes(),
    );
    // Misma descarga, pero con una huella que no corresponde al instalador.
    files.insert(
        "/releases/download/v9.9.8/instalar-jammm.sh".to_owned(),
        INSTALLER.to_vec(),
    );
    files.insert(
        "/releases/download/v9.9.8/SHA256SUMS".to_owned(),
        format!("{}  instalar-jammm.sh\n", "a".repeat(64)).into_bytes(),
    );
    serve(files)
}

#[test]
fn update_reports_first_and_installs_only_with_yes() {
    let base = releases();
    let home = tempdir().unwrap();
    let envs = [("JAMMM_RELEASES_URL", base.as_str())];
    let marker = home.path().join("marcador-instalador");

    let plan = jammm(
        home.path(),
        &["update", "--version", "v9.9.9", "--ai"],
        &envs,
    );
    assert!(
        plan.status.success(),
        "{}",
        String::from_utf8_lossy(&plan.stderr)
    );
    let report = json(&plan);
    assert_eq!(report["targetVersion"], "9.9.9");
    assert_eq!(report["updateAvailable"], true);
    assert_eq!(report["dryRun"], true);
    assert_eq!(report["applied"], false);
    assert!(!marker.exists());

    let apply = jammm(
        home.path(),
        &["update", "--version", "9.9.9", "--yes", "--ai"],
        &envs,
    );
    assert!(
        apply.status.success(),
        "{}",
        String::from_utf8_lossy(&apply.stderr)
    );
    let report = json(&apply);
    assert_eq!(report["applied"], true);
    assert!(
        report["installerOutput"]
            .as_str()
            .unwrap()
            .contains("salida-del-instalador")
    );
    assert_eq!(fs::read_to_string(&marker).unwrap().trim(), "instalado");
}

#[test]
fn update_rejects_a_download_whose_checksum_does_not_match() {
    let base = releases();
    let home = tempdir().unwrap();
    let out = jammm(
        home.path(),
        &["update", "--version", "v9.9.8", "--yes", "--ai"],
        &[("JAMMM_RELEASES_URL", base.as_str())],
    );
    assert_eq!(out.status.code(), Some(1));
    let report = json(&out);
    assert_eq!(report["success"], false);
    assert!(
        report["error"]["message"]
            .as_str()
            .unwrap()
            .contains("no coincide")
    );
    assert!(
        !home.path().join("marcador-instalador").exists(),
        "no se debe ejecutar un instalador sin verificar"
    );
}

#[test]
fn update_does_not_downgrade_without_force_and_validates_versions() {
    let base = releases();
    let home = tempdir().unwrap();
    let envs = [("JAMMM_RELEASES_URL", base.as_str())];
    let old = jammm(
        home.path(),
        &["update", "--version", "v0.0.1", "--yes", "--ai"],
        &envs,
    );
    assert!(old.status.success());
    let report = json(&old);
    assert_eq!(report["updateAvailable"], false);
    assert_eq!(report["applied"], false);
    assert!(report["message"].as_str().unwrap().contains("--force"));

    for bad in ["latest", "1.4", "v1.4.0; rm -rf /"] {
        let out = jammm(home.path(), &["update", "--version", bad, "--ai"], &envs);
        assert_eq!(out.status.code(), Some(1), "{bad}");
        assert_eq!(json(&out)["success"], false);
    }
    let insecure = jammm(
        home.path(),
        &["update", "--version", "v9.9.9", "--ai"],
        &[("JAMMM_RELEASES_URL", "http://ejemplo.invalid/releases")],
    );
    assert_eq!(insecure.status.code(), Some(1));
}
