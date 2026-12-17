//! Servidor local MCP por stdio. Una petición JSON-RPC por línea.
use crate::agent;
use anyhow::{Context, Result, bail, ensure};
use clap::{Command, Parser};
use jammmoptimizer_core::{
    MAX_SAMPLE, Options, Progress, estimate_with, msg, optimize_with, preview_with, tr,
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::{self, BufRead},
    path::{Component, Path, PathBuf},
    process::ExitCode,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

/// Indicadores de cancelación de las llamadas a herramientas en curso, por id de petición.
type Flags = Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>;

enum Inbound {
    Request(Value, Option<Arc<AtomicBool>>),
    Malformed,
}

fn key(id: &Value) -> String {
    id.to_string()
}

/// Lee la entrada estándar en un hilo propio para recibir `notifications/cancelled`
/// mientras una herramienta está trabajando.
fn read_requests(flags: Flags, tx: mpsc::SyncSender<Inbound>) {
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let message = match serde_json::from_str::<Value>(&line) {
            Ok(request) => {
                if request["method"] == "notifications/cancelled" {
                    let flag = request["params"]
                        .get("requestId")
                        .and_then(|id| flags.lock().unwrap().get(&key(id)).cloned());
                    if let Some(flag) = flag {
                        flag.store(true, Ordering::Relaxed);
                    }
                    continue;
                }
                let flag = (request["method"] == "tools/call")
                    .then(|| request.get("id"))
                    .flatten()
                    .filter(|id| id.is_string() || id.is_i64() || id.is_u64())
                    .map(|id| {
                        let flag = Arc::new(AtomicBool::new(false));
                        flags.lock().unwrap().insert(key(id), flag.clone());
                        flag
                    });
                Inbound::Request(request, flag)
            }
            Err(_) => Inbound::Malformed,
        };
        // Keep reading cancellation notifications even if the work queue fills.
        match tx.try_send(message) {
            Ok(()) => {}
            Err(mpsc::TrySendError::Disconnected(_)) => break,
            Err(mpsc::TrySendError::Full(Inbound::Request(request, _))) => {
                if let Some(id) = request.get("id") {
                    flags.lock().unwrap().remove(&key(id));
                    let _ = agent::emit(&fault(id, -32001, tr("Cola llena", "Queue full")));
                }
            }
            Err(mpsc::TrySendError::Full(Inbound::Malformed)) => {}
        }
    }
}

fn localize(command: Command) -> Command {
    command
        .about(tr(
            "Servidor MCP local para JammmOptimizer (stdio)",
            "Local MCP server for JammmOptimizer (stdio)",
        ))
        .mut_arg("root", |arg| {
            arg.help(tr(
                "Carpeta de trabajo. Las rutas de las herramientas son relativas a ella.",
                "Working folder. Tool paths are relative to it.",
            ))
        })
        .mut_arg("allow_overwrite", |arg| {
            arg.help(tr(
                "Permitir que el cliente solicite reemplazar resultados existentes",
                "Allow the client to request replacing existing results",
            ))
        })
}

fn progress_message(token: &Value, completed: usize, total: usize, image: &str) -> Value {
    json!({"jsonrpc":"2.0","method":"notifications/progress","params":{
        "progressToken":token,"progress":completed,"total":total,"message":image}})
}

#[derive(Parser)]
#[command(name = "jammm mcp")]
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
            "output":{"type":"string","minLength":1,"default":tr("resultado","output"),"description":"Destination relative to server root"},
            "format":{"type":"string","enum":["webp","avif","jpeg","jpg","png"],"default":"webp"},
            "quality":{"type":"integer","minimum":1,"maximum":100,"default":75,"description":"Encoder quality. Ignored for PNG."},
            "width":{"type":"integer","minimum":1,"description":"Base width in pixels. Never enlarges."},
            "sizes":{"type":"string","description":"Comma-separated widths or scales, e.g. 480,800 or 0.5x,1x"},
            "concurrency":{"type":"integer","minimum":1,"default":5},
            "keepOriginals":{"type":"boolean","default":true},
            "overwrite":{"type":"boolean","default":false,"description":"Requires server --allow-overwrite"},
            "autoConcurrency":{"type":"boolean"},"memoryLimit":{"type":"integer","minimum":1,"description":"Worker budget in bytes"},
            "deduplicate":{"type":"boolean","default":false},
            "preset":{"type":"string","enum":["fast","balanced","maximum"],"default":"maximum"},
            "targetSize":{"type":"integer","minimum":1,"description":"Target per variant in bytes"},
            "minQuality":{"type":"integer","minimum":1,"maximum":100},
            "skipLarger":{"type":"boolean"},"minSaving":{"type":"number","minimum":0,"maximum":100},
            "files":{"type":"array","items":{"type":"string"},"description":"Input-relative files"},
            "exclude":{"type":"array","items":{"type":"string"},"description":"Input-relative files or folders"},
            "resume":{"type":"boolean","default":false},
            "firstFrame":{"type":"boolean","default":false},
            "includeGenerated":{"type":"boolean","default":false,"description":"Include folders previously generated by JammmOptimizer"},
            "detail":{"type":"string","enum":["full","summary"],"default":"full","description":"summary omits per-image results"}
        }
    });
    let mut estimate_input = input.clone();
    estimate_input["properties"]
        .as_object_mut()
        .unwrap()
        .remove("resume");
    estimate_input["properties"]["all"] = json!({"type":"boolean","default":false});
    estimate_input["properties"]["sample"] = json!({"type":"integer","minimum":1,"maximum":MAX_SAMPLE,"default":5,
        "description":"Images to encode. The estimate is exact when the sample covers the whole batch."});
    let read_only = json!({"readOnlyHint":true,"openWorldHint":false});
    json!({"tools":[
        {"name":"jammm_capabilities","description":"List formats, defaults, options and server limits.",
         "inputSchema":{"type":"object","properties":{},"additionalProperties":false},"annotations":read_only},
        {"name":"jammm_plan","description":"Inspect a batch and check output paths without writing files. No size savings are predicted.",
         "inputSchema":input,"annotations":read_only},
        {"name":"jammm_estimate","description":"Estimate the savings of a batch by encoding a small sample in a temporary folder. Writes no results. Exact when the sample covers every image.",
         "inputSchema":estimate_input,"annotations":read_only},
        {"name":"jammm_optimize","description":"Convert a directory recursively. Writes files and reports measured savings, dimensions and failures. Sends notifications/progress when the request has _meta.progressToken and stops at cooperative checkpoints on notifications/cancelled.",
         "inputSchema":input,"annotations":{"readOnlyHint":false,"destructiveHint":true,"openWorldHint":false}}
    ]})
}

fn scoped(root: &Path, path: &Path) -> Result<PathBuf> {
    ensure!(
        !path.to_string_lossy().trim().is_empty(),
        msg!("Ruta vacía", "Empty path")
    );
    ensure!(
        path.components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir)),
        msg!(
            "Usa rutas relativas dentro de la raíz del servidor, sin ..",
            "Use relative paths inside the server root, without .."
        )
    );
    #[cfg(windows)]
    ensure!(
        !path.to_string_lossy().contains(':'),
        msg!("Ruta de Windows inválida", "Invalid Windows path")
    );
    let joined = root.join(path);
    // Un enlace simbólico dentro de la raíz puede apuntar fuera de ella. Se resuelve el tramo
    // existente más profundo y se comprueba que sigue dentro de la raíz.
    let existing = joined
        .ancestors()
        .find(|ancestor| ancestor.symlink_metadata().is_ok())
        .unwrap_or(root);
    let resolved = std::fs::canonicalize(existing)?;
    ensure!(
        resolved.starts_with(root),
        msg!(
            "La ruta sale de la raíz del servidor a través de un enlace simbólico",
            "The path leaves the server root through a symbolic link"
        )
    );
    Ok(joined)
}

impl Server {
    fn invoke(
        &self,
        name: &str,
        mut args: Value,
        token: Option<&Value>,
        cancel: &AtomicBool,
    ) -> Result<Value> {
        ensure!(
            args.is_object(),
            msg!(
                "Se esperaba un objeto de argumentos",
                "Expected an object of arguments"
            )
        );
        if name == "jammm_capabilities" {
            ensure!(
                args == json!({}),
                msg!(
                    "La herramienta no admite argumentos",
                    "This tool takes no arguments"
                )
            );
            let mut data = agent::capabilities();
            data["server"] = json!({"root":self.root,"allowOverwrite":self.allow_overwrite});
            return Ok(data);
        }
        let object = args.as_object_mut().unwrap();
        let summary = match object.remove("detail") {
            None => false,
            Some(Value::String(detail)) if detail == "full" => false,
            Some(Value::String(detail)) if detail == "summary" => true,
            _ => bail!(msg!(
                "detail debe ser «full» o «summary»",
                "detail must be «full» or «summary»"
            )),
        };
        let all = if name == "jammm_estimate" {
            let all = object
                .remove("all")
                .map(serde_json::from_value::<bool>)
                .transpose()?
                .unwrap_or(false);
            ensure!(
                !all || !object.contains_key("sample"),
                msg!("No combines all y sample", "Do not combine all and sample")
            );
            all
        } else {
            false
        };
        let sample = if name == "jammm_estimate" {
            match object.remove("sample") {
                None => 5,
                Some(value) => value
                    .as_u64()
                    .filter(|n| (1..=MAX_SAMPLE as u64).contains(n))
                    .map(|n| n as usize)
                    .with_context(|| {
                        msg!(
                            "sample debe ser un entero entre 1 y {MAX_SAMPLE}",
                            "sample must be an integer from 1 to {MAX_SAMPLE}"
                        )
                    })?,
            }
        } else {
            5
        };
        let mut options: Options = serde_json::from_value(args)?;
        ensure!(
            !options.overwrite || self.allow_overwrite,
            msg!(
                "El servidor no permite sobrescrituras. Elige otro destino.",
                "The server does not allow overwriting. Choose another destination."
            )
        );
        options.summary_only = summary;
        options.input = scoped(&self.root, &options.input)?;
        options.output = scoped(&self.root, &options.output)?;
        match name {
            "jammm_plan" => {
                let plan = preview_with(options, cancel)?;
                Ok(if summary {
                    agent::planned_summary(&plan)
                } else {
                    agent::planned(&plan)
                })
            }
            "jammm_estimate" => {
                let estimate = estimate_with(options, (!all).then_some(sample), cancel)?;
                Ok(if summary {
                    agent::estimated_summary(&estimate)
                } else {
                    agent::estimated(&estimate)
                })
            }
            _ => {
                let report = thread::scope(|scope| {
                    let (tx, rx) = mpsc::sync_channel::<Value>(64);
                    if token.is_some() {
                        scope.spawn(move || {
                            for event in rx {
                                if agent::emit(&event).is_err() {
                                    cancel.store(true, Ordering::Relaxed);
                                    break;
                                }
                            }
                        });
                    }
                    optimize_with(options, cancel, move |event| {
                        if let (
                            Some(token),
                            Progress::Image {
                                completed,
                                total,
                                result,
                            },
                        ) = (token, event)
                        {
                            let name = result.relative_path.to_string_lossy();
                            // Coalesce intermediate events under backpressure.
                            let event = progress_message(token, completed, total, &name);
                            if completed == total {
                                let _ = tx.send(event);
                            } else {
                                let _ = tx.try_send(event);
                            }
                        }
                    })
                })?;
                Ok(if summary {
                    agent::completed_summary(&report)
                } else {
                    agent::completed(&report)
                })
            }
        }
    }

    fn dispatch(&self, req: Value, ready: &mut bool, cancel: Option<&AtomicBool>) -> Option<Value> {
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
                    "instructions":"Use paths relative to the server root. Plan or estimate before writing when destinations or savings are uncertain."}),
                )
            }
            "ping" => respond(json!({})),
            _ if !*ready => Some(fault(id, -32002, "Initialize first")),
            "tools/list" => respond(tools()),
            "tools/call" => {
                let name = match params["name"].as_str() {
                    Some(
                        n @ ("jammm_capabilities" | "jammm_plan" | "jammm_estimate"
                        | "jammm_optimize"),
                    ) => n,
                    _ => return Some(fault(id, -32602, "Unknown tool")),
                };
                let never = AtomicBool::new(false);
                let cancel = cancel.unwrap_or(&never);
                // Una petición cancelada antes de empezar no se ejecuta ni se responde.
                if cancel.load(Ordering::Relaxed) {
                    return None;
                }
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let token = Some(&params["_meta"]["progressToken"])
                    .filter(|token| token.is_string() || token.is_i64() || token.is_u64());
                let data = self
                    .invoke(name, args, token, cancel)
                    .unwrap_or_else(|e| agent::error(&format!("{e:#}")));
                // El protocolo pide no responder a una petición cancelada.
                if cancel.load(Ordering::Relaxed) {
                    eprintln!(
                        "{}",
                        msg!(
                            "JammmOptimizer MCP · solicitud cancelada",
                            "JammmOptimizer MCP · request cancelled"
                        )
                    );
                    return None;
                }
                respond(json!({"content":[{"type":"text","text":data.to_string()}],
                    "isError":data["success"]==false,"structuredContent":data}))
            }
            _ => Some(fault(id, -32601, "Method not found")),
        }
    }

    fn serve(mut self) -> Result<()> {
        self.root = std::fs::canonicalize(self.root)?;
        ensure!(
            self.root.is_dir(),
            msg!("La raíz debe ser una carpeta", "The root must be a folder")
        );
        let flags: Flags = Arc::default();
        let (tx, rx) = mpsc::sync_channel(64);
        let reader_flags = flags.clone();
        thread::spawn(move || read_requests(reader_flags, tx));
        let mut ready = false;
        // Las peticiones se atienden en serie. Al cerrarse la entrada se terminan las pendientes.
        for message in rx {
            let response = match message {
                Inbound::Malformed => Some(fault(&Value::Null, -32700, "Parse error")),
                Inbound::Request(request, flag) => {
                    let id = request.get("id").map(key);
                    let response = self.dispatch(request, &mut ready, flag.as_deref());
                    if let Some(id) = id {
                        flags.lock().unwrap().remove(&id);
                    }
                    response
                }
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
    let server: Server = crate::help::parse_with(std::env::args_os().skip(1), localize);
    match server.serve() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("JammmOptimizer MCP · {e:#}");
            ExitCode::FAILURE
        }
    }
}
