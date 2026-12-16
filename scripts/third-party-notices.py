#!/usr/bin/env python3
"""Genera THIRD_PARTY_NOTICES.md con los avisos y textos de las dependencias.

Ejecutar desde la raíz del proyecto con las dependencias de Cargo descargadas:
    python3 scripts/third-party-notices.py

Los textos de las bibliotecas de libvips se guardan en third_party/libvips-licenses/.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGETS = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-gnu"]
VERSION_KEYS = {
    "libarchive": "archive",
    "libexif": "exif",
    "libffi": "ffi",
    "libheif": "heif",
    "libimagequant": "imagequant",
    "libpng": "png",
    "librsvg": "rsvg",
    "libspng": "spng",
    "libtiff": "tiff",
    "libvips": "vips",
    "libwebp": "webp",
    "libxml2": "xml",
}


def cargo_json(*args):
    output = subprocess.check_output(
        ["cargo", *args, "--locked"], cwd=ROOT, text=True
    )
    return json.loads(output)


def used_packages():
    used = set()
    for target in TARGETS:
        output = subprocess.check_output(
            [
                "cargo",
                "tree",
                "--locked",
                "--edges",
                "normal",
                "--target",
                target,
                "--prefix",
                "none",
            ],
            cwd=ROOT,
            text=True,
        )
        for line in output.splitlines():
            parts = line.split()
            if len(parts) >= 2 and parts[1].startswith("v"):
                used.add((parts[0], parts[1][1:]))
    return used


def license_files(directory):
    return sorted(
        path
        for path in directory.iterdir()
        if path.is_file()
        and path.name.lower().startswith(
            ("license", "licence", "copying", "unlicense", "notice")
        )
    )


def details(summary, files):
    lines = ["<details>", f"<summary>{summary}</summary>", ""]
    for path in files:
        text = path.read_text(encoding="utf-8", errors="replace").rstrip()
        fence = "~~~~"
        while fence in text:
            fence += "~"
        lines.extend(
            [
                f"**{path.name}**",
                "",
                f"{fence}text",
                text,
                fence,
                "",
            ]
        )
    lines.extend(["</details>", ""])
    return lines


def libvips_sections():
    versions = json.loads(
        (ROOT / "target/release/libvips-versions.json").read_text(encoding="utf-8")
    )
    upstream = (ROOT / "target/release/libvips-LICENSES.md").read_text(
        encoding="utf-8"
    )
    entries = []
    for line in upstream.splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) != 2 or cells[0] in {"Library", ""} or set(cells[0]) == {"-"}:
            continue
        name, license_name = cells[0], cells[1]
        key = VERSION_KEYS.get(name, name)
        version = versions.get(key)
        if version is None:
            if name != "libnsgif":
                raise SystemExit(f"Falta la versión de {name} en libvips-versions.json")
            version = "no indicada"
        license_file = ROOT / "third_party/libvips-licenses" / f"{name}.txt"
        if not license_file.is_file():
            raise SystemExit(f"Falta el texto de licencia de {name}")
        entries.append((name, version, license_name, license_file))

    lines = [
        "## Bibliotecas incluidas con libvips / Libraries bundled with libvips",
        "",
        "Los paquetes de JammmOptimizer incluyen libvips 8.15.3 y las bibliotecas "
        "siguientes. La lista y las condiciones proceden de los avisos de "
        "`@img/sharp-libvips-linux-x64` y `@img/sharp-win32-x64`; las versiones "
        "proceden de `libvips-versions.json`.",
        "",
        "The JammmOptimizer packages include libvips 8.15.3 and the libraries below. "
        "The list and the terms come from the notices of "
        "`@img/sharp-libvips-linux-x64` and `@img/sharp-win32-x64`; the versions "
        "come from `libvips-versions.json`.",
        "",
        "| Biblioteca / Library | Versión / Version | Licencia declarada / Declared license |",
        "|---|---|---|",
    ]
    for name, version, license_name, _ in entries:
        lines.append(f"| {name} | {version} | {license_name} |")
    lines.extend(
        [
            "",
            "Nota de upstream: el uso de bibliotecas bajo LGPLv3 se realiza a "
            "través de la cláusula «cualquier versión posterior» de LGPLv2 o "
            "LGPLv2.1. Los textos completos se reproducen a continuación.",
            "",
            "Upstream note: libraries under LGPLv3 are used through the \"any later "
            "version\" clause of LGPLv2 or LGPLv2.1. The full texts are reproduced "
            "below.",
            "",
        ]
    )
    for name, version, license_name, license_file in entries:
        lines.extend(
            details(
                f"{name} {version} · {license_name}",
                [license_file],
            )
        )
    return lines


def rust_sections():
    metadata = cargo_json("metadata", "--format-version", "1")
    workspace = set(metadata["workspace_members"])
    used = used_packages()
    packages = []
    for package in metadata["packages"]:
        if package["id"] in workspace:
            continue
        key = (package["name"], package["version"])
        if key in used:
            packages.append(package)
    packages.sort(key=lambda package: (package["name"], package["version"]))

    lines = [
        "## Dependencias de Rust / Rust dependencies",
        "",
        "Se incluyen las dependencias normales usadas por los destinos "
        "`x86_64-unknown-linux-gnu` y `x86_64-pc-windows-gnu`, con los textos "
        "de licencia que distribuye cada crate.",
        "",
        "The normal dependencies used by the `x86_64-unknown-linux-gnu` and "
        "`x86_64-pc-windows-gnu` targets are included, with the license texts "
        "each crate ships.",
        "",
        "| Crate | Versión / Version | Licencia declarada / Declared license |",
        "|---|---|---|",
    ]
    for package in packages:
        license_name = package.get("license") or "Sin licencia declarada"
        lines.append(
            f"| {package['name']} | {package['version']} | {license_name} |"
        )
    lines.append("")
    for package in packages:
        directory = Path(package["manifest_path"]).parent
        files = license_files(directory)
        if not files:
            raise SystemExit(
                f"No hay archivos de licencia para {package['name']} {package['version']}"
            )
        source = package.get("repository") or (
            f"https://crates.io/crates/{package['name']}/{package['version']}"
        )
        lines.append(
            f"Origen / Source: <{source}> · Licencia declarada / Declared license: "
            f"{package.get('license') or 'sin declarar / not declared'}."
        )
        lines.append("")
        lines.extend(
            details(
                f"{package['name']} {package['version']}",
                files,
            )
        )
    return lines


def main():
    lines = [
        "# Avisos de terceros / Third-party notices",
        "",
        "JammmOptimizer se distribuye bajo AGPL-3.0-or-later. Este archivo "
        "reúne las atribuciones y los textos de licencia de las bibliotecas "
        "de terceros incluidas en sus paquetes. No modifica la licencia del "
        "proyecto ni sustituye los avisos originales.",
        "",
        "JammmOptimizer is distributed under AGPL-3.0-or-later. This file "
        "gathers the attributions and license texts of the third-party "
        "libraries included in its packages. It does not change the project "
        "license or replace the original notices.",
        "",
        "Se genera con `python3 scripts/third-party-notices.py` a partir de "
        "los metadatos de Cargo, las crates descargadas y los avisos de "
        "libvips. Los textos de las bibliotecas de libvips se guardan en "
        "`third_party/libvips-licenses/`.",
        "",
        "Generated with `python3 scripts/third-party-notices.py` from the Cargo "
        "metadata, the downloaded crates and the libvips notices. The texts of "
        "the libvips libraries are kept in `third_party/libvips-licenses/`.",
        "",
    ]
    lines.extend(libvips_sections())
    lines.extend(rust_sections())
    output = ROOT / "THIRD_PARTY_NOTICES.md"
    output.write_text("\n".join(lines).rstrip() + "\n", encoding="utf-8")
    print(f"Generado {output} ({output.stat().st_size} bytes)")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)