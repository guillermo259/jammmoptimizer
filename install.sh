#!/usr/bin/env bash
set -euo pipefail

die() { printf '%s\n' "$*" >&2; exit 1; }
[[ $(uname -sm) == 'Linux x86_64' ]] || die 'El instalador requiere Linux x86_64 con glibc.'
cd "$(dirname "${BASH_SOURCE[0]}")"
apps="$HOME/.local/opt/JammmOptimizer"
bin="$HOME/.local/bin"
commands=(jammm jammmoptimizer imgopt)
resources=(libvips-cpp.so.42 libvips-LICENSES.md libvips-versions.json)
documents=(README.md AGENTS.md LICENSE THIRD_PARTY_NOTICES.md docs/agentes.md docs/motor-rust.md skills/jammmoptimizer/SKILL.md skills/jammmoptimizer/agents/openai.yaml)

# Reservar solo nuestros nombres y respetar otros programas del usuario.
[[ ! -L "$apps" ]] || die "La carpeta de instalación es un enlace simbólico: $apps"
for name in "${commands[@]}"; do
  if [[ -L "$bin/$name" ]]; then
    [[ $(readlink "$bin/$name") == "$apps/$name" ]] || die "Ya existe otro enlace en $bin/$name"
  elif [[ -e "$bin/$name" ]]; then
    die "Ya existe otro programa en $bin/$name"
  fi
done

src=$PWD
if [[ -f Cargo.toml && -d crates/cli ]]; then
  command -v cargo >/dev/null || die 'Necesitas Cargo para compilar. También puedes usar el instalador descargable instalar-jammm.sh.'
  src="${CARGO_TARGET_DIR:-target}/release"
  if [[ ! -f "$src/libvips-cpp.so.42" ]]; then
    bash scripts/libvips-linux.sh
  fi
  cargo build --release --locked
fi

mkdir -p "$bin" "$apps"
stage=$(mktemp -d "$apps/.install.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
for name in "${commands[@]}"; do
  install -m 755 "$src/$name" "$stage/$name"
done
for name in "${resources[@]}"; do
  install -m 644 "$src/$name" "$stage/$name"
done
for name in "${documents[@]}"; do
  install -Dm 644 "$name" "$stage/$name"
  mkdir -p "$(dirname "$apps/$name")"
done
for name in "${resources[@]}" "${commands[@]}" "${documents[@]}"; do
  mv -Tf "$stage/$name" "$apps/$name"
done
for name in "${commands[@]}"; do
  if [[ ! -L "$bin/$name" ]]; then
    ln -s "$apps/$name" "$bin/$name"
  fi
done

printf 'JammmOptimizer instalado en %s\n' "$apps"
if [[ :$PATH: != *":$bin:"* ]]; then
  case "${SHELL:-}" in
    */zsh) profile="${ZDOTDIR:-$HOME}/.zshrc" ;;
    *) profile="$HOME/.bashrc" ;;
  esac
  path_line='export PATH="$HOME/.local/bin:$PATH"'
  if ! grep -Fqx "$path_line" "$profile" 2>/dev/null; then
    printf '\n# JammmOptimizer\n%s\n' "$path_line" >> "$profile"
  fi
  printf 'Abre una terminal nueva para activar el comando. Se actualizó %s.\n' "$profile"
fi
printf 'Entra en la carpeta de fotos y ejecuta\n  jammm webp -q 75 --sizes 480,800\n'
