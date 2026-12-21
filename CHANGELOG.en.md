# Changelog and roadmap

[Español](CHANGELOG.md)

This file summarizes where JammmOptimizer comes from, what each version includes and where it is going. Dates use the `YYYY-MM-DD` format.

## [1.9.2] - 2026-12-17

### Security

- Processing opens the source image only when the relative path has no `..` and is not absolute, and the file is regular rather than a symbolic link. This covers a file being replaced between the scan and the read.
- The SHA256SUMS check in `jammm update` rejects names with path separators and files that are not regular.
- The Node.js reference version uses `minimatch` 11.0.20, which fixes a memory exhaustion caused by the pattern cache (GHSA-x3pc-7mcg-p4r2).

## [1.9.1] - 2026-12-17

### Security

- The MCP server rejects `input` and `output` paths that leave the root through a symbolic link. Before, only `..`, absolute paths and Windows drives were blocked.
- The Node.js reference version uses Sharp 0.35.6, which fixes three high-severity advisories (GHSA-wq5f-xc86-pv6w, GHSA-rgj7-g3m4-5g8c and GHSA-f88m-g3jw-g9cj). It requires Node.js 20.9 or later.
- The release workflow pins `actions/download-artifact` to version 4.3.0 (GHSA-cxww-7g56-2vh6) and disables `persist-credentials` in `actions/checkout`, so the token is not stored in the git configuration.

## [1.9.0]

- Added file selection, individual and exhaustive estimates, a catalog and desktop preview cache, Ctrl+C and MCP cancellation, per-variant recovery, JSON summaries and JSONL events.
- Recovery tracks settings per source and preserves unmet target counts. If a source changes during conversion, its results are discarded. Selection and exclusions accept `./`.

## [1.8.0]

- Compression presets, bounded quality search, minimum savings and separate byte totals.

## [1.7.0]

- Reuse effective widths, stratify samples and support automatic concurrency and a memory budget.

## [1.6.1]

- Guard animations, non-UTF-8 paths, unrelated files and partial estimates. Improve installation and maintenance.

## [1.6.0] - 2026-12-16

### Added

- Automatic language: the CLI, the MCP server and the installers write text meant for people in Spanish or English depending on the machine language. It is decided by `JAMMM_LANG` (`es` or `en`), then `LC_ALL`, `LC_MESSAGES` and `LANG`, on Windows by the user language, and English if nothing applies. There is nothing to configure.
- The `--help` text of every command, the text reports, errors, `error.message` and `message` in the JSON, the MCP server descriptions and the messages of `install.sh` and `install.ps1` change with the language.
- Documentation in both languages: `README.en.md`, `AGENTS.en.md`, `docs/agents.en.md`, `docs/engine.en.md`, `skills/jammmoptimizer/SKILL.en.md` and `CHANGELOG.en.md`. The installers copy the English versions next to the Spanish ones.
- Language tests: the decision rule, the full help of every command in English and Spanish, reports, errors, the JSON and the MCP server.

### Changed

- The default results folder follows the language: `./resultado` in Spanish and `./output` in English. Pass `-o` to fix it. JSON keys, the MCP schema, CSV headers and the `optimized/` and `originals/` names do not change, so existing batches and scripts keep working.
- The clap help is built at run time so it can switch language. Clap's built-in texts, such as `Usage:` or `Print help`, remain in English.
- Tests that check text pin `JAMMM_LANG=es`.

### Upgrade note

Anyone whose machine is in English will now see English messages and results in `./output`. If a script depends on `./resultado` or on Spanish text, set `JAMMM_LANG=es` or pass `-o resultado`.

## [1.5.1] - 2026-12-16

### Fixed

- The estimate (`--estimate` and `jammm_estimate`) exited with code 0 and `success: true` even when part of the sample failed, and it discarded the error. Now a failure to encode a sample image makes `success` `false` and the exit code 1, like the real conversion of that batch. `estimate.sampleErrors` says which image failed and why, and the text CLI shows it marked as "partial". The figure is still computed from the images that did encode.

## [1.5.0] - 2026-12-16

### Added

- Progress in MCP: if the `jammm_optimize` call carries `_meta.progressToken`, the server sends `notifications/progress` with the finished images, the total and the current image. Without a token it sends nothing.
- Cancellation in MCP: `notifications/cancelled` stops `jammm_optimize` before it starts the next image. The image in progress finishes and is published whole, pending ones are not processed and the server does not answer the cancelled request, as the protocol says. To receive the cancellation while it works, input is read on a separate thread.
- `optimize_with` in the engine, with a cancellation flag, and the `summary.skipped` and `summary.cancelled` fields in JSON reports.
- Compression estimate: `jammm webp ./photos --estimate [--sample N]` and the MCP tool `jammm_estimate` encode a sample in a temporary folder and extrapolate the savings. They write no results or markers. With a sample that covers the whole batch the result is exact and matches the real conversion. Otherwise they report `sampleFraction` so you can judge its reliability.
- Tests for cancellation in the engine and over the MCP protocol, for progress with and without a token, and for the estimate matching the real conversion.

### Changed

- `jammm --capabilities` and the MCP schema include `--estimate`, `--sample`, `jammm_estimate` and the progress and cancellation notifications.
- Summary reports include `skipped` and `cancelled`. They are new fields and do not change the existing ones.

## [1.4.0] - 2026-12-16

### Added

- `jammm update`: queries the latest GitHub release, downloads `SHA256SUMS` and the installer for your platform, checks the SHA-256 checksum and only then runs it. Without `--yes` it only reports. It supports `--version vX.Y.Z` and `--force` to reinstall or go back to an older version.
- `jammm uninstall`: removes only the files and links created by the installers. It keeps and lists what is not its own, does not edit `~/.bashrc` or `~/.zshrc`, and points out the `PATH` line. Without `--yes` it only shows the plan.
- `jammm doctor --ai`: a single JSON with a list of checks (`ok`, `info`, `warning`, `error`). It also checks whether `curl` is available for `update`.
- SHA-256 implemented in the project itself and verified with the NIST vectors, to avoid adding dependencies or third-party notices.
- On Windows, `update` and `uninstall` finish their work when the command exits, because a running `.exe` cannot be replaced. Windows CI reinstalls 1.3.1 with `update` and removes it with `uninstall` to check both flows and the `PATH` cleanup.
- Tests with a local release server: successful update, tampered checksum, invalid versions, rejection of insecure origins and uninstalling without touching files that are not ours.

### Changed

- `doctor`, `update` and `uninstall` appear in `jammm --help` and in `--capabilities`, with their behavior without `--yes`.

## [1.3.1] - 2026-12-16

### Fixed

- The `.jammmoptimizer-output` marker is no longer written in the output root. With `-o clients/A` over `clients/A/photos`, the next batch over `clients` skipped the whole `A` folder, including its original images. Now the marker lives only in `optimized/` and `originals/`, the folders the program generates.
- `jammm doctor` loads libvips the same way a conversion does and shows its version. Before, it only checked that a file existed and accepted a nonexistent `JAMMM_LIBVIPS`. Now it exits with code 1 if the engine cannot be loaded.
- `install.ps1 -Version vX.Y.Z` checks the version of the local package before installing it. If it does not match, it warns and downloads the requested release.
- `AGENTS.md` describes the current distribution through GitHub Releases. `jammm doctor` appears in `--help` and in `--capabilities`.

### Added

- Regression tests for the marker, for `doctor` with a nonexistent library and for the `-Version` flow on Windows.
- A test that compares the file list of `install.sh` and `install.ps1` with the one the CLI uses, so they cannot drift apart.

### Upgrade note

Output folders created with 1.3.0 carry the marker in their root and 1.3.1 no longer recognizes it, so a new batch will process them once more. Use `--include-generated` only if you want that on purpose.

## [1.3.0] - 2026-12-16

### Added

- Automated publishing to GitHub Releases when a `v*` tag is created. Each release includes the Windows package, the Linux package, the standalone installer, `install.ps1`, the licenses and `SHA256SUMS`.
- Automatic check of the installation and of a real conversion on Linux and on a Windows runner before publishing.
- `jammm doctor` to check the executable, libvips, the command in `PATH` and the user installation without modifying files.
- The `--include-generated` option in the CLI and the `includeGenerated` field in MCP to include earlier results when explicitly requested.
- A `detail` field in `jammm_plan` and `jammm_optimize`. The `summary` value omits the image list and shrinks the response.
- Automated tests for MCP, exclusion of earlier results, paths outside the root and overwrite protection.
- `THIRD_PARTY_NOTICES.md` with the notices and texts of the Rust and libvips dependencies, together with a generator to keep it up to date.

### Changed

- The Windows ZIP is no longer versioned. Packages are generated in CI and distributed as GitHub Releases assets.
- `install.ps1` uses a complete local copy if there is one, then a nearby ZIP and, if there is neither, downloads the requested release and verifies its SHA-256.
- Installers and packages include `THIRD_PARTY_NOTICES.md`.
- The agent guide and the Skill document the output marker, `includeGenerated` and the summary mode.

### Fixed

- Results of earlier batches are no longer processed again when another batch runs with a different output folder inside the same input. The scan skips the folders that contain `.jammmoptimizer-output`.

## [1.2.0] - Previous baseline

### What we already had

- A shared Rust engine, separated from the CLI, with batch processing and progress events for a future graphical interface.
- The `jammm`, `jammmoptimizer` and `imgopt` commands for WebP, AVIF, JPEG and PNG, with TIFF input, EXIF orientation, several sizes, concurrency limits and no enlargement of small images.
- Copies of originals, exclusion of the current output, collision detection, protection of existing files and text, CSV and JSON reports.
- JSON output for agents, `--capabilities`, `--dry-run` and a local MCP server with `jammm_capabilities`, `jammm_plan` and `jammm_optimize`.
- Installers for Linux x86_64 and Windows x64 with libvips included, the AGPL-3.0-or-later license and documentation for agents.

## Starting point

The first reference version lives in `reference/node`. It was a Node.js CLI that used Sharp to convert, resize and compress images. It solved the original problem of processing whole folders without depending on external tools such as Squoosh, but it kept the engine tied to that environment.

The migration to Rust separated the engine from the terminal interface, kept format and report compatibility and reduced memory use in the measurement documented in `docs/engine.en.md`. The Rust CLI became the main implementation and the Node.js version stayed as a reference to compare behavior.

## Where we are going

- **2.0.0, desktop application:** integrate `jammmoptimizer-core` into Tauri. The engine already offers progress events, cancellation and estimation, and the distribution, diagnostics and updates of the CLI are solved.
- **Sustainable distribution:** keep binaries out of the Git history and publish each version with its source code, checksums and third-party notices.
