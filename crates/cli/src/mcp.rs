//! Servidor local MCP por stdio. Una petición JSON-RPC por línea.
use crate::agent;
use anyhow::{Result, ensure};
use clap::Parser;
use jammmoptimizer_core::{Options, optimize, preview};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead},
    path::{Component, Path, PathBuf},
    process::ExitCode,
};

#[derive(Parser)]
#[command(
    name = "jammm mcp",
    about = "Servidor MCP local para JammmOptimizer (stdio)"
)]
struct Server {
    /// Carpeta de trabajo. Las rutas de las herramientas son relativas a ella.
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Permitir que el cliente solicite reemplazar resultados existentes
    #[arg(long)]
    allow_overwrite: bool,
}

fn tools() -> Value {
    let input = json!({
        "type":"object","additionalProperties":false,"required":["input"],
        "properties":{
            "input":{"type":"string","minLength":1,"description":"Directory relative to server root, or . for the root"},
            "output":{"type":"string","minLength":1,"default":"resultado","description":"Destination relative to server root"},
            "format":{"type":"string","enum":["webp","avif","jpeg","jpg","png"],"default":"webp"},
            "quality":{"type":"integer","minimum":1,"maximum":100,"default":75,"description":"Encoder quality. Ignored for PNG."},
            "width":{"type":"integer","minimum":1,"description":"Base width in pixels. Never enlarges."},
            "sizes":{"type":"string","description":"Comma-separated widths or scales, e.g. 480,800 or 0.5x,1x"},
            "concurrency":{"type":"integer","minimum":1,"default":5},
            "keepOriginals":{"type":"boolean","default":true},
            "overwrite":{"type":"boolean","default":false,"description":"Requires server --allow-overwrite"}
        }
    });
    let read_only = json!({"readOnlyHint":true,"openWorldHint":false});
    json!({"tools":[
        {"name":"jammm_capabilities","description":"List formats, defaults, options and server limits.",
         "inputSchema":{"type":"object","properties":{},"additionalProperties":false},"annotations":read_only},
        {"name":"jammm_plan","description":"Inspect a batch and check output paths without writing files. No size savings are predicted.",
         "inputSchema":input,"annotations":read_only},
        {"name":"jammm_optimize","description":"Convert a directory recursively. Writes files and reports measured savings, dimensions and failures.",
         "inputSchema":input,"annotations":{"readOnlyHint":false,"destructiveHint":true,"openWorldHint":false}}
    ]})
}

fn scoped(root: &Path, path: &Path) -> Result<PathBuf> {
    ensure!(!path.to_string_lossy().trim().is_empty(), "Ruta vacía");
    ensure!(
        path.components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir)),
        "Usa rutas relativas dentro de la raíz del servidor, sin .."
    );
    #[cfg(windows)]
    ensure!(
        !path.to_string_lossy().contains(':'),
        "Ruta de Windows inválida"
    );
    Ok(root.join(path))
}

impl Server {
    fn invoke(&self, name: &str, args: Value) -> Result<Value> {
        ensure!(args.is_object(), "Se esperaba un objeto de argumentos");
        if name == "jammm_capabilities" {
            ensure!(args == json!({}), "La herramienta no admite argumentos");
            let mut data = agent::capabilities();
            data["server"] = json!({"root":self.root,"allowOverwrite":self.allow_overwrite});
            return Ok(data);
        }
        let mut options: Options = serde_json::from_value(args)?;
        ensure!(
            !options.overwrite || self.allow_overwrite,
            "El servidor no permite sobrescrituras. Elige otro destino."
        );
        options.input = scoped(&self.root, &options.input)?;
        options.output = scoped(&self.root, &options.output)?;
        if name == "jammm_plan" {
            Ok(agent::planned(&preview(options)?))
        } else {
            Ok(agent::completed(&optimize(options, |_| {})?))
        }
    }

    fn dispatch(&self, req: Value, ready: &mut bool) -> Option<Value> {
        let id = &req["id"];
        if req["jsonrpc"] != "2.0"
            || !req["method"].is_string()
            || (req.get("id").is_some() && !(id.is_string() || id.is_i64() || id.is_u64()))
        {
            return Some(fault(&Value::Null, -32600, "Invalid Request"));
        }
        req.get("id")?;
        let respond = |value: Value| Some(json!({"jsonrpc":"2.0","id":id,"result":value}));
        let params = &req["params"];
        match req["method"].as_str()? {
            "initialize" => {
                let Some(requested) = params["protocolVersion"].as_str() else {
                    return Some(fault(id, -32602, "Missing protocolVersion"));
                };
                let version = match requested {
                    "2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25" => requested,
                    _ => "2025-11-25",
                };
                *ready = true;
                respond(
                    json!({"protocolVersion":version,"capabilities":{"tools":{"listChanged":false}},
                    "serverInfo":{"name":"jammmoptimizer","version":env!("CARGO_PKG_VERSION")},
                    "instructions":"Use paths relative to the server root. Plan before writing when destinations are uncertain."}),
                )
            }
            "ping" => respond(json!({})),
            _ if !*ready => Some(fault(id, -32002, "Initialize first")),
            "tools/list" => respond(tools()),
            "tools/call" => {
                let name = match params["name"].as_str() {
                    Some(n @ ("jammm_capabilities" | "jammm_plan" | "jammm_optimize")) => n,
                    _ => return Some(fault(id, -32602, "Unknown tool")),
                };
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let data = self
                    .invoke(name, args)
                    .unwrap_or_else(|e| agent::error(&format!("{e:#}")));
                respond(json!({"content":[{"type":"text","text":data.to_string()}],
                    "isError":data["success"]==false,"structuredContent":data}))
            }
            _ => Some(fault(id, -32601, "Method not found")),
        }
    }

    fn serve(mut self) -> Result<()> {
        self.root = std::fs::canonicalize(self.root)?;
        ensure!(self.root.is_dir(), "La raíz debe ser una carpeta");
        let mut ready = false;
        for line in io::stdin().lock().lines() {
            let line = line?;
            let response = match serde_json::from_str(&line) {
                Ok(req) => self.dispatch(req, &mut ready),
                Err(_) => Some(fault(&Value::Null, -32700, "Parse error")),
            };
            if let Some(data) = response {
                agent::emit(&data)?;
            }
        }
        Ok(())
    }
}

fn fault(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

pub fn main() -> ExitCode {
    let server = Server::parse_from(std::env::args_os().skip(1));
    match server.serve() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("JammmOptimizer MCP · {e:#}");
            ExitCode::FAILURE
        }
    }
}
