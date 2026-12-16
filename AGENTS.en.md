# JammmOptimizer

[Español](AGENTS.md)

## Using it from an agent

- Run `jammm --capabilities` to discover the interface. The [JammmOptimizer Skill](skills/jammmoptimizer/SKILL.en.md) describes the recommended flow. There is also a [local MCP server](docs/agents.en.md).
- To plan, use `jammm webp ./photos -o ./web --sizes 480,800 --dry-run --ai`. To estimate the savings before converting, use `--estimate --ai`; it writes nothing. To process, remove `--dry-run`. Adjust paths and options to the request. The scan is recursive.
- Use `--file` and `--exclude` for selection, `--estimate --all` for per-image measurements and `--summary` for totals and errors. Check `targetMet` for size targets. Use `--resume` with identical settings after interruption. Only use `--first-frame` if the user wants a static image.
- Text meant for people, including `error.message` and `message` in the JSON, comes out in Spanish or English depending on the machine language (`JAMMM_LANG`, `LC_ALL`, `LC_MESSAGES` or `LANG`). If you need stable text, run with `JAMMM_LANG=en`. JSON keys never change. The default results folder is `./resultado` in Spanish and `./output` in English.
- Read the JSON on standard output even when the exit code is 1. Keep earlier outputs unless the user asks to replace them. Do not attribute savings to a dry run.
- In an unbuilt clone, use `./target/release/jammm` after building. On Windows, `install.ps1` downloads the x64 package from GitHub Releases when there is no local one. To check an installation, run `jammm doctor --ai`. `jammm update` and `jammm uninstall` only act with `--yes`; do not use `--yes` unless the user asks for it.

## Development

The shared engine lives in `crates/core`. Keep the planning, path exclusion and processing rules there. The CLI and the MCP transport live in `crates/cli`. The version in `reference/node` is used to compare compatibility.

The `.jammmoptimizer-output` output markers live only in `optimized/` and `originals/`. Never write them in the output root, because that folder may contain original images. `crates/cli/src/maintenance/mod.rs` lists the files installed by `install.sh` and `install.ps1`; a test checks that they match, so update both sides.

Every new text meant for people goes in both languages with `msg!` or `tr()` from `jammmoptimizer_core`, and the clap help is defined in `crates/cli/src/help.rs`. Do not translate JSON keys, CSV headers or the `optimized/` and `originals/` names. Tests that check text pin `JAMMM_LANG`.

Keep human messages and machine JSON separate. When you change options or formats, update the capabilities, the MCP schema and the agent guide. The Linux and Windows installers ship their own copies of the documentation and the Skill.
