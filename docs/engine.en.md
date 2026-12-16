# JammmOptimizer engine

[Español](motor-rust.md)

The [jammmoptimizer-core](../crates/core/src/lib.rs) package accepts options, processes images and returns results. The [CLI](../crates/cli/src/lib.rs) takes care of Clap, the report format and the exit code. The engine can be imported into a Rust application without including the CLI.

## Integration with a desktop application

Add `jammmoptimizer-core` as a local dependency of the application pointing to `crates/core`. The following example illustrates the body of a task run outside the interface thread.

```rust
use jammmoptimizer_core::{optimize, Options, Progress, Report};

fn run(
    options: Options,
    emit: impl FnMut(Progress<'_>) + Send,
) -> Result<Report, String> {
    optimize(options, emit).map_err(|e| format!("{e:#}"))
}
```

The call is blocking. In Tauri it is best to start it in a worker task and send each event to the frontend from the progress function. The event borrows its data for the duration of the call. To queue it for later, serialize the event into an owned value inside the function. The engine does not need to start external processes. Ship the native library next to the application or configure its location before starting the process.

### Options

The frontend can send a JSON object that Serde deserializes as `Options`. Choose absolute paths in the interface so the output does not depend on the application's working directory.

```json
{
  "input": "/data/photos",
  "output": "/data/export",
  "format": "webp",
  "quality": 75,
  "width": 480,
  "sizes": "1x,2x",
  "concurrency": 3,
  "keepOriginals": true,
  "overwrite": false,
  "includeGenerated": false
}
```

Omitted fields take the [defaults](../crates/core/src/options.rs). The default results folder follows the active language: `./resultado` in Spanish and `./output` in English. The input is required. `Options::validate()` validates and normalizes the variants without reading files. The CLI also delegates that validation to the engine. For PNG, `effective_quality()` returns `None`.

### Language

Engine errors are text meant for people and come out in Spanish or English. The language is decided once per process with `jammmoptimizer_core::lang()`: first `JAMMM_LANG` (`es` or `en`), then the first non-empty variable among `LC_ALL`, `LC_MESSAGES` and `LANG`, then the user language on Windows and, if nothing applies, English. An application that embeds the engine can fix the language before the first call by setting `JAMMM_LANG` in the process. New texts use `msg!("español", "english")` or `tr("español", "english")`. The keys of `Options`, `Report` and `Progress` are not translated.

### Progress and errors

| Event | Data | Use |
|---|---|---|
| `started` | `total` | Show how many sources were discovered |
| `image` | `completed`, `total`, `result` | Update progress and show variants or an error |
| `finished` | `summary` | Present sizes, counts and total savings |

`preview_with`, `estimate_with` and `optimize_with` accept a shared `AtomicBool`. Cancellation is cooperative during scans, planning and between encodes. Native calls finish first. Cancellation before processing can return an error. Once processing begins, check `summary.cancelled` and `summary.skipped`. Set `options.summary_only` to retain only failures in plan and conversion rows.

### Catalog and previews

Call `catalog(options, &cancel, receive)` off the UI thread. Each `Source` includes a relative path, size and metadata or an error. Feed the selected paths back into `options.files` to avoid repeated scans. The engine caches up to 8,192 headers by path, size and modification time. `estimate_with(options, None, &cancel)` measures every selected file. Keep the global estimate separate from individual card measurements.

Create one `ThumbnailCache::new(budget_bytes)` per workspace. `preview(path, &options, width, view, &cancel)` returns a temporary PNG. `View::Original` and `View::Compressed` render at card size. `View::Variant(width)` encodes the actual variant before downscaling it for display. Read the file before eviction or cache disposal. Prioritize visible cards and cancel stale requests in the client. Use `options.resume` to validate previously saved files against a receipt for each source and configuration in `.jammm-resume/`. Conversion reads a stable temporary copy and checks the source identity before saving. Recovery relies on filesystem metadata and settings. Changes that preserve all checked metadata can go undetected.

Events are delivered in series. The completion order depends on how long each image takes. The [report](../crates/core/src/model.rs) keeps the results sorted by path, the options, the normalized sizes and the summary. Conflicting paths and configuration errors return `Err` and may end the batch before `finished`. A corrupt file produces a result with `error` and the rest continue. Check `summary.failed` even if the function returned `Ok`.

Dimensions are read with the EXIF orientation applied to the width calculation. [libvips thumbnail](https://www.libvips.org/API/current/ctor.Image.thumbnail.html) orients and resizes during the conversion. JPEG uses a white background and [MozJPEG options](https://www.libvips.org/API/current/method.Image.jpegsave.html). The engine prepares temporary files in each destination directory and waits until all the variants of the source are encoded before publishing them. Publication is per file.

## Verification and reference

```bash
cargo test --workspace --locked
cargo clippy --workspace --all-targets -- -D warnings
```

To also run the historical integration tests against Rust, build in release mode and install the reference dependencies once. Run from the repository root.

```bash
npm ci --prefix reference/node
JAMMM_TEST_BIN="$PWD/target/release/jammmoptimizer" node --test reference/node/tests/integration.test.js
```

### Local measurement of the migration

Twelve copies of a synthetic 2000 × 1440 pixel JPEG were used. Each version was run three times with `-f webp -q 75 -w 1200 -c 5 --no-keep-originals`, always with a new output folder. The peak resident memory of the process was measured with `/usr/bin/time -f '%M'` on Linux. The Rust executable was built in release mode.

| Version | Peaks in KiB | Median in MiB |
|---|---|---:|
| Node.js and Sharp | 156004, 152900, 155408 | 151.8 |
| Rust and libvips | 116184, 113032, 110304 | 110.4 |

The median reduction was 27.3%. The twelve output files from the first run of each version matched byte for byte. This measurement only characterizes that batch, those settings and that machine.
