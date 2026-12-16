use anyhow::Result;
use jammmoptimizer_core::{Options, Preview, Report};
use serde_json::{Value, json};
use std::io::{self, Write};

pub fn capabilities() -> Value {
    let defaults = Options {
        input: ".".into(),
        ..Options::default()
    };
    json!({
        "name":"JammmOptimizer","version":env!("CARGO_PKG_VERSION"),"schemaVersion":1,
        "usage":"jammm [format] [input] [options]",
        "inputExtensions":["jpg","jpeg","webp","avif","png","tif","tiff"],
        "formats":["webp","avif","jpg","jpeg","png"],"defaults":defaults,
        "options":{
            "--ai":"One JSON document on stdout, including failures",
            "--dry-run":"Inspect files and validate destinations without writing images",
            "--quiet":"Suppress progress and text summary",
            "--quality":{"min":1,"max":100,"ignoredFor":["png"]},
            "--width":"Positive pixel width. No enlargement.",
            "--sizes":["480,800","0.5x,1x","1x,2x,3x"],
            "--concurrency":"Positive integer","--output":"Destination directory",
            "--no-keep-originals":"Skip backup copies","--overwrite":"Replace existing outputs",
            "--report-format":["text","json","csv"],"--capabilities":"Describe the CLI",
            "--version":"Print version"
        },
        "exitCodes":{"0":"success","1":"partial or fatal error"},
        "mcp":{"transport":"stdio","command":"jammm mcp --root <directory>",
            "tools":["jammm_capabilities","jammm_plan","jammm_optimize"]},
        "examples":["jammm webp ./fotos --sizes 480,800 --dry-run --ai","jammm avif ./fotos -q 65 --ai"]
    })
}

pub fn error(msg: &str) -> Value {
    json!({"schemaVersion":1,"success":false,"error":{"message":msg}})
}

pub fn planned(p: &Preview) -> Value {
    json!({"schemaVersion":1,"success":p.failed==0,"dryRun":true,
        "options":p.options, "results":p.results,"summary":{"total":p.results.len(),
        "planned":p.results.len()-p.failed,"failed":p.failed,"variantsPlanned":p.variants_planned}})
}

pub fn completed(r: &Report) -> Value {
    let s = &r.summary;
    json!({"schemaVersion":1,"success":s.failed==0,"dryRun":false,
        "processed":s.processed,"failed":s.failed,"variantsCreated":s.variants_created,
        "originalMB":s.original_bytes as f64/1e6,"optimizedMB":s.optimized_bytes as f64/1e6,
        "reductionPercent":s.reduction_percent,
        "options":r.options,"results":r.results,"summary":s})
}

pub fn emit(data: &Value) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, data)?;
    writeln!(out)?;
    out.flush()?;
    Ok(())
}
