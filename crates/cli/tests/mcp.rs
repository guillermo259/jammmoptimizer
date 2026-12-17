use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};
use tempfile::TempDir;

const JPEG: &[u8] = include_bytes!("fixtures/oriented.jpg");

fn call(root: &Path, requests: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_jammm"))
        .env("JAMMM_LANG", "es")
        .arg("mcp")
        .arg("--root")
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    for request in requests {
        serde_json::to_writer(&mut stdin, request).unwrap();
        writeln!(stdin).unwrap();
    }
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn request(id: u64, method: &str, params: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
}

fn tool_call(id: u64, name: &str, arguments: Value) -> Value {
    request(id, "tools/call", json!({"name":name,"arguments":arguments}))
}

fn payload(response: &Value) -> &Value {
    &response["result"]["structuredContent"]
}

#[test]
fn discovery_plan_summary_and_path_guards() {
    let tmp = TempDir::new().unwrap();
    fs::create_dir(tmp.path().join("fotos")).unwrap();
    fs::write(tmp.path().join("fotos/a.jpg"), JPEG).unwrap();
    let responses = call(
        tmp.path(),
        &[
            request(
                1,
                "initialize",
                json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}),
            ),
            request(2, "tools/list", json!({})),
            tool_call(3, "jammm_capabilities", json!({})),
            tool_call(
                4,
                "jammm_plan",
                json!({"input":"fotos","output":"web","detail":"summary"}),
            ),
            tool_call(5, "jammm_plan", json!({"input":"../fuera","output":"web"})),
            tool_call(6, "jammm_plan", json!({"input":"fotos","detail":"brief"})),
        ],
    );
    assert_eq!(responses[0]["result"]["protocolVersion"], "2025-11-25");
    let tools = responses[1]["result"]["tools"].as_array().unwrap();
    let optimize = tools
        .iter()
        .find(|tool| tool["name"] == "jammm_optimize")
        .unwrap();
    assert!(optimize["inputSchema"]["properties"]["includeGenerated"].is_object());
    assert!(optimize["inputSchema"]["properties"]["detail"].is_object());
    let capabilities = payload(&responses[2]);
    assert!(capabilities["options"]["--include-generated"].is_string());
    assert_eq!(capabilities["mcp"]["detail"], json!(["full", "summary"]));
    let plan = payload(&responses[3]);
    assert_eq!(plan["detail"], "summary");
    assert_eq!(plan["summary"]["planned"], 1);
    assert!(plan.get("results").is_none());
    assert!(payload(&responses[4])["success"] == false);
    assert!(
        payload(&responses[4])["error"]["message"]
            .as_str()
            .unwrap()
            .contains("..")
    );
    assert!(
        payload(&responses[5])["error"]["message"]
            .as_str()
            .unwrap()
            .contains("detail")
    );
    assert!(!tmp.path().join("web").exists());
}

#[cfg(unix)]
#[test]
fn symlinks_cannot_leave_the_server_root() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("raiz");
    let outside = tmp.path().join("fuera");
    fs::create_dir_all(root.join("fotos")).unwrap();
    fs::create_dir(&outside).unwrap();
    fs::write(root.join("fotos/a.jpg"), JPEG).unwrap();
    fs::write(outside.join("a.jpg"), JPEG).unwrap();
    std::os::unix::fs::symlink(&outside, root.join("enlace")).unwrap();
    let responses = call(
        &root,
        &[
            request(
                0,
                "initialize",
                json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}),
            ),
            tool_call(1, "jammm_plan", json!({"input":"enlace","output":"web"})),
            tool_call(
                2,
                "jammm_plan",
                json!({"input":"fotos","output":"enlace/web"}),
            ),
            tool_call(3, "jammm_plan", json!({"input":"fotos","output":"web"})),
        ],
    );
    for index in [1, 2] {
        assert_eq!(payload(&responses[index])["success"], false);
        assert!(
            payload(&responses[index])["error"]["message"]
                .as_str()
                .unwrap()
                .contains("enlace simbólico")
        );
    }
    assert_eq!(payload(&responses[3])["success"], true);
    assert!(!outside.join("web").exists());
}

#[test]
fn optimize_summary_generated_exclusion_and_overwrite_guard() {
    let tmp = TempDir::new().unwrap();
    fs::create_dir(tmp.path().join("fotos")).unwrap();
    fs::write(tmp.path().join("fotos/a.jpg"), JPEG).unwrap();
    let responses = call(
        tmp.path(),
        &[
            request(
                0,
                "initialize",
                json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}),
            ),
            tool_call(
                1,
                "jammm_optimize",
                json!({"input":"fotos","output":"resultado","keepOriginals":false,"detail":"summary"}),
            ),
            tool_call(
                2,
                "jammm_optimize",
                json!({"input":".","output":"avif","keepOriginals":false,"detail":"summary"}),
            ),
            tool_call(
                3,
                "jammm_optimize",
                json!({"input":".","output":"todo","keepOriginals":false,"includeGenerated":true,"detail":"summary"}),
            ),
            tool_call(
                4,
                "jammm_optimize",
                json!({"input":".","output":"avif","keepOriginals":false}),
            ),
            tool_call(
                5,
                "jammm_optimize",
                json!({"input":"fotos","output":"otra","overwrite":true}),
            ),
        ],
    );
    let first = payload(&responses[1]);
    assert_eq!(first["detail"], "summary");
    assert_eq!(first["processed"], 1);
    assert!(first.get("results").is_none());
    assert!(
        tmp.path()
            .join("resultado/optimized")
            .join(jammmoptimizer_core::OUTPUT_MARKER)
            .is_file()
    );

    let second = payload(&responses[2]);
    assert_eq!(second["processed"], 1);
    assert!(!tmp.path().join("avif/optimized/resultado").exists());

    let included = payload(&responses[3]);
    assert_eq!(included["processed"], 3);

    let existing = payload(&responses[4]);
    assert_eq!(existing["success"], false);
    assert!(
        existing["error"]["message"]
            .as_str()
            .unwrap()
            .contains("ya existe")
    );

    let overwrite = payload(&responses[5]);
    assert_eq!(overwrite["success"], false);
    assert!(
        overwrite["error"]["message"]
            .as_str()
            .unwrap()
            .contains("no permite sobrescrituras")
    );
}

/// Sesión interactiva con el servidor: permite enviar mensajes mientras trabaja.
struct Session {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<Value>,
}

impl Session {
    fn start(root: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_jammm"))
            .env("JAMMM_LANG", "es")
            .args(["mcp", "--root"])
            .arg(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().unwrap();
        let (tx, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(serde_json::from_str(&line).unwrap()).is_err() {
                    break;
                }
            }
        });
        let mut session = Self {
            child,
            stdin,
            lines,
        };
        session.send(&request(
            1,
            "initialize",
            json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}),
        ));
        assert_eq!(session.next()["id"], 1);
        session
    }
    fn send(&mut self, message: &Value) {
        let stdin = self.stdin.as_mut().unwrap();
        serde_json::to_writer(&mut *stdin, message).unwrap();
        writeln!(stdin).unwrap();
        stdin.flush().unwrap();
    }
    fn next(&self) -> Value {
        self.lines
            .recv_timeout(Duration::from_secs(30))
            .expect("el servidor no respondió a tiempo")
    }
    fn finish(mut self) {
        drop(self.stdin.take());
        assert!(self.child.wait().unwrap().success());
    }
}

fn images(root: &Path, count: usize) {
    fs::create_dir_all(root.join("fotos")).unwrap();
    for index in 0..count {
        fs::write(root.join(format!("fotos/foto-{index:03}.jpg")), JPEG).unwrap();
    }
}

fn optimize_call(id: u64, token: Option<&str>, concurrency: u64) -> Value {
    let mut params = json!({"name":"jammm_optimize","arguments":{
        "input":"fotos","output":"web","concurrency":concurrency,"keepOriginals":false,"detail":"summary"}});
    if let Some(token) = token {
        params["_meta"] = json!({"progressToken": token});
    }
    request(id, "tools/call", params)
}

#[test]
fn optimize_reports_progress_only_when_the_client_asks_for_it() {
    let tmp = TempDir::new().unwrap();
    images(tmp.path(), 5);
    let mut session = Session::start(tmp.path());
    session.send(&optimize_call(2, Some("lote-1"), 2));
    let mut progress = vec![];
    let response = loop {
        let message = session.next();
        if message["method"] == "notifications/progress" {
            progress.push(message["params"].clone());
        } else {
            break message;
        }
    };
    assert_eq!(response["id"], 2);
    assert_eq!(response["result"]["structuredContent"]["processed"], 5);
    assert_eq!(progress.len(), 5);
    for (index, item) in progress.iter().enumerate() {
        assert_eq!(item["progressToken"], "lote-1");
        assert_eq!(item["progress"], index + 1);
        assert_eq!(item["total"], 5);
        assert!(item["message"].as_str().unwrap().starts_with("foto-"));
    }

    // Sin token no hay notificaciones: la siguiente línea es directamente la respuesta.
    session.send(&json!({
        "jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"jammm_optimize",
        "arguments":{"input":"fotos","output":"web2","keepOriginals":false,"detail":"summary"}}}));
    let message = session.next();
    assert_eq!(message["id"], 3);
    session.finish();
}

#[test]
fn cancelling_a_running_optimize_stops_it_and_sends_no_response() {
    let tmp = TempDir::new().unwrap();
    images(tmp.path(), 300);
    let mut session = Session::start(tmp.path());
    session.send(&optimize_call(2, Some("largo"), 1));
    // Esperar a que el lote esté en marcha antes de cancelarlo.
    let first = session.next();
    assert_eq!(first["method"], "notifications/progress");
    session.send(&json!({
        "jsonrpc":"2.0","method":"notifications/cancelled",
        "params":{"requestId":2,"reason":"el usuario canceló"}}));
    session.send(&request(3, "ping", json!({})));
    // Hasta el ping solo pueden llegar notificaciones de progreso: ninguna respuesta al id 2.
    let ping = loop {
        let message = session.next();
        if message.get("id").is_some() {
            break message;
        }
    };
    assert_eq!(
        ping["id"], 3,
        "la petición cancelada no debe recibir respuesta"
    );
    let written = fs::read_dir(tmp.path().join("web/optimized"))
        .unwrap()
        .filter(|entry| {
            entry
                .as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".webp")
        })
        .count();
    assert!(
        (1..300).contains(&written),
        "se esperaba un lote parcial, hay {written} imágenes"
    );
    // El servidor sigue vivo y atiende nuevas llamadas.
    session.send(&tool_call(
        4,
        "jammm_plan",
        json!({"input":"fotos","output":"otra","detail":"summary"}),
    ));
    loop {
        let message = session.next();
        if message["id"] == 4 {
            assert_eq!(message["result"]["structuredContent"]["success"], true);
            break;
        }
    }
    session.finish();
}

#[test]
fn estimate_tool_samples_without_writing() {
    let tmp = TempDir::new().unwrap();
    images(tmp.path(), 6);
    let responses = call(
        tmp.path(),
        &[
            request(
                0,
                "initialize",
                json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}),
            ),
            tool_call(
                1,
                "jammm_estimate",
                json!({"input":"fotos","output":"web","sample":2}),
            ),
            tool_call(
                2,
                "jammm_estimate",
                json!({"input":"fotos","output":"web","sample":10,"detail":"summary"}),
            ),
            tool_call(3, "jammm_estimate", json!({"input":"fotos","sample":0})),
            tool_call(4, "jammm_plan", json!({"input":"fotos","sample":2})),
        ],
    );
    let partial = payload(&responses[1]);
    assert_eq!(partial["mode"], "estimate");
    assert_eq!(partial["estimate"]["exact"], false);
    assert_eq!(partial["estimate"]["sampledImages"], 2);
    assert_eq!(partial["estimate"]["sample"].as_array().unwrap().len(), 2);

    let exact = payload(&responses[2]);
    assert_eq!(exact["detail"], "summary");
    assert_eq!(exact["estimate"]["exact"], true);
    assert!(exact["estimate"].get("sample").is_none());

    assert_eq!(payload(&responses[3])["success"], false);
    assert!(
        payload(&responses[3])["error"]["message"]
            .as_str()
            .unwrap()
            .contains("sample")
    );
    assert_eq!(
        payload(&responses[4])["success"],
        false,
        "sample solo existe en jammm_estimate"
    );
    assert!(
        !tmp.path().join("web").exists(),
        "estimar no escribe resultados"
    );
}

#[test]
fn estimate_tool_reports_an_error_when_a_sample_image_fails() {
    let tmp = TempDir::new().unwrap();
    images(tmp.path(), 1);
    let mut broken = include_bytes!("fixtures/transparent.png").to_vec();
    let at = broken.windows(4).position(|w| w == b"IDAT").unwrap() + 4;
    for byte in &mut broken[at..at + 8] {
        *byte ^= 0xFF;
    }
    fs::write(tmp.path().join("fotos/roto.png"), broken).unwrap();
    let responses = call(
        tmp.path(),
        &[
            request(
                0,
                "initialize",
                json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}),
            ),
            tool_call(1, "jammm_estimate", json!({"input":"fotos","sample":5})),
        ],
    );
    assert_eq!(responses[1]["result"]["isError"], true);
    let data = payload(&responses[1]);
    assert_eq!(data["success"], false);
    assert_eq!(data["estimate"]["sampleFailed"], 1);
    assert_eq!(
        data["estimate"]["sampleErrors"][0]["relativePath"],
        "roto.png"
    );
}

#[test]
fn estimate_all_and_resume_in_summary() {
    let tmp = TempDir::new().unwrap();
    images(tmp.path(), 3);
    let mut session = Session::start(tmp.path());
    session.send(&tool_call(2,"jammm_estimate",json!({"input":"fotos","all":true,"detail":"summary","preset":"fast","memoryLimit":64000000,"deduplicate":true,"targetSize":150000})));
    let row = session.next();
    let data = payload(&row);
    assert_eq!(data["estimate"]["exact"], true, "{row}");
    assert_eq!(data["estimate"]["sampledImages"], 3);
    assert!(data["estimate"].get("sample").is_none());
    for id in [3, 4] {
        session.send(&tool_call(id,"jammm_optimize",json!({"input":"fotos","resume":true,"detail":"summary","sizes":"480,800","deduplicate":true})));
        let row = session.next();
        let data = payload(&row);
        assert_eq!(
            data["summary"]["reusedVariants"],
            if id == 3 { 0 } else { 3 },
            "{row}"
        );
        assert!(data["errors"].as_array().unwrap().is_empty());
    }
    session.finish();
}

#[cfg(unix)]
#[test]
fn unrepresentable_name_reports_a_row_error_and_server_stays_available() {
    use std::os::unix::ffi::OsStrExt;
    let tmp = TempDir::new().unwrap();
    images(tmp.path(), 1);
    fs::write(
        tmp.path()
            .join("fotos")
            .join(std::ffi::OsStr::from_bytes(b"bad-\xff.jpg")),
        JPEG,
    )
    .unwrap();
    let replies = call(
        tmp.path(),
        &[
            request(
                0,
                "initialize",
                json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}),
            ),
            tool_call(1, "jammm_plan", json!({"input":"fotos","detail":"summary"})),
            request(2, "ping", json!({})),
        ],
    );
    let data = payload(&replies[1]);
    assert_eq!(data["summary"]["total"], 2);
    assert_eq!(data["summary"]["failed"], 1);
    assert_eq!(data["errors"].as_array().unwrap().len(), 1);
    assert_eq!(replies[2]["result"], json!({}));
}
