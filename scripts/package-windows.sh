#!/usr/bin/env bash
# Empaqueta los binarios GNU x64 de Windows desde Linux.
set -euo pipefail
cd "$(dirname "$0")/.."
target=x86_64-pc-windows-gnu
out=${CARGO_TARGET_DIR:-target}
if [[ ${1:-} != --from-build ]]; then
  cargo build --release --locked --target "$target"
fi
assets="$out/win-build"
mkdir -p "$assets" packages
if [[ ! -f "$assets/vips.tgz" ]]; then
  curl -fsSL https://registry.npmjs.org/@img/sharp-win32-x64/-/sharp-win32-x64-0.33.5.tgz -o "$assets/vips.tgz"
fi
digest='MpY/o8/8kj+EcnxwvrP4aTJSWw/aZ7JIGR4aBeZkZw5B7/Jn+tY9/VNwtcoGmdT7GfggGIU4kygOMSbYnOrAbg=='
[[ $(openssl dgst -sha512 -binary "$assets/vips.tgz" | openssl base64 -A) == "$digest" ]] || { echo 'SHA-512 de libvips incorrecto. / Wrong libvips SHA-512.' >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
tar xzf "$assets/vips.tgz" -C "$work" package/lib/libvips-42.dll package/README.md package/LICENSE package/versions.json
mkdir -p "$work/bundle/docs" "$work/bundle/skills"
cp "$work/package/lib/libvips-42.dll" "$work/bundle/"
cp "$work/package/README.md" "$work/bundle/libvips-LICENSES.md"
cp "$work/package/LICENSE" "$work/bundle/libvips-LICENSE.txt"
cp "$work/package/versions.json" "$work/bundle/libvips-versions.json"
cp "$out/$target/release/"{jammm,jammmoptimizer,imgopt}.exe "$work/bundle/"
cp install.ps1 JammmOptimizer-minimalista.svg README.md README.en.md AGENTS.md AGENTS.en.md LICENSE THIRD_PARTY_NOTICES.md "$work/bundle/"
cp docs/{agentes,agents.en,motor-rust,engine.en}.md "$work/bundle/docs/"
cp -r skills/jammmoptimizer "$work/bundle/skills/"
archive="$PWD/packages/JammmOptimizer-windows-x64.zip"
(cd "$work/bundle" && zip -q -r "$work/bundle.zip" .)
mv "$work/bundle.zip" "$archive"
sha256sum "$archive" | cut -d' ' -f1 > "$archive.sha256"
