#!/usr/bin/env bash
# Genera el paquete portátil y un instalador autónomo con los mismos archivos.
set -euo pipefail
cd "$(dirname "$0")/.."
dest=${CARGO_TARGET_DIR:-target}
if [[ ! -f "$dest/release/libvips-cpp.so.42" ]]; then
  bash scripts/libvips-linux.sh
fi
cargo build --release --locked
archive="$dest/JammmOptimizer-linux-x86_64.tar.gz"
aliases=$(mktemp -d "$dest/aliases.XXXXXXXX")
trap 'rm -rf -- "$aliases"' EXIT
ln "$dest/release/jammmoptimizer" "$aliases/imgopt"
tar -czf "$archive" --transform='s|^|JammmOptimizer/|' JammmOptimizer-minimalista.svg README.md README.en.md AGENTS.md AGENTS.en.md LICENSE THIRD_PARTY_NOTICES.md install.sh \
  docs/agentes.md docs/agents.en.md docs/motor-rust.md docs/engine.en.md skills/jammmoptimizer \
  -C "$dest/release" jammm jammmoptimizer libvips-cpp.so.42 libvips-LICENSES.md libvips-versions.json \
  -C "$(realpath "$aliases")" imgopt

installer="$dest/instalar-jammm.sh"
cat > "$installer" <<'BASH'
#!/usr/bin/env bash
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
start=$(awk '/^__JAMMM_ARCHIVE__$/ { print NR+1; exit }' "$0")
tail -n +"$start" "$0" | tar -xzf - -C "$work"
bash "$work/JammmOptimizer/install.sh"
exit 0
__JAMMM_ARCHIVE__
BASH
cat "$archive" >> "$installer"
chmod +x "$installer"
