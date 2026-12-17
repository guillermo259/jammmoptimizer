[Español](README.md) · **English**

<a id="readme-top"></a>

[![Contributors][contributors-shield]][contributors-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![Release][release-shield]][release-url]
[![License][license-shield]][license-url]

<br />
<div align="center">
  <a href="https://github.com/guillermo259/jammmoptimizer">
    <img src="JammmOptimizer-minimalista.svg" alt="JammmOptimizer logo" width="360">
  </a>

  <h3 align="center">JammmOptimizer</h3>

  <p align="center">
    Compress whole image folders from the terminal: WebP, AVIF, JPEG and PNG, with savings measured in real bytes.
    <br />
    <a href="https://github.com/guillermo259/jammmoptimizer/releases/latest"><strong>Download the latest release »</strong></a>
    <br />
    <br />
    <a href="CHANGELOG.en.md">Changelog</a>
    &middot;
    <a href="https://github.com/guillermo259/jammmoptimizer/issues/new?labels=bug">Report a bug</a>
    &middot;
    <a href="https://github.com/guillermo259/jammmoptimizer/issues/new?labels=enhancement">Request a feature</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Table of contents</summary>
  <ol>
    <li><a href="#about-the-project">About the project</a>
      <ul><li><a href="#built-with">Built with</a></li></ul>
    </li>
    <li><a href="#getting-started">Getting started</a>
      <ul>
        <li><a href="#prerequisites">Prerequisites</a></li>
        <li><a href="#installation">Installation</a></li>
      </ul>
    </li>
    <li><a href="#usage">Usage</a></li>
    <li><a href="#roadmap">Roadmap</a></li>
    <li><a href="#contributing">Contributing</a></li>
    <li><a href="#license">License</a></li>
    <li><a href="#contact">Contact</a></li>
    <li><a href="#acknowledgments">Acknowledgments</a></li>
  </ol>
</details>

## About the project

JammmOptimizer converts and compresses whole image folders with a single command. You choose the format, quality and sizes. The program walks through the subfolders, keeps your originals and shows how much each file saved.

Processing a large batch on a web service means uploading every photo and reviewing them one by one. JammmOptimizer runs on your machine, processes several images in parallel, and offers JSON output and a local MCP server so an AI agent can use it.

### Built with

<p>
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/libvips-8.15-2B7BB9?style=for-the-badge" alt="libvips">
  <img src="https://img.shields.io/badge/MCP-local_server-6E56CF?style=for-the-badge" alt="MCP">
  <img src="https://img.shields.io/badge/Node.js-339933?style=for-the-badge&logo=nodedotjs&logoColor=white" alt="Node.js">
</p>

Rust and libvips make up the main engine. Node.js with Sharp is kept as a reference version to compare results (requires Node.js 20.9 or later).

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Getting started

### Prerequisites

- **Windows x64.** The installer includes the executables and libvips. It needs no WSL, Rust, Node.js or administrator rights.
- **Linux x86_64 with glibc.** The standalone installer needs no `sudo`, Rust, Node.js or Internet connection.
- **To build from source:** Rust with edition 2024, Cargo, a C compiler, Bash, curl, tar and OpenSSL.

### Installation

**Windows.** From the cloned repository folder or the ZIP, run in PowerShell:

```powershell
.\install.ps1
```

If no local package is found, the script downloads the ZIP from the latest release and verifies its SHA-256. To pin a version, use `.\install.ps1 -Version v1.3.1`. With an explicit version, a local package of a different version is not installed: the script warns and downloads the requested release. If PowerShell blocks the script, run `powershell -ExecutionPolicy Bypass -File .\install.ps1`.

**Linux, option 1: release installer.** Download [instalar-jammm.sh](https://github.com/guillermo259/jammmoptimizer/releases/latest/download/instalar-jammm.sh), open a terminal in its folder and run:

```bash
bash instalar-jammm.sh
```

**Linux, option 2: from source.** Clone the repository and run from its root:

```bash
git clone https://github.com/guillermo259/jammmoptimizer.git
cd jammmoptimizer
bash install.sh
```

The first build downloads libvips 8.15.3 and needs an Internet connection.

Both Linux options install `jammm`, `jammmoptimizer` and `imgopt` in `~/.local/bin`, with the files under `~/.local/opt/JammmOptimizer`. If `~/.local/bin` is not in your `PATH`, the installer adds it to `~/.bashrc` or `~/.zshrc`. Open a new terminal after installing.

Check the installation with:

```bash
jammm --version
jammm doctor
```

`jammm doctor` loads libvips the way a conversion would and checks the executable, the `PATH` and the installation without changing anything. With `--ai` it returns a single JSON object. It exits with code 1 if the engine cannot be loaded.

### Update and uninstall

```bash
jammm update                 # reports the latest version, installs nothing
jammm update --yes           # downloads the release installer, verifies its SHA-256 and runs it
jammm update --version v1.4.0 --force --yes   # a specific version, including older ones
jammm uninstall              # shows which files would be removed
jammm uninstall --yes        # removes them
```

`update` and `uninstall` act only with `--yes`; without it they show what they would do. `update` needs `curl`, downloads `SHA256SUMS` and the release installer, and does not run the installer if the checksum does not match. `uninstall` removes only the files and links created by the installers. Files you added to the install folder are kept and listed. On Linux it does not touch `~/.bashrc` or `~/.zshrc`: it tells you which `PATH` lines you may delete by hand. On Windows both commands finish their work after the command exits, because Windows does not allow replacing a running `.exe`.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Usage

Go to the folder with your images and run:

```bash
cd "$HOME/Trip photos"
jammm webp -q 75 --sizes 480,800
```

The command generates WebP at quality 75 with two maximum widths, 480 and 800 px. The results go to `output/optimized/`, and copies of your originals go to `output/originals/`. If your machine is in Spanish, that folder is called `resultado/` (see [Language](#language)). Your original files are not modified.

```text
Trip photos/
├── cover.jpg
├── beach/sunset.png
└── output/
    ├── originals/
    │   ├── cover.jpg
    │   └── beach/sunset.png
    └── optimized/
        ├── cover-480w.webp
        ├── cover-800w.webp
        └── beach/
            ├── sunset-480w.webp
            └── sunset-800w.webp
```

Each report line shows the variant, its dimensions and the measured savings. `reduction 65.8%` compares the bytes of the original with those of the generated file. Quality is not a percentage of visual loss. If you request a width larger than the original image, the report marks it as `not enlarged`.

### How it works

1. **Scan.** Looks for images in the folder and its subfolders. It skips symbolic links, the current output folder, and the `optimized/` and `originals/` folders of earlier batches, which contain the `.jammmoptimizer-output` marker.
2. **Plan.** Calculates each variant from `--sizes`, applies the EXIF orientation and never enlarges an image.
3. **Process.** Converts several images at once, up to the number set with `-c` (5 by default). The variants of the same image are generated in sequence.
4. **Write and report.** Publishes the files of each image once all its variants are ready, then shows the summary.

If the configuration or the destinations have a problem, the program stops before writing. If a single image fails, the rest of the batch continues. With `--dry-run` you can see the destinations and sizes without creating files.

### Main options

```text
jammm [format] [folder] [options]
```

| Option | Purpose | Default |
|---|---|---|
| `format` | `webp`, `avif`, `jpg`, `jpeg` or `png` | `webp` |
| `-q`, `--quality` | Encoder quality, from 1 to 100. Ignored for PNG. | `75` |
| `-s`, `--sizes` | Widths (`480,800`) or scales (`1x,2x`) | One version per image |
| `-w`, `--width` | Base width for scales | Original width |
| `-o`, `--output` | Results folder | `./output` (`./resultado` in Spanish) |
| `-c`, `--concurrency` | Images processed in parallel | `5` |
| `--no-keep-originals` | Do not copy the originals | Originals are copied |
| `--overwrite` | Replace target files | Existing files are protected |
| `--include-generated` | Also process results from earlier batches | Excluded |
| `--report-format` | Report as `text`, `csv` or `json` | `text` |
| `--dry-run` | Plan without writing files | Off |
| `--estimate` | Estimate the savings from a sample, without writing results | Off |
| `--sample` | Images in the `--estimate` sample, from 1 to 200 | `5` |
| `--ai` | JSON output for agents, including errors | Off |

For the full list, run `jammm --help`.

### Measure and optimize a batch

Run these commands in your photos folder to compare the size of each variant before saving it. The second command applies the same settings.

```bash
jammm webp -q 80 --sizes 480,800 --preset balanced --target-size 150kb --min-quality 50 --estimate --all
jammm webp -q 80 --sizes 480,800 --preset balanced --target-size 150kb --min-quality 50
```

- **Measurement.** `--estimate` groups samples by format, size and resolution. `--all` measures each image, even in batches of more than 200 files. It uses temporary files and may take as long as conversion. Failures make the estimate partial. Output conflicts are reported separately.
- **Compression.** `--preset fast` prioritizes speed, `balanced` offers a middle ground and `maximum` keeps the default effort. For WebP, JPEG and AVIF, `--target-size` searches between `--min-quality` (default 1) and `-q`. Supply integer bytes or decimal KB, MB or GB. If the target cannot be met, the tool warns you and keeps the smallest candidate tested.
- **Savings.** `--skip-larger` skips variants that save no bytes. `--min-saving 10` requires at least 10% savings per variant. If all are skipped, the source stays in place and its size counts toward delivery. `--deduplicate` saves only the first name for each effective width. Otherwise all names for the same width share one encoding.
- **Selection.** Repeat `--file ./cover.jpg --file gallery/01.png` or exclude paths with `--exclude ./drafts`. Use input-relative paths. Animations and multipage files require `--first-frame` and a compatible decoder. The output is static.
- **Resources.** `-c auto --memory-limit 512mb` adjusts concurrency based on available processors, format and the highest image resolution. This budget is an estimate. At least one worker runs.
- **Recovery.** Press Ctrl+C to cancel. Repeat the command with `--resume` to finish pending work. Keep `.jammm-resume/` in the output. Each configuration has a separate record. The engine uses a temporary copy for each image being processed, even with `--no-keep-originals`. If it detects a source change, it discards that image’s temporary files. The engine checks settings, versions, paths, sizes and modification times. Choose another destination if these differ. `--resume` is incompatible with `--overwrite` and `--estimate`.
- **Automation.** `--summary` returns totals and errors in JSON. `--jsonl` emits one event per line during conversion. Use it separately from `--ai` and `--summary`.

### Language

Messages come out in Spanish or English depending on your machine language, with nothing to configure. `jammm` looks, in this order, at `JAMMM_LANG`, `LC_ALL`, `LC_MESSAGES` and `LANG`, and on Windows at the user language. If the value starts with `es` it uses Spanish. Any other value, or no configuration, gives English.

```bash
JAMMM_LANG=en jammm --help   # force English
JAMMM_LANG=es jammm --help   # force Spanish
```

This changes the help, reports, errors and the default results folder (`./output` or `./resultado`). It does not change JSON keys, the MCP schema, CSV headers or the `optimized/` and `originals/` names. The installers follow the same rule. If you write scripts, pass `-o` and set `JAMMM_LANG` to always get the same result.

### Formats

| Format | Input | Output | Notes |
|---|---|---|---|
| WebP | `.webp` | `webp` | Default. Supports transparency. |
| AVIF | `.avif` | `avif` | Supports transparency. |
| JPEG | `.jpg`, `.jpeg` | `jpg`, `jpeg` | MozJPEG, with a white background in transparent areas. |
| PNG | `.png` | `png` | Lossless. Ignores `-q`. |
| TIFF | `.tif`, `.tiff` | Input only | Converted to the format you choose. |

### AI agents and MCP

For an agent, `jammm --capabilities` describes formats and options in JSON, and `--dry-run --ai` previews a batch without writing files. Configure the local MCP server like this:

```json
{
  "mcpServers": {
    "jammmoptimizer": {
      "command": "jammm",
      "args": ["mcp", "--root", "/path/to/your/images"]
    }
  }
}
```

The server offers `jammm_capabilities`, `jammm_plan`, `jammm_estimate` and `jammm_optimize`. With `"detail": "summary"` you receive only the summary for large batches. `jammm_estimate` calculates the savings by encoding a sample and writes nothing. `jammm_optimize` sends `notifications/progress` when the request carries `_meta.progressToken`, and checks for cancellation throughout the batch on `notifications/cancelled`. See the [agent and MCP guide](docs/agents.en.md), the [Codex skill](skills/jammmoptimizer/SKILL.en.md) and the [agent instructions](AGENTS.en.md). Each one also has a Spanish version.

### Troubleshooting

| Problem | Solution |
|---|---|
| The terminal cannot find `jammm` | Open a new terminal and check that `~/.local/bin` (Linux) or the install folder (Windows) is in your `PATH`. |
| libvips error | Run `jammm doctor`. If the library is missing, reinstall. |
| The destination already exists | Use another folder with `-o`, or `--overwrite` to replace it. |
| Destination collision | Two files such as `logo.jpg` and `logo.png` produce the same `logo.webp`. Rename one or move them into subfolders. |
| Earlier results are processed | Since 1.3.0, marked folders are skipped. To include them, use `--include-generated`. |
| High memory use | Use `-c 2` or `-c 1`. |
| The results folder is called `output`, not `resultado` (or the other way round) | The default name follows the machine language. Pass `-o output` or set `JAMMM_LANG=en`. |
| Messages come out in the other language | Set `JAMMM_LANG=es` or `JAMMM_LANG=en`. |

The input and output must be different folders. The exit code is `0` if the process finishes correctly and `1` if an image fails or the batch is interrupted.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Roadmap

See [CHANGELOG.en.md](CHANGELOG.en.md) for the full history.

- [x] Marker to avoid reprocessing earlier results
- [x] `jammm doctor` command
- [x] Automated releases with checksums and a Windows smoke test
- [x] Summary mode in MCP
- [x] Complete third-party notices
- [x] `jammm doctor --ai` for agents
- [x] `jammm update` and `jammm uninstall` commands
- [x] Progress and cancellation in MCP
- [x] Compression estimate for agents (`--estimate`, `jammm_estimate`)
- [x] Interface and documentation in Spanish and English following the machine language
- [x] Individual measurements, presets, terminal cancellation and recovery
- [x] Engine catalog and preview cache
- [ ] Desktop interface with Tauri

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Contributing

Contributions are welcome.

1. Fork the project.
2. Create a branch from `develop`: `git checkout -b feat/change-name`.
3. Write commits in the format `type(scope): description`, for example `fix(cli): correct path handling on Windows`.
4. Run `cargo test --workspace --locked` and `cargo clippy --workspace --all-targets -- -D warnings`.
5. Open a pull request against `develop`.

If you change options or formats, also update the capabilities, the MCP schema and the agent guide. By contributing, you agree that your contribution is distributed under AGPL-3.0-or-later.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## License

Copyright (C) 2026 Guillermo Hernandez.

JammmOptimizer is distributed under the [GNU Affero General Public License v3.0 or later](LICENSE) (AGPL-3.0-or-later). You may use, study, modify and redistribute it. If you distribute it, or modify it and offer it as a network service, you must publish the corresponding source code under the same license.

The licenses of libvips and the Rust dependencies are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Contact

Guillermo Hernandez · [@guillermo259](https://github.com/guillermo259)

Project link: [github.com/guillermo259/jammmoptimizer](https://github.com/guillermo259/jammmoptimizer)

For questions or bugs, open an [issue](https://github.com/guillermo259/jammmoptimizer/issues).

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## Acknowledgments

* [libvips](https://www.libvips.org), the image processing engine
* [clap](https://github.com/clap-rs/clap) and [rayon](https://github.com/rayon-rs/rayon), Rust crates used by the project
* [Sharp](https://sharp.pixelplumbing.com), used by the Node.js reference version
* [Shields.io](https://shields.io), for the badges

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- MARKDOWN LINKS & IMAGES -->
[contributors-shield]: https://img.shields.io/github/contributors/guillermo259/jammmoptimizer.svg?style=for-the-badge
[contributors-url]: https://github.com/guillermo259/jammmoptimizer/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/guillermo259/jammmoptimizer.svg?style=for-the-badge
[forks-url]: https://github.com/guillermo259/jammmoptimizer/network/members
[stars-shield]: https://img.shields.io/github/stars/guillermo259/jammmoptimizer.svg?style=for-the-badge
[stars-url]: https://github.com/guillermo259/jammmoptimizer/stargazers
[issues-shield]: https://img.shields.io/github/issues/guillermo259/jammmoptimizer.svg?style=for-the-badge
[issues-url]: https://github.com/guillermo259/jammmoptimizer/issues
[release-shield]: https://img.shields.io/github/v/release/guillermo259/jammmoptimizer?style=for-the-badge
[release-url]: https://github.com/guillermo259/jammmoptimizer/releases/latest
[license-shield]: https://img.shields.io/github/license/guillermo259/jammmoptimizer.svg?style=for-the-badge
[license-url]: https://github.com/guillermo259/jammmoptimizer/blob/main/LICENSE
