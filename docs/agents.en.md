# Using JammmOptimizer with AI agents

[Español](agentes.md)

If the agent has access to a terminal, it can run `jammm` and read a single JSON object. If the client supports MCP over standard input and output, it can start the local server and discover the tools. Both routes use the Rust engine and work with local files.

## From a terminal

```bash
jammm --version
jammm --capabilities
jammm webp ./photos -o ./web -q 75 --sizes 480,800 --dry-run --ai
jammm webp ./photos -o ./web -q 75 --sizes 480,800 --ai
```

The third command reads the image headers and checks paths and collisions without creating files. The fourth runs the conversion. Use explicit paths to delimit the work. If you omit the input, the CLI walks the current folder and its subfolders. The default output is `./resultado` in Spanish and `./output` in English, relative to the terminal (see [Message language](#message-language)).

| Option | Behavior |
|---|---|
| `--capabilities` | Describes formats, options, defaults, examples and MCP tools without reading images. |
| `--dry-run` | Plans destinations. The report includes `plannedWidth` and `wasClampedByEnlargement`. |
| `--ai` | Writes a single JSON object to stdout and omits progress. It includes `schemaVersion`, `success` and the operation data. |
| `--quiet` | Suppresses progress messages and the text summary. Errors and the requested structured output are kept. |
| `--estimate` | Encodes a sample in a temporary folder and extrapolates the savings. It writes no results or markers. `--sample N` (1 to 200, 5 by default) sets how many images. If the sample covers the whole batch, `estimate.exact` is `true` and the result matches the conversion. |
| `--include-generated` | Includes folders marked as results of earlier batches. They are skipped by default so they are not reprocessed. |

To get a CSV of the conversion use `--report-format csv` without `--ai` or `--dry-run`. The `--report-format json` output remains available for earlier integrations.

To check the installation without modifying files, run `jammm doctor --ai`. It returns `success`, `version` and a `checks` list, each with `id`, `level` (`ok`, `info`, `warning` or `error`) and `detail`. Only an `error` makes `success` `false` and the exit code 1. The `libvips` check loads the library exactly as a conversion does and honors `JAMMM_LIBVIPS`.

### Update and uninstall

`jammm update --ai` and `jammm uninstall --ai` report without changing anything. Only `--yes` applies the changes, and you should only add it if the user asked.

| Command | Without `--yes` | With `--yes` |
|---|---|---|
| `jammm update` | Returns `currentVersion`, `targetVersion` and `updateAvailable` | Downloads the release installer, checks its SHA-256 in `SHA256SUMS` and runs it |
| `jammm uninstall` | Lists in `remove`, `removeLinks` and `keep` what it would remove and what it would keep | Removes only what the installation scripts installed |

`update --version vX.Y.Z` pins the version. An equal or older version needs `--force`. On Windows the result carries `deferred: true`: the work finishes when the command exits, and `update` gives the log file in `log`. `update` needs `curl`. `JAMMM_RELEASES_URL` changes the source of the releases and only accepts `https`, except on localhost.

### Message language

The CLI and the MCP server write text meant for people in Spanish or English. The language is decided in this order:

1. `JAMMM_LANG=es` or `JAMMM_LANG=en`, which overrides everything else.
2. The first non-empty variable among `LC_ALL`, `LC_MESSAGES` and `LANG`. If it starts with `es`, Spanish is used. Any other value, including `C`, gives English.
3. On Windows, the user language.
4. English.

This changes the `--help` text, the text reports, error messages, `error.message` and `message` in the JSON, the server descriptions and the default results folder. It does **not** change JSON keys, the MCP schema, CSV headers or the `optimized/` and `originals/` names. An agent that needs the same text on every machine should run with `JAMMM_LANG=en` (or `es`). In MCP, set it in the server environment. If you depend on the results folder, pass `-o` or `output` explicitly.

### Interpreting the results

- A valid dry run includes `dryRun: true`, `summary.planned`, `summary.failed` and `summary.variantsPlanned`. Savings are only known after encoding.
- A conversion includes `dryRun: false`, `results` and `summary`. The top-level keys `processed`, `failed`, `variantsCreated`, `originalMB`, `optimizedMB` and `reductionPercent` give a short summary. MB are decimal.
- Read the JSON even if the CLI returns code 1. `success: false` with `error.message` is a general failure. With `results`, check the rows that contain `error`. The successful images may already be saved.
- Code 0 means success. If the batch is empty, `total` is 0 and the savings are `null`. A negative saving means an increase. Backup copies are left out of the sum.

## Local MCP server

Configure the client to start `jammm mcp --root <folder>` over **stdio**. The server waits for JSON-RPC messages on its standard input until the client closes the connection. It opens no ports. Tools receive paths relative to the configured root. `..`, absolute paths and symbolic links that point outside the root are rejected. The default root is the server's working directory.

In clients that support the `mcpServers` key, adapt this example with the folder that holds your projects.

```json
{
  "mcpServers": {
    "jammmoptimizer": {
      "command": "jammm",
      "args": ["mcp", "--root", "/home/user/Pictures"]
    }
  }
}
```

If the client does not inherit the PATH, use the full path to the executable. On Windows, for example, you can use `"command": "C:/Users/Ana/AppData/Local/Programs/JammmOptimizer/jammm.exe"` and `"args": ["mcp", "--root", "C:/Users/Ana/Pictures"]`.

For clients that use TOML with an `mcp_servers` section, the equivalent is the following.

```toml
[mcp_servers.jammmoptimizer]
command = "jammm"
args = ["mcp", "--root", "/home/user/Pictures"]
```

Restart the client if it requires it. Installing the CLI leaves the server available. Each client chooses which folder to share when configuring it.

| Tool | Action |
|---|---|
| `jammm_capabilities` | Takes `{}` and returns capabilities, server root and overwrite permission. |
| `jammm_plan` | Plans variants and checks conflicts without writing. |
| `jammm_estimate` | Estimates the savings by encoding a sample. It writes no results. Accepts `sample` (1 to 200, 5 by default). |
| `jammm_optimize` | Generates the files and returns the measured report. It sends progress and supports cancellation. |

The three batch tools require `input`. Use `"input": "."` for the server root. Use `files` and `exclude` for arrays of input-relative paths. Only `jammm_estimate` accepts `sample` or `all`. Only planning and conversion accept `resume`.

Set `preset` to `fast`, `balanced` or `maximum`. Supply `targetSize` and `memoryLimit` in integer bytes. `minQuality` requires a target. `minSaving` is a percentage. Other switches include `autoConcurrency`, `deduplicate`, `skipLarger` and `firstFrame`. Only use `firstFrame` when a static extraction was requested.

The CLI accepts `--summary` for totals and errors or `--jsonl` for conversion events (`started`, `image`, `finished`). Inspect `targetMet` and `omitted` on each variant. In `summary`, `writtenBytes` includes new outputs and backups. `deliveryBytes` counts new outputs, reused variants and sources retained when every variant was skipped. `reusedVariants` counts previously saved variants verified by `resume`. `summary.unmetTargets` includes reused variants that exceed the target. `reusedUnmetTargets` gives the per-image count of those reused variants.

```json
{
  "input": "trip",
  "output": "web",
  "format": "webp",
  "quality": 75,
  "sizes": "480,800",
  "concurrency": 3,
  "keepOriginals": true,
  "includeGenerated": false,
  "detail": "summary"
}
```

The server rejects absolute paths and `..` components. By default, it asks for a new output if the results already exist. Replacing them takes two explicit settings: start the server with `--allow-overwrite` and send `"overwrite": true`. Collisions inside the batch remain blocked.

The scan skips the `optimized/` and `originals/` folders of earlier batches, which contain the `.jammmoptimizer-output` marker. The output root is not marked, because it may contain original images. Send `"includeGenerated": true` only if the user wants to reprocess them. The default `"detail": "full"` includes `results`; `"summary"` omits it and keeps the totals, the options and the measured savings. Use the summary for large batches.

### Estimate before converting

`jammm_estimate` groups the sample by format, byte size and resolution. Use `"all": true` or `--estimate --all` to measure every file. Read `sample[].measurements` for each variant. Never assign the batch ratio to an unmeasured image. Check `lowCoverage`, `planErrors` and `outputConflict` before converting.

- `exact` indicates full coverage without failures. Compare `estimatedOptimizedBytes` with `summary.deliveryBytes` on a fresh conversion.
- `sampleFraction`: the share of the original bytes the sample covers. The lower it is, the less reliable the extrapolation, especially if the images differ a lot.
- `estimatedOptimizedBytes` and `estimatedReductionPercent`: the result. Present them as an estimate when `exact` is `false`.
- `sample`: the measured images, with their bytes. `"detail": "summary"` omits it.
- `sampleFailed` and `sampleErrors`: the sample images that could not be encoded, with the path and the reason. If there are any, `success` is `false`, the exit code is 1 and `exact` is `false`: the figure was computed only from the images that did encode, so treat it as partial and read the error before trusting it.

### Progress and cancellation

With `_meta.progressToken`, `jammm_optimize` sends `notifications/progress` with `progress`, `total` and `message`. Slow clients can miss intermediate events. The request queue accepts up to 64 pending requests.

Send `notifications/cancelled` with the call's `requestId`. The server checks during scans, planning, estimation and between encodes. Cancelled requests receive no response. Completed files remain. Run `jammm_plan` with `resume: true` and the same settings to inspect pending work. Ctrl+C requests cancellation from the CLI.

The server supports `initialize`, `ping`, `tools/list` and `tools/call`. Each call returns the data in `structuredContent` and a copy in `content` for clients that read text. Check `isError` before saying the batch finished correctly. Requests are processed in series and parallelism applies inside each batch. Input is read on a separate thread so cancellations can arrive while a tool is working. See the [transport](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports) and [MCP tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools) specifications.

## Skill for agents

The `skills/jammmoptimizer` folder contains `SKILL.md` (Spanish), `SKILL.en.md` (English) and the metadata for Codex. Copy that folder into the client's Skills directory if you want it discovered automatically. In Codex, the usual destination is `~/.codex/skills/jammmoptimizer/`. To use it in a new conversation, you can ask the following.

> Use $jammmoptimizer to review the photos folder, generate 480 and 800 pixel WebP versions in web and summarize the savings and errors.

The Skill can use the CLI directly even if the client has no MCP configured.
