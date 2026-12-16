use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
use tempfile::TempDir;

const JPEG: &[u8] = include_bytes!("fixtures/oriented.jpg");

fn call(root: &Path, requests: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_jammm"))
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
