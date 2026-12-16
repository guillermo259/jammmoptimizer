use jammmoptimizer_core::{Options, Outcome, Progress, optimize, optimize_with};
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
    sync::atomic::{AtomicBool, Ordering},
};
use tempfile::{TempDir, tempdir};

const PNG: &[u8] = include_bytes!("fixtures/transparent.png");
const JPEG: &[u8] = include_bytes!("fixtures/oriented.jpg");
const TIFF: &[u8] = include_bytes!("fixtures/source.tif");

fn setup() -> TempDir {
    let dir = tempdir().unwrap();
    fs::create_dir(dir.path().join("in")).unwrap();
    dir
}
fn cli(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_jammmoptimizer"))
        .env("JAMMM_LANG", "es")
        .current_dir(dir)
        .arg("in")
        .args(args)
        .output()
        .unwrap()
}
fn json_output(result: &Output) -> Value {
    serde_json::from_slice(&result.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&result.stderr)))
}

#[test]
fn native_help_and_alias() {
    for binary in [
        env!("CARGO_BIN_EXE_imgopt"),
        env!("CARGO_BIN_EXE_jammmoptimizer"),
    ] {
        let out = Command::new(binary).arg("--help").output().unwrap();
        assert!(out.status.success());
        let help = String::from_utf8(out.stdout).unwrap();
        for flag in [
            "--quality",
            "--sizes",
            "--format",
            "--output",
            "--concurrency",
            "--report-format",
            "--no-keep-originals",
            "--overwrite",
            "--width",
        ] {
            assert!(help.contains(flag))
        }
    }
}

#[test]
fn invalid_options_before_io() {
    let tmp = tempdir().unwrap();
    for args in [
        ["-q", "0"],
        ["-q", "101"],
        ["-w", "0"],
        ["-c", "0"],
        ["-f", "gif"],
        ["-s", "0x"],
        ["-s", "1x,,2x"],
        ["-s", "abc"],
        ["-s", "1e2"],
        ["-s", "3.5w"],
        ["--report-format", "xml"],
    ] {
        let result = cli(tmp.path(), &args);
        assert_eq!(result.status.code(), Some(1));
        assert!(!String::from_utf8_lossy(&result.stderr).contains("no existe"));
    }
    assert!(!tmp.path().join("resultado").exists());
}

#[test]
fn engine_json_events_and_limits() {
    let tmp = setup();
    let in_dir = tmp.path().join("in");
    let output = in_dir.join("export");
    fs::write(in_dir.join("a.v2.PNG"), PNG).unwrap();
    fs::write(in_dir.join("b.JPG"), JPEG).unwrap();
    fs::write(in_dir.join("c.tiff"), TIFF).unwrap();
    fs::write(in_dir.join("d.jpg"), b"").unwrap();
    let opts: Options = serde_json::from_value(json!({"input":in_dir,"output":output,
        "width":80,"sizes":"0.001x,1X,1.00x,2x,480,0480w", "concurrency":2}))
    .unwrap();
    let mut events = vec![];
    let report = optimize(opts, |event| {
        events.push(serde_json::to_value(event).unwrap())
    })
    .unwrap();
    assert_eq!(events.len(), 6);
    assert_eq!(events[0], json!({"event":"started","total":4}));
    for i in 1..=4 {
        assert_eq!(events.get(i).unwrap()["completed"], i)
    }
    assert_eq!(events[5]["event"], "finished");
    assert_eq!(report.summary.processed, 3);
    assert_eq!(report.summary.failed, 1);
    assert_eq!(report.summary.variants_created, 12);
    assert_eq!(
        report.summary.original_bytes,
        (PNG.len() + JPEG.len() + TIFF.len()) as u64
    );
    let Outcome::Success(a) = &report.results[0].outcome else {
        panic!()
    };
    assert_eq!(
        a.variants.iter().map(|v| v.width).collect::<Vec<_>>(),
        [1, 80, 160, 180]
    );
    assert!(a.was_clamped_by_enlargement);
    assert_eq!(fs::read(output.join("originals/a.v2.PNG")).unwrap(), PNG);
    assert!(output.join("optimized/a.v2@2x.webp").is_file());
    for v in &a.variants {
        assert_eq!(fs::metadata(&v.path).unwrap().len(), v.optimized_bytes);
        assert_eq!(
            v.reduction_percent,
            (PNG.len() as f64 - v.optimized_bytes as f64) / PNG.len() as f64 * 100.
        );
    }
    assert!(serde_json::to_value(&report).is_ok());
}

#[test]
fn nested_output_and_overwrite() {
    let temp = setup();
    let root = temp.path();
    fs::create_dir(root.join("in/sub")).unwrap();
    fs::write(root.join("in/sub/foto.jpg"), JPEG).unwrap();
    let mut args = vec![
        "-o",
        "in/result [1]",
        "-s",
        "0.5x",
        "-f",
        "jpg",
        "--no-keep-originals",
        "--report-format",
        "json",
    ];
    let out = cli(root, &args);
    let r = json_output(&out);
    assert!(out.status.success());
    let v = &r["results"][0]["variants"][0];
    assert_eq!(v["width"], 50);
    assert_eq!(v["height"], 90);
    let file = root.join("in/result [1]/optimized/sub/foto@0.5x.jpg");
    assert!(
        !fs::read(&file)
            .unwrap()
            .windows(6)
            .any(|s| s == b"Exif\0\0")
    );
    assert!(!root.join("in/result [1]/originals").exists());
    fs::write(&file, b"old").unwrap();
    assert_eq!(cli(root, &args).status.code(), Some(1));
    assert_eq!(fs::read(&file).unwrap(), b"old");
    args.push("--overwrite");
    assert_eq!(json_output(&cli(root, &args))["summary"]["total"], 1);
    assert!(fs::read(file).unwrap().starts_with(b"\xff\xd8"));
}

#[test]
fn codecs_csv_and_errors() {
    let temp = setup();
    let root = temp.path();
    fs::write(root.join("in/a,b.png"), PNG).unwrap();
    fs::write(root.join("in/x.JPG"), b"corrupt").unwrap();
    for format in ["avif", "webp", "png", "jpeg"] {
        let out = cli(
            root,
            &["-f", format, "-o", format, "--report-format", "csv"],
        );
        assert_eq!(out.status.code(), Some(1));
        let records: Vec<_> = csv::Reader::from_reader(&out.stdout[..])
            .records()
            .map(Result::unwrap)
            .collect();
        assert_eq!(records.len(), 2);
        assert_eq!(&records[0][0], "a,b.png");
        assert_eq!(&records[0][3], if format == "png" { "" } else { "75" });
        assert!(!records[1][10].is_empty());
        assert!(Path::new(&records[0][1]).is_file());
        let readback = Command::new(env!("CARGO_BIN_EXE_imgopt"))
            .env("JAMMM_LANG", "es")
            .current_dir(root)
            .args([
                &format!("{format}/optimized"),
                "-o",
                "reencoded",
                "--overwrite",
                "--report-format",
                "json",
            ])
            .output()
            .unwrap();
        assert_eq!(json_output(&readback)["summary"]["processed"], 1);
    }
}

#[test]
fn collisions_and_same_directory_are_fatal() {
    let tmp = setup();
    let root = tmp.path();
    fs::write(root.join("in/foto.png"), PNG).unwrap();
    fs::write(root.join("in/FOTO.jpg"), JPEG).unwrap();
    for args in [&["--overwrite"][..], &["-o", "in/../in"][..]] {
        assert_eq!(cli(root, args).status.code(), Some(1));
        assert!(!root.join("resultado").exists());
    }
}

#[cfg(unix)]
#[test]
fn symlinks_cannot_redirect_output() {
    let tmp = setup();
    let root = tmp.path();
    fs::write(root.join("in/real.png"), PNG).unwrap();
    std::os::unix::fs::symlink(root.join("in/real.png"), root.join("in/link.png")).unwrap();
    fs::create_dir(root.join("resultado")).unwrap();
    std::os::unix::fs::symlink(root.join("in"), root.join("resultado/optimized")).unwrap();
    assert_eq!(cli(root, &["--overwrite"]).status.code(), Some(1));
    assert!(!root.join("in/real.webp").exists());
    assert_eq!(
        json_output(&cli(root, &["-o", "out", "--report-format", "json"]))["summary"]["total"],
        1
    );
}

#[test]
fn generated_outputs_are_excluded_from_later_scans() {
    let tmp = setup();
    let root = tmp.path();
    fs::write(root.join("in/foto.jpg"), JPEG).unwrap();
    let first = cli(
        root,
        &[
            "-o",
            "in/first",
            "--no-keep-originals",
            "--report-format",
            "json",
        ],
    );
    assert!(first.status.success());
    assert_eq!(json_output(&first)["summary"]["total"], 1);
    assert!(
        root.join("in/first/optimized")
            .join(jammmoptimizer_core::OUTPUT_MARKER)
            .is_file()
    );
    assert!(
        !root
            .join("in/first")
            .join(jammmoptimizer_core::OUTPUT_MARKER)
            .exists(),
        "la raíz de la salida no debe llevar marcador"
    );

    let second = cli(
        root,
        &[
            "-o",
            "in/second",
            "--no-keep-originals",
            "--report-format",
            "json",
        ],
    );
    let report = json_output(&second);
    assert!(second.status.success());
    assert_eq!(report["summary"]["total"], 1);
    assert!(!root.join("in/second/optimized/first").exists());

    let included = cli(
        root,
        &[
            "-o",
            "in/third",
            "--no-keep-originals",
            "--include-generated",
            "--report-format",
            "json",
        ],
    );
    let report = json_output(&included);
    assert!(included.status.success());
    assert_eq!(report["summary"]["total"], 3);
}

fn jammm(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_jammm"))
        .env("JAMMM_LANG", "es")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn planned_sources(output: &Output) -> Vec<String> {
    let mut paths: Vec<String> = json_output(output)["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["relativePath"].as_str().unwrap().replace('\\', "/"))
        .collect();
    paths.sort();
    paths
}

#[test]
fn output_inside_input_tree_does_not_hide_original_images() {
    // Regresión 1.3.1: -o clientes/A marcaba toda la carpeta A y omitía sus originales.
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    for dir in ["clientes/A/fotos", "clientes/B"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::write(root.join("clientes/A/fotos/a.jpg"), JPEG).unwrap();
    fs::write(root.join("clientes/A/portada.jpg"), JPEG).unwrap();
    fs::write(root.join("clientes/B/b.jpg"), JPEG).unwrap();

    let first = jammm(
        root,
        &["webp", "clientes/A/fotos", "-o", "clientes/A", "--quiet"],
    );
    assert!(first.status.success());
    let marker = jammmoptimizer_core::OUTPUT_MARKER;
    assert!(root.join("clientes/A/optimized").join(marker).is_file());
    assert!(root.join("clientes/A/originals").join(marker).is_file());
    assert!(!root.join("clientes/A").join(marker).exists());

    let plan = jammm(root, &["webp", "clientes", "--dry-run", "--ai"]);
    assert_eq!(
        planned_sources(&plan),
        ["A/fotos/a.jpg", "A/portada.jpg", "B/b.jpg"]
    );
}

#[test]
fn marker_written_by_1_3_0_in_a_root_folder_does_not_skip_it() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir_all(root.join("lote")).unwrap();
    fs::write(root.join("lote/foto.jpg"), JPEG).unwrap();
    fs::write(
        root.join("lote").join(jammmoptimizer_core::OUTPUT_MARKER),
        b"{}",
    )
    .unwrap();
    let plan = jammm(root, &["webp", "lote", "--dry-run", "--ai"]);
    assert_eq!(planned_sources(&plan), ["foto.jpg"]);
}

#[test]
fn doctor_reports_the_real_engine_and_fails_for_a_missing_library() {
    let tmp = tempdir().unwrap();
    let ok = jammm(tmp.path(), &["doctor"]);
    let text = String::from_utf8_lossy(&ok.stdout);
    assert!(
        ok.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert!(text.contains("libvips 8."), "{text}");

    let broken = Command::new(env!("CARGO_BIN_EXE_jammm"))
        .env("JAMMM_LANG", "es")
        .arg("doctor")
        .env("JAMMM_LIBVIPS", tmp.path().join("no-existe.so"))
        .output()
        .unwrap();
    assert_eq!(broken.status.code(), Some(1));
    let text = String::from_utf8_lossy(&broken.stdout);
    assert!(text.contains("libvips") && text.contains("❌"), "{text}");
}

fn many_images(root: &Path, count: usize) {
    for index in 0..count {
        fs::write(root.join(format!("in/foto-{index:02}.jpg")), JPEG).unwrap();
    }
}

#[test]
fn estimate_is_exact_when_the_sample_covers_the_batch_and_writes_nothing() {
    let tmp = setup();
    let root = tmp.path();
    fs::write(root.join("in/a.png"), PNG).unwrap();
    fs::write(root.join("in/b.jpg"), JPEG).unwrap();
    fs::write(root.join("in/c.tif"), TIFF).unwrap();
    let estimate = json_output(&cli(root, &["--estimate", "--sample", "10", "--ai"]));
    assert_eq!(estimate["success"], true);
    assert_eq!(estimate["mode"], "estimate");
    assert_eq!(estimate["estimate"]["exact"], true);
    assert_eq!(estimate["estimate"]["totalImages"], 3);
    assert_eq!(estimate["estimate"]["sampledImages"], 3);
    assert!(
        !root.join("resultado").exists(),
        "estimar no debe crear la salida"
    );

    let real = json_output(&cli(root, &["-o", "real", "--report-format", "json"]));
    assert_eq!(
        estimate["estimate"]["estimatedOptimizedBytes"], real["summary"]["optimizedBytes"],
        "una muestra completa debe coincidir con la conversión real"
    );
}

#[test]
fn estimate_extrapolates_from_a_partial_sample() {
    let tmp = setup();
    let root = tmp.path();
    many_images(root, 8);
    let text = cli(root, &["--estimate", "--sample", "2"]);
    assert!(text.status.success());
    let text = String::from_utf8_lossy(&text.stdout).into_owned();
    assert!(
        text.contains("Muestra: 2 de 8") && text.contains("aproximado"),
        "{text}"
    );

    let estimate = json_output(&cli(root, &["--estimate", "--sample", "2", "--ai"]));
    let data = &estimate["estimate"];
    assert_eq!(data["exact"], false);
    assert_eq!(data["sampledImages"], 2);
    assert_eq!(data["sample"].as_array().unwrap().len(), 2);
    assert!(data["sampleFraction"].as_f64().unwrap() > 0.2);
    // Con imágenes idénticas la proporción de la muestra es la de todo el lote.
    let real = json_output(&cli(root, &["-o", "real", "--report-format", "json"]));
    assert_eq!(
        data["estimatedOptimizedBytes"],
        real["summary"]["optimizedBytes"]
    );
    assert!(!root.join("resultado").exists());
}

#[test]
fn estimate_rejects_invalid_combinations() {
    let tmp = setup();
    many_images(tmp.path(), 2);
    for args in [
        &["--estimate", "--sample", "0"][..],
        &["--estimate", "--sample", "201"][..],
        &["--estimate", "--dry-run"][..],
        &["--estimate", "--report-format", "csv"][..],
    ] {
        assert_eq!(cli(tmp.path(), args).status.code(), Some(1), "{args:?}");
    }
    assert!(!tmp.path().join("resultado").exists());
}

fn cancel_options(root: &Path) -> Options {
    serde_json::from_value(json!({
        "input": root.join("in"), "output": root.join("out"), "concurrency": 1,
    }))
    .unwrap()
}

#[test]
fn cancelling_stops_between_images_and_keeps_finished_ones_complete() {
    let tmp = setup();
    let root = tmp.path();
    many_images(root, 5);
    let cancel = AtomicBool::new(false);
    let report = optimize_with(cancel_options(root), &cancel, |event| {
        if let Progress::Image { completed: 1, .. } = event {
            cancel.store(true, Ordering::Relaxed);
        }
    })
    .unwrap();
    assert_eq!(report.summary.total, 5);
    assert_eq!(report.summary.processed, 1);
    assert_eq!(report.summary.skipped, 4);
    assert!(report.summary.cancelled);
    assert_eq!(report.results.len(), 1);
    let written = fs::read_dir(root.join("out/optimized")).unwrap().count();
    assert_eq!(written, 2, "una imagen y el marcador");
    assert_eq!(
        serde_json::to_value(&report.summary).unwrap()["cancelled"],
        true
    );
}

#[test]
fn a_batch_cancelled_before_starting_writes_nothing() {
    let tmp = setup();
    let root = tmp.path();
    many_images(root, 3);
    let report = optimize_with(cancel_options(root), &AtomicBool::new(true), |_| {}).unwrap();
    assert_eq!(report.summary.skipped, 3);
    assert_eq!(report.summary.processed, 0);
    assert!(!root.join("out").exists());

    let finished = optimize(cancel_options(root), |_| {}).unwrap();
    assert!(!finished.summary.cancelled);
    assert_eq!(finished.summary.skipped, 0);
    assert_eq!(finished.summary.processed, 3);
}

/// PNG con cabecera válida y datos dañados: el plan funciona, la codificación falla.
fn png_with_corrupt_pixels() -> Vec<u8> {
    let mut data = PNG.to_vec();
    let at = data.windows(4).position(|w| w == b"IDAT").unwrap() + 4;
    for byte in &mut data[at..at + 8] {
        *byte ^= 0xFF;
    }
    data
}

#[test]
fn a_failed_sample_image_makes_the_estimate_fail() {
    // Regresión 1.5.1: la estimación terminaba con código 0 aunque fallara parte de la muestra.
    let tmp = setup();
    let root = tmp.path();
    fs::write(root.join("in/ok.jpg"), JPEG).unwrap();
    fs::write(root.join("in/roto.png"), png_with_corrupt_pixels()).unwrap();

    let plan = json_output(&cli(root, &["--dry-run", "--ai"]));
    assert_eq!(
        plan["success"], true,
        "el plan no detecta el daño: solo falla al codificar"
    );

    let out = cli(root, &["--estimate", "--sample", "5", "--ai"]);
    assert_eq!(out.status.code(), Some(1));
    let report = json_output(&out);
    assert_eq!(report["success"], false);
    let estimate = &report["estimate"];
    assert_eq!(estimate["sampleFailed"], 1);
    assert_eq!(estimate["exact"], false);
    assert_eq!(estimate["sampleErrors"][0]["relativePath"], "roto.png");
    assert!(
        !estimate["sampleErrors"][0]["error"]
            .as_str()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        estimate["sampledImages"], 1,
        "la estimación parcial se conserva"
    );

    let text = cli(root, &["--estimate", "--sample", "5"]);
    assert_eq!(text.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&text.stderr).contains("roto.png"));
    assert!(String::from_utf8_lossy(&text.stdout).contains("parcial"));
    assert!(!root.join("resultado").exists());
    // Es coherente con la conversión real del mismo lote.
    assert_eq!(cli(root, &["-o", "real", "--quiet"]).status.code(), Some(1));
}

#[test]
fn protect_animation_foreign_files_and_sample_only() {
    let t = setup();
    let root = t.path();
    fs::write(
        root.join("in/movie.webp"),
        include_bytes!("fixtures/animated.webp"),
    )
    .unwrap();
    let plan = json_output(&cli(root, &["--dry-run", "--ai"]));
    assert_eq!(plan["summary"]["failed"], 1);
    let args = ["--first-frame", "--ai"];
    assert!(
        !cli(root, &["--sample", "1", "--first-frame"])
            .status
            .success()
    );
    assert!(!root.join("resultado").exists());
    assert!(cli(root, &args).status.success());
    let est = json_output(&cli(root, &["--first-frame", "--estimate", "--ai"]));
    assert_eq!(est["success"], true);
    assert!(est["estimate"]["outputConflict"].is_string());
    fs::create_dir_all(root.join("other/optimized")).unwrap();
    fs::write(root.join("other/optimized/mine.jpg"), JPEG).unwrap();
    assert!(
        !cli(root, &["-o", "other", "--first-frame", "--overwrite"])
            .status
            .success()
    );
    assert!(!root.join("other/optimized/.jammmoptimizer-output").exists());
}

#[test]
fn plan_errors_prevent_exact_claims() {
    let t = setup();
    fs::write(t.path().join("in/empty.jpg"), []).unwrap();
    fs::write(t.path().join("in/a.png"), PNG).unwrap();
    let data = json_output(&cli(t.path(), &["--estimate", "--ai"]));
    assert_eq!(data["estimate"]["exact"], false);
    assert_eq!(
        data["estimate"]["planErrors"][0]["relativePath"],
        "empty.jpg"
    );
}
#[cfg(unix)]
#[test]
fn non_utf8_is_a_row_error() {
    use std::os::unix::ffi::OsStrExt;
    let t = setup();
    fs::write(
        t.path()
            .join("in")
            .join(std::ffi::OsStr::from_bytes(b"caf\xe9.png")),
        PNG,
    )
    .unwrap();
    for args in [&["--ai", "--dry-run"][..], &["--ai"]] {
        let out = cli(t.path(), args);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(json_output(&out)["summary"]["failed"], 1);
    }
}

#[test]
fn unique_widths_budget_and_stratified_sampling() {
    let tmp = setup();
    let root = tmp.path();
    for i in 0..10 {
        fs::write(
            root.join(format!("in/{i}.{}", if i % 2 == 0 { "png" } else { "jpg" })),
            if i % 2 == 0 { PNG } else { JPEG },
        )
        .unwrap();
    }
    let mut args = vec![
        "--ai",
        "--sizes",
        "480,800,1200",
        "--deduplicate",
        "--memory-limit",
        "16mb",
        "-c",
        "auto",
    ];
    let out = json_output(&cli(root, &args));
    assert_eq!(out["options"]["concurrency"], 1);
    assert_eq!(out["variantsCreated"], 10);
    assert_eq!(out["summary"]["deduplicatedVariants"], 20);
    args.extend(["--estimate", "--sample", "2"]);
    let estimate = json_output(&cli(root, &args));
    let e = &estimate["estimate"];
    assert_eq!(e["variantsPlanned"], 10);
    assert_eq!(
        e["estimatedOptimizedBytes"],
        out["summary"]["optimizedBytes"]
    );
    assert_eq!(e["sample"][0]["measurements"].as_array().unwrap().len(), 1);
    assert_eq!(e["lowCoverage"], false);
    let all = json_output(&cli(
        root,
        &["--ai", "--sizes", "480,800,1200", "-o", "all"],
    ));
    assert_eq!(all["variantsCreated"], 30);
    assert_eq!(
        all["summary"]["optimizedBytes"].as_u64().unwrap(),
        3 * out["summary"]["optimizedBytes"].as_u64().unwrap()
    );
}

#[test]
fn presets_targets_and_saving_policies() {
    let tmp = setup();
    let root = tmp.path();
    fs::write(root.join("in/photo.png"), PNG).unwrap();
    for fmt in ["jpeg", "webp", "avif", "png"] {
        for preset in ["fast", "balanced", "maximum"] {
            let result = cli(root, &["--ai", "--estimate", "-f", fmt, "--preset", preset]);
            assert!(result.status.success(), "{}", json_output(&result));
        }
    }
    for args in [
        &["--target-size", "0"][..],
        &["--min-saving", "101"],
        &["--target-size", "1kb", "-f", "png"],
        &["--target-size", "1kb", "--min-quality", "90"],
    ] {
        assert!(!cli(root, args).status.success());
    }
    let data = json_output(&cli(
        root,
        &[
            "--ai",
            "--target-size",
            "1b",
            "--min-quality",
            "30",
            "--min-saving",
            "100",
        ],
    ));
    assert_eq!(data["summary"]["omittedVariants"], 1);
    assert_eq!(data["summary"]["unmetTargets"], 1);
    assert_eq!(data["summary"]["writtenBytes"], 0);
    assert_eq!(data["summary"]["retainedBytes"], PNG.len());
    assert_eq!(data["summary"]["reductionPercent"], 0.0);
    assert!(!root.join("resultado/optimized/photo.webp").exists());
    let mut args = vec![
        "--ai",
        "--preset",
        "fast",
        "--target-size",
        "145b",
        "--min-quality",
        "10",
    ];
    let r = json_output(&cli(root, &args));
    let v = &r["results"][0]["variants"][0];
    assert!(v["quality"].as_u64().unwrap() >= 10);
    assert_eq!(v["targetMet"], v["optimizedBytes"].as_u64().unwrap() <= 145);
    args.push("--estimate");
    let e = json_output(&cli(root, &args));
    assert_eq!(
        e["estimate"]["estimatedOptimizedBytes"],
        v["optimizedBytes"]
    );
}

#[test]
fn resume_validates_source_options_and_previous_outputs() {
    let tmp = setup();
    let root = tmp.path();
    fs::write(root.join("in/a.png"), PNG).unwrap();
    let args = ["--ai", "--sizes", "50,80", "--resume"];
    let first = json_output(&cli(root, &args));
    assert_eq!(first["variantsCreated"], 2);
    let out = root.join("resultado/optimized/a-80w.webp");
    let before = fs::metadata(&out).unwrap().modified().unwrap();
    let twice = json_output(&cli(root, &args));
    assert_eq!(twice["summary"]["reusedVariants"], 2);
    assert_eq!(twice["variantsCreated"], 0);
    fs::remove_file(root.join("resultado/optimized/a-50w.webp")).unwrap();
    let partial = json_output(&cli(root, &args));
    assert_eq!(partial["variantsCreated"], 1);
    for round in [&twice, &partial] {
        assert_eq!(
            round["summary"]["deliveryBytes"],
            first["summary"]["deliveryBytes"]
        );
        assert_eq!(
            round["summary"]["reductionPercent"],
            first["summary"]["reductionPercent"]
        );
    }
    assert_eq!(twice["summary"]["writtenBytes"], 0);
    assert_eq!(partial["summary"]["reusedVariants"], 1);
    assert_eq!(fs::metadata(&out).unwrap().modified().unwrap(), before);
    assert!(
        !cli(root, &["--resume", "--sizes", "50,80", "-q", "32"])
            .status
            .success()
    );
    fs::write(&out, b"personal").unwrap();
    assert!(!cli(root, &args).status.success());
    assert_eq!(fs::read(out).unwrap(), b"personal");
}

#[test]
fn resume_preserves_target_failures_for_partial_and_complete_batches() {
    let tmp = setup();
    let root = tmp.path();
    fs::write(root.join("in/a.png"), PNG).unwrap();
    let base = ["--sizes", "50,80", "--target-size", "1"];
    let run = |extra: &[&str]| {
        let output = cli(root, &[&base[..], extra].concat());
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        json_output(&output)
    };
    let first = run(&["--ai"]);
    assert_eq!(first["summary"]["unmetTargets"], 2);
    fs::remove_file(root.join("resultado/optimized/a-50w.webp")).unwrap();
    let partial = run(&["--resume", "--ai"]);
    assert_eq!(partial["results"][0]["reusedUnmetTargets"], 1);
    assert_eq!(partial["summary"]["variantsCreated"], 1);
    let complete = run(&["--resume", "--summary"]);
    assert_eq!(complete["summary"]["writtenBytes"], 0);
    for result in [partial, complete] {
        assert_eq!(result["summary"]["unmetTargets"], 2);
        assert_eq!(
            result["summary"]["deliveryBytes"],
            first["summary"]["deliveryBytes"]
        );
    }
}

#[test]
fn resume_keeps_separate_formats_and_rejects_changed_sources() {
    let tmp = setup();
    let root = tmp.path();
    let src = root.join("in/photo.png");
    fs::write(&src, PNG).unwrap();
    for fmt in ["webp", "jpeg"] {
        assert!(
            cli(root, &["-f", fmt, "--no-keep-originals"])
                .status
                .success()
        );
    }
    for fmt in ["webp", "jpeg"] {
        let result = json_output(&cli(
            root,
            &["-f", fmt, "--no-keep-originals", "--resume", "--summary"],
        ));
        assert_eq!(result["summary"]["reusedVariants"], 1);
        assert_eq!(result["summary"]["writtenBytes"], 0);
    }
    fs::write(&src, JPEG).unwrap();
    for fmt in ["webp", "jpeg"] {
        assert!(
            !cli(root, &["-f", fmt, "--no-keep-originals", "--resume"])
                .status
                .success()
        );
    }
}

#[test]
fn catalog_selection_previews_and_cancel() {
    use jammmoptimizer_core::{ThumbnailCache, View, catalog, estimate_with};
    let tmp = setup();
    let root = tmp.path();
    fs::write(root.join("in/one.png"), PNG).unwrap();
    fs::write(root.join("in/two.jpg"), JPEG).unwrap();
    let mut opts = Options {
        input: root.join("in"),
        output: root.join("out"),
        ..Default::default()
    };
    let cancel = AtomicBool::new(false);
    let mut list = vec![];
    catalog(opts.clone(), &cancel, |info| list.push(info)).unwrap();
    assert_eq!(list.len(), 2);
    let meta = list[1].metadata.unwrap();
    assert_eq!((meta.width, meta.height), (100, 180));
    assert!(meta.orientation_swapped);
    assert!(list[0].metadata.unwrap().alpha);
    opts.files = Some(vec!["one.png".into(), "two.jpg".into()]);
    opts.exclude = vec!["one.png".into()];
    let e = estimate_with(opts.clone(), None, &cancel).unwrap();
    assert!(e.exact);
    assert_eq!(e.sample.len(), 1);
    assert_eq!(e.sample[0].measurements.len(), 1);
    let mut cache = ThumbnailCache::new(1_000_000).unwrap();
    let file = root.join("in/two.jpg");
    let path = cache
        .preview(&file, &opts, 80, View::Original, &cancel)
        .unwrap();
    assert!(fs::read(&path).unwrap().starts_with(b"\x89PNG"));
    assert_eq!(
        cache
            .preview(&file, &opts, 80, View::Original, &cancel)
            .unwrap(),
        path
    );
    let after = cache
        .preview(&file, &opts, 80, View::Compressed, &cancel)
        .unwrap();
    assert_ne!(path, after);
    assert!(
        cache
            .preview(&file, &opts, 80, View::Variant(100), &cancel)
            .unwrap()
            .exists()
    );
    assert!(cache.bytes() <= 1_000_000);
    fs::write(&file, PNG).unwrap();
    assert_ne!(
        path,
        cache
            .preview(&file, &opts, 80, View::Original, &cancel)
            .unwrap()
    );
    assert!(!root.join("out").exists());
    cancel.store(true, Ordering::Relaxed);
    assert!(
        cache
            .preview(&file, &opts, 80, View::Original, &cancel)
            .is_err()
    );
    assert!(estimate_with(opts, None, &cancel).is_err());
}

#[test]
fn selection_and_exclusion_normalize_dots_but_reject_traversal() {
    let tmp = setup();
    let root = tmp.path();
    fs::create_dir(root.join("in/album")).unwrap();
    fs::write(root.join("in/a.png"), PNG).unwrap();
    fs::write(root.join("in/album/b.png"), PNG).unwrap();
    let first = json_output(&cli(
        root,
        &[
            "--ai",
            "--file",
            "./a.png",
            "--file",
            "a.png",
            "--file",
            "./album/./b.png",
            "--exclude",
            "./album",
        ],
    ));
    assert_eq!(first["summary"]["total"], 1);
    assert_eq!(first["results"][0]["relativePath"], "a.png");
    let resumed = json_output(&cli(root, &["--summary", "--file", "a.png", "--resume"]));
    assert_eq!(resumed["summary"]["reusedVariants"], 1);
    let excluded = json_output(&cli(root, &["--dry-run", "--exclude", "./a.png", "--ai"]));
    assert_eq!(excluded["summary"]["total"], 1);
    assert!(
        excluded["results"][0]["relativePath"]
            .as_str()
            .unwrap()
            .ends_with("b.png")
    );
    for flag in ["--file", "--exclude"] {
        for path in [
            "./../a.png",
            "./album/../a.png",
            "/a.png",
            "./C:/a.png",
            ".",
            "",
        ] {
            assert!(
                !cli(root, &["--dry-run", "-o", "other", flag, path])
                    .status
                    .success(),
                "{flag} {path}"
            );
        }
    }
}

#[test]
fn selection_summary_and_event_stream() {
    let tmp = setup();
    let root = tmp.path();
    fs::write(root.join("in/a.png"), PNG).unwrap();
    fs::write(root.join("in/b.png"), PNG).unwrap();
    let est = json_output(&cli(
        root,
        &["--estimate", "--all", "--ai", "--file", "a.png"],
    ));
    assert_eq!(est["estimate"]["sampledImages"], 1);
    assert_eq!(est["estimate"]["exact"], true);
    assert!(!cli(root, &["--all"]).status.success());
    assert!(
        !cli(root, &["--estimate", "--all", "--sample", "1"])
            .status
            .success()
    );
    assert!(!cli(root, &["--file", "../outside.png"]).status.success());
    let sum = json_output(&cli(root, &["--summary", "--exclude", "a.png"]));
    assert_eq!(sum["summary"]["processed"], 1);
    assert!(sum.get("results").is_none());
    let out = cli(root, &["--jsonl", "-o", "events"]);
    let rows: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["event"], "started");
    assert_eq!(rows[3]["summary"]["processed"], 2);
}

#[test]
fn exhaustive_summary_counts_every_group_without_retaining_rows() {
    let tmp = setup();
    many_images(tmp.path(), 257);
    let result = cli(
        tmp.path(),
        &[
            "--estimate",
            "--all",
            "--summary",
            "--preset",
            "fast",
            "--width",
            "8",
        ],
    );
    assert!(result.status.success());
    let report = json_output(&result);
    let e = &report["estimate"];
    assert_eq!(e["exact"], true);
    assert_eq!(e["sampledImages"], 257);
    assert_eq!(e["sampleOriginalBytes"], 257 * JPEG.len());
    assert_eq!(e["estimatedOptimizedBytes"], e["sampleOptimizedBytes"]);
    assert!(e.get("sample").is_none());
    assert!(!tmp.path().join("resultado").exists());
}

#[test]
fn apng_avif_sequences_and_multipage_tiffs_are_never_silently_flattened() {
    let tmp = setup();
    let root = tmp.path();
    fs::write(
        root.join("in/animated.png"),
        include_bytes!("fixtures/animated.png"),
    )
    .unwrap();
    fs::write(
        root.join("in/animated.avif"),
        include_bytes!("fixtures/animated.avif"),
    )
    .unwrap();
    fs::write(
        root.join("in/pages.tif"),
        include_bytes!("fixtures/multipage.tif"),
    )
    .unwrap();
    let report = json_output(&cli(root, &["--summary"]));
    assert_eq!(report["summary"]["failed"], 3);
    assert!(!root.join("resultado").exists());
    let single = cli(
        root,
        &[
            "--exclude",
            "animated.avif",
            "--first-frame",
            "--estimate",
            "--all",
        ],
    );
    assert!(
        single.status.success(),
        "{}",
        String::from_utf8_lossy(&single.stderr)
    );
    let text = String::from_utf8(single.stdout).unwrap();
    assert!(text.contains("animated.png") && text.contains("pages.tif") && text.contains("q75"));
}

#[cfg(unix)]
#[test]
fn sigint_preserves_completed_files_and_resume_finishes_the_batch() {
    use std::{
        io::{BufRead, BufReader},
        process::Stdio,
    };
    let tmp = setup();
    let root = tmp.path();
    many_images(root, 100);
    let mut child = Command::new(env!("CARGO_BIN_EXE_jammmoptimizer"))
        .current_dir(root)
        .env("JAMMM_LANG", "es")
        .args(["in", "-c", "1", "--sizes", "48,80", "--jsonl"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut events = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map(|s| serde_json::from_str::<Value>(&s.unwrap()).unwrap());
    assert_eq!(events.next().unwrap()["event"], "started");
    assert_eq!(events.next().unwrap()["event"], "image");
    // SAFETY: the process is a child owned by this test, not yet reaped.
    assert_eq!(
        unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGINT) },
        0
    );
    let final_event = events.last().unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(1));
    assert_eq!(final_event["summary"]["cancelled"], true);
    let saved = final_event["summary"]["variantsCreated"].as_u64().unwrap();
    assert!((2..200).contains(&saved));
    let resume = json_output(&cli(root, &["--sizes", "48,80", "--summary", "--resume"]));
    assert_eq!(resume["summary"]["reusedVariants"], saved);
    assert_eq!(resume["summary"]["variantsCreated"], 200 - saved);
    assert_eq!(resume["success"], true);
}
