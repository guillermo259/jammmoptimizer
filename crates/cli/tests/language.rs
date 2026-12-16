//! Idioma de la interfaz: se elige según la máquina y se puede fijar con JAMMM_LANG.
use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};
use tempfile::{TempDir, tempdir};

const JPEG: &[u8] = include_bytes!("fixtures/oriented.jpg");

/// Ejecuta jammm con un entorno de idioma controlado. `vars` sustituye a LANG, LC_ALL,
/// LC_MESSAGES y JAMMM_LANG, que se quitan antes para no heredar los de la máquina.
fn run(dir: &Path, args: &[&str], vars: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_jammm"));
    command.current_dir(dir).args(args);
    for name in ["LANG", "LC_ALL", "LC_MESSAGES", "JAMMM_LANG"] {
        command.env_remove(name);
    }
    for (name, value) in vars {
        command.env(name, value);
    }
    command.output().unwrap()
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

const SPANISH_WORDS: [&str; 14] = [
    "imágenes",
    "procesadas",
    "fallidas",
    "Carpeta",
    "Calidad",
    "Ejemplos",
    "Resultados",
    "Originales",
    "Estimación",
    "Muestra",
    "reducción",
    "Elige",
    "carpeta",
    "Diagnóstico",
];

fn assert_english(text: &str) {
    for word in SPANISH_WORDS {
        assert!(
            !text.contains(word),
            "texto en español «{word}» en:\n{text}"
        );
    }
    assert!(
        !text.chars().any(|c| "áéíóúñ¿¡".contains(c)),
        "caracteres del español en:\n{text}"
    );
}

fn assert_spanish(text: &str, expected: &str) {
    assert!(text.contains(expected), "falta «{expected}» en:\n{text}");
}

fn photos() -> TempDir {
    let tmp = tempdir().unwrap();
    fs::create_dir(tmp.path().join("in")).unwrap();
    fs::write(tmp.path().join("in/a.jpg"), JPEG).unwrap();
    fs::write(tmp.path().join("in/b.jpg"), JPEG).unwrap();
    tmp
}

#[test]
fn every_help_screen_is_fully_english_or_spanish() {
    let tmp = tempdir().unwrap();
    for args in [
        &["--help"][..],
        &["doctor", "--help"],
        &["update", "--help"],
        &["uninstall", "--help"],
        &["mcp", "--help"],
    ] {
        let english = text(&run(tmp.path(), args, &[("JAMMM_LANG", "en")]));
        assert_english(&english);
        assert!(english.contains("Usage"), "{english}");
        let spanish = text(&run(tmp.path(), args, &[("JAMMM_LANG", "es")]));
        assert!(
            !spanish.contains("Choose") && !spanish.contains("Examples"),
            "{spanish}"
        );
    }
    let english = text(&run(tmp.path(), &["--help"], &[("JAMMM_LANG", "en")]));
    for expected in [
        "Examples",
        "Maintenance",
        "[default: ./output]",
        "FORMAT",
        "FOLDER",
    ] {
        assert!(
            english.contains(expected),
            "falta {expected} en:\n{english}"
        );
    }
    let spanish = text(&run(tmp.path(), &["--help"], &[("JAMMM_LANG", "es")]));
    for expected in [
        "Ejemplos",
        "Mantenimiento",
        "[por defecto: ./resultado]",
        "FORMATO",
        "CARPETA",
    ] {
        assert!(
            spanish.contains(expected),
            "falta {expected} en:\n{spanish}"
        );
    }
    // El texto heredado de los comandos anteriores también sigue el idioma.
    let legacy = Command::new(env!("CARGO_BIN_EXE_imgopt"))
        .arg("--help")
        .env("JAMMM_LANG", "en")
        .output()
        .unwrap();
    assert_english(&text(&legacy));
}

#[test]
fn the_default_output_folder_follows_the_language() {
    let english = photos();
    let out = run(
        english.path(),
        &["webp", "in", "--quiet"],
        &[("JAMMM_LANG", "en")],
    );
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        english.path().join("output/optimized/a-.webp").exists()
            || english.path().join("output/optimized/a.webp").exists()
    );
    assert!(!english.path().join("resultado").exists());

    let spanish = photos();
    let out = run(
        spanish.path(),
        &["webp", "in", "--quiet"],
        &[("JAMMM_LANG", "es")],
    );
    assert!(out.status.success());
    assert!(spanish.path().join("resultado/optimized/a.webp").exists());
    assert!(!spanish.path().join("output").exists());

    // Una carpeta indicada con -o se respeta en cualquier idioma.
    let custom = photos();
    run(
        custom.path(),
        &["webp", "in", "-o", "salida", "--quiet"],
        &[("JAMMM_LANG", "en")],
    );
    assert!(custom.path().join("salida/optimized/a.webp").exists());
}

#[test]
fn the_output_marker_hides_both_default_folders_from_later_batches() {
    let tmp = photos();
    run(
        tmp.path(),
        &["webp", "in", "--quiet", "-o", "in/output"],
        &[("JAMMM_LANG", "en")],
    );
    run(
        tmp.path(),
        &["webp", "in", "--quiet", "-o", "in/resultado"],
        &[("JAMMM_LANG", "es")],
    );
    let plan = run(
        tmp.path(),
        &["webp", "in", "--dry-run", "--ai", "-o", "otra"],
        &[("JAMMM_LANG", "en")],
    );
    let report: Value = serde_json::from_slice(&plan.stdout).unwrap();
    assert_eq!(report["summary"]["total"], 2);
}

#[test]
fn reports_and_errors_are_in_english() {
    let tmp = photos();
    let out = run(
        tmp.path(),
        &["webp", "in", "-o", "x", "--sizes", "480,800"],
        &[("JAMMM_LANG", "en")],
    );
    let english = text(&out);
    assert!(out.status.success(), "{english}");
    assert_english(&english);
    for expected in [
        "processed",
        "failed",
        "variants",
        "reduction",
        "Results in",
        "Originals in",
        "quality 75",
    ] {
        assert!(
            english.contains(expected),
            "falta {expected} en:\n{english}"
        );
    }

    let spanish = text(&run(
        tmp.path(),
        &["webp", "in", "-o", "y"],
        &[("JAMMM_LANG", "es")],
    ));
    for expected in [
        "procesadas",
        "fallidas",
        "reducción",
        "Resultados en",
        "Originales en",
        "calidad 75",
    ] {
        assert_spanish(&spanish, expected);
    }

    let plan = text(&run(
        tmp.path(),
        &["webp", "in", "--dry-run", "-o", "z"],
        &[("JAMMM_LANG", "en")],
    ));
    assert_english(&plan);
    assert!(
        plan.contains("Dry run, nothing written") && plan.contains("Copy →"),
        "{plan}"
    );

    let estimate = text(&run(
        tmp.path(),
        &["webp", "in", "--estimate"],
        &[("JAMMM_LANG", "en")],
    ));
    assert_english(&estimate);
    assert!(
        estimate.contains("Estimate, nothing written")
            && estimate.contains("exact: every image was encoded"),
        "{estimate}"
    );

    let bad = run(
        tmp.path(),
        &["webp", "in", "-q", "0"],
        &[("JAMMM_LANG", "en")],
    );
    assert_eq!(bad.status.code(), Some(1));
    assert!(text(&bad).contains("--quality requires an integer from 1 to 100"));
    let same = text(&run(
        tmp.path(),
        &["webp", "in", "-o", "in"],
        &[("JAMMM_LANG", "en")],
    ));
    assert!(
        same.contains("Input and output must be different folders"),
        "{same}"
    );
    let missing = text(&run(tmp.path(), &["webp", "nada"], &[("JAMMM_LANG", "en")]));
    assert!(
        missing.contains("does not exist or is not a directory"),
        "{missing}"
    );
}

#[test]
fn json_messages_follow_the_language_but_the_keys_do_not() {
    let tmp = photos();
    let english = run(
        tmp.path(),
        &["webp", "in", "-q", "0", "--ai"],
        &[("JAMMM_LANG", "en")],
    );
    let report: Value = serde_json::from_slice(&english.stdout).unwrap();
    assert_eq!(report["success"], false);
    assert!(
        report["error"]["message"]
            .as_str()
            .unwrap()
            .contains("requires an integer")
    );

    let spanish = run(
        tmp.path(),
        &["webp", "in", "-q", "0", "--ai"],
        &[("JAMMM_LANG", "es")],
    );
    let report: Value = serde_json::from_slice(&spanish.stdout).unwrap();
    assert!(
        report["error"]["message"]
            .as_str()
            .unwrap()
            .contains("requiere un entero")
    );

    for lang in ["en", "es"] {
        let caps = run(tmp.path(), &["--capabilities"], &[("JAMMM_LANG", lang)]);
        let caps: Value = serde_json::from_slice(&caps.stdout).unwrap();
        assert!(caps["options"]["--estimate"].is_string());
        assert_eq!(
            caps["defaults"]["output"],
            if lang == "en" {
                "./output"
            } else {
                "./resultado"
            }
        );
    }
}

#[test]
fn the_language_is_detected_from_the_system_variables() {
    let tmp = photos();
    let help = |vars: &[(&str, &str)]| text(&run(tmp.path(), &["--help"], vars));
    assert!(help(&[("LANG", "es_ES.UTF-8")]).contains("Ejemplos"));
    assert!(help(&[("LANG", "es_MX")]).contains("Ejemplos"));
    assert!(help(&[("LANG", "en_US.UTF-8")]).contains("Examples"));
    assert!(help(&[("LANG", "fr_FR.UTF-8")]).contains("Examples"));
    assert!(help(&[("LANG", "C")]).contains("Examples"));
    assert!(
        help(&[]).contains("Examples"),
        "sin configuración se usa inglés"
    );
    // LC_ALL manda sobre LANG, y JAMMM_LANG sobre ambos.
    assert!(help(&[("LANG", "es_ES.UTF-8"), ("LC_ALL", "en_US.UTF-8")]).contains("Examples"));
    assert!(help(&[("LANG", "en_US.UTF-8"), ("LC_MESSAGES", "es_ES.UTF-8")]).contains("Ejemplos"));
    assert!(help(&[("LANG", "es_ES.UTF-8"), ("JAMMM_LANG", "en")]).contains("Examples"));
    assert!(help(&[("LANG", "en_US.UTF-8"), ("JAMMM_LANG", "es")]).contains("Ejemplos"));
}

#[test]
fn maintenance_commands_speak_english() {
    let home = tempdir().unwrap();
    let run_home = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_jammm"))
            .args(args)
            .env("HOME", home.path())
            .env("JAMMM_LANG", "en")
            .output()
            .unwrap()
    };
    let doctor = text(&run_home(&["doctor"]));
    assert_english(&doctor);
    assert!(
        doctor.contains("libvips 8.")
            && doctor.contains(" loaded ")
            && doctor.contains("Diagnosis: required components found."),
        "{doctor}"
    );

    let uninstall = text(&run_home(&["uninstall"]));
    assert_english(&uninstall);
    assert!(
        uninstall.contains("There is no JammmOptimizer installation"),
        "{uninstall}"
    );

    let update = text(&run_home(&["update", "--version", "v9.9.9"]));
    assert_english(&update);
    assert!(
        update.contains("A new version is available")
            && update.contains("Run jammm update --yes --version v9.9.9 to install it."),
        "{update}"
    );
    let old = text(&run_home(&["update", "--version", "v0.0.1"]));
    assert!(old.contains("You already have version"), "{old}");
    let bad = text(&run_home(&["update", "--version", "latest"]));
    assert!(bad.contains("Invalid version"), "{bad}");
}

#[test]
fn the_mcp_server_follows_the_language() {
    let tmp = photos();
    let mut results = vec![];
    for lang in ["en", "es"] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_jammm"))
            .args(["mcp", "--root"])
            .arg(tmp.path())
            .env("JAMMM_LANG", lang)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        for line in [
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"jammm_plan","arguments":{"input":"../fuera"}}}"#,
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"jammm_plan","arguments":{"input":"in","detail":"x"}}}"#,
        ] {
            writeln!(stdin, "{line}").unwrap();
        }
        drop(stdin);
        let out = child.wait_with_output().unwrap();
        let lines: Vec<Value> = String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        results.push(lines);
    }
    let (english, spanish) = (&results[0], &results[1]);
    let message = |lines: &Vec<Value>, index: usize| {
        lines[index]["result"]["structuredContent"]["error"]["message"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert!(message(english, 2).contains("Use relative paths inside the server root"));
    assert!(message(spanish, 2).contains("Usa rutas relativas dentro de la raíz"));
    assert!(message(english, 3).contains("detail must be"));
    assert!(message(spanish, 3).contains("detail debe ser"));
    let tools = |lines: &Vec<Value>| lines[1]["result"]["tools"].to_string();
    assert!(tools(english).contains("\"default\":\"output\""));
    assert!(tools(spanish).contains("\"default\":\"resultado\""));
}
