#!/usr/bin/env bash
# Instala la biblioteca compartida con los mismos códecs que la CLI anterior.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(uname -sm) == 'Linux x86_64' ]] || { echo 'Este paquete requiere Linux x86_64 con glibc.' >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
url=https://registry.npmjs.org/@img/sharp-libvips-linux-x64/-/sharp-libvips-linux-x64-1.0.4.tgz
digest='MmWmQ3iPFZr0Iev+BAgVMb3ZyC4KeFc3jFxnNbEPas60e1cIfevbtuyf9nDGIzOaW9PdnDciJm+wFFaTlj5xYw=='
curl -fsSL "$url" -o "$work/vips.tgz"
[[ $(openssl dgst -sha512 -binary "$work/vips.tgz" | openssl base64 -A) == "$digest" ]] || { echo 'No coincide la huella de libvips.' >&2; exit 1; }
tar xzf "$work/vips.tgz" -C "$work" package/lib/libvips-cpp.so.42 package/README.md package/versions.json
for profile in debug release; do
  dest="${CARGO_TARGET_DIR:-target}/$profile"
  mkdir -p "$dest"
  install -m 755 "$work/package/lib/libvips-cpp.so.42" "$dest/libvips-cpp.so.42"
  install -m 644 "$work/package/README.md" "$dest/libvips-LICENSES.md"
  install -m 644 "$work/package/versions.json" "$dest/libvips-versions.json"
done
