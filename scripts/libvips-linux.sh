#!/usr/bin/env bash
# Instala la biblioteca compartida con los mismos códecs que la CLI anterior.
set -euo pipefail
cd "$(dirname "$0")/.."
# Idioma de los mensajes: JAMMM_LANG, luego LC_ALL, LC_MESSAGES y LANG. Sin ninguno, inglés.
# Message language: JAMMM_LANG, then LC_ALL, LC_MESSAGES and LANG. English when none is set.
detect_lang() {
  local v=${JAMMM_LANG:-}
  v=${v,,}
  case $v in es|es[_.@-]*) echo es; return ;; en|en[_.@-]*) echo en; return ;; esac
  for v in "${LC_ALL:-}" "${LC_MESSAGES:-}" "${LANG:-}"; do
    if [[ -n $v ]]; then
      v=${v,,}
      case $v in es|es[_.@-]*) echo es ;; *) echo en ;; esac
      return
    fi
  done
  echo en
}
lang=$(detect_lang)
say() { if [[ $lang == es ]]; then printf '%s\n' "$1"; else printf '%s\n' "$2"; fi; }
die() { say "$1" "$2" >&2; exit 1; }
[[ $(uname -sm) == 'Linux x86_64' ]] || die 'Este paquete requiere Linux x86_64 con glibc.' 'This package requires Linux x86_64 with glibc.'
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
url=https://registry.npmjs.org/@img/sharp-libvips-linux-x64/-/sharp-libvips-linux-x64-1.0.4.tgz
digest='MmWmQ3iPFZr0Iev+BAgVMb3ZyC4KeFc3jFxnNbEPas60e1cIfevbtuyf9nDGIzOaW9PdnDciJm+wFFaTlj5xYw=='
curl -fsSL "$url" -o "$work/vips.tgz"
[[ $(openssl dgst -sha512 -binary "$work/vips.tgz" | openssl base64 -A) == "$digest" ]] || die 'No coincide la huella de libvips.' 'The libvips checksum does not match.'
tar xzf "$work/vips.tgz" -C "$work" package/lib/libvips-cpp.so.42 package/README.md package/versions.json
for profile in debug release; do
  dest="${CARGO_TARGET_DIR:-target}/$profile"
  mkdir -p "$dest"
  install -m 755 "$work/package/lib/libvips-cpp.so.42" "$dest/libvips-cpp.so.42"
  install -m 644 "$work/package/README.md" "$dest/libvips-LICENSES.md"
  install -m 644 "$work/package/versions.json" "$dest/libvips-versions.json"
done
