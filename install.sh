#!/usr/bin/env bash
set -euo pipefail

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
[[ $(uname -sm) == 'Linux x86_64' ]] || die 'El instalador requiere Linux x86_64 con glibc.' 'The installer requires Linux x86_64 with glibc.'
cd "$(dirname "${BASH_SOURCE[0]}")"
apps="$HOME/.local/opt/JammmOptimizer"
bin="$HOME/.local/bin"
commands=(jammm jammmoptimizer imgopt)
resources=(libvips-cpp.so.42 libvips-LICENSES.md libvips-versions.json)
documents=(JammmOptimizer-minimalista.svg README.md README.en.md AGENTS.md AGENTS.en.md LICENSE THIRD_PARTY_NOTICES.md docs/agentes.md docs/agents.en.md docs/motor-rust.md docs/engine.en.md skills/jammmoptimizer/SKILL.md skills/jammmoptimizer/SKILL.en.md skills/jammmoptimizer/agents/openai.yaml)

# Reservar solo nuestros nombres y respetar otros programas del usuario.
[[ ! -L "$apps" ]] || die "La carpeta de instalación es un enlace simbólico: $apps" "The installation folder is a symbolic link: $apps"
for name in "${commands[@]}"; do
  if [[ -L "$bin/$name" ]]; then
    [[ $(readlink "$bin/$name") == "$apps/$name" ]] || die "Ya existe otro enlace en $bin/$name" "Another link already exists at $bin/$name"
  elif [[ -e "$bin/$name" ]]; then
    die "Ya existe otro programa en $bin/$name" "Another program already exists at $bin/$name"
  fi
done

src=$PWD
if [[ -f Cargo.toml && -d crates/cli ]]; then
  command -v cargo >/dev/null || die 'Necesitas Cargo para compilar. También puedes usar el instalador descargable instalar-jammm.sh.' 'You need Cargo to build. You can also use the downloadable installer instalar-jammm.sh.'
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
  if [[ $name == imgopt ]]; then
    ln "$stage/jammmoptimizer" "$stage/imgopt" || install -m 755 "$src/jammmoptimizer" "$stage/imgopt"
  else
    install -m 755 "$src/$name" "$stage/$name"
  fi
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

say "JammmOptimizer instalado en $apps" "JammmOptimizer installed in $apps"
if [[ :$PATH: != *":$bin:"* ]]; then
  case "${SHELL:-}" in
    */zsh) profile="${ZDOTDIR:-$HOME}/.zshrc" ;;
    *) profile="$HOME/.bashrc" ;;
  esac
  path_line='export PATH="$HOME/.local/bin:$PATH"'
  if ! grep -Fqx "$path_line" "$profile" 2>/dev/null; then
    printf '\n# JammmOptimizer\n%s\n' "$path_line" >> "$profile"
  fi
  say "Abre una terminal nueva para activar el comando. Se actualizó $profile." "Open a new terminal to activate the command. Updated $profile."
fi
say $'Entra en la carpeta de fotos y ejecuta\n  jammm webp -q 75 --sizes 480,800' $'Go to your photos folder and run\n  jammm webp -q 75 --sizes 480,800'
