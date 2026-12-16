# JammmOptimizer

[English](AGENTS.en.md)

## Uso desde un agente

- Consulta `jammm --capabilities` para descubrir la interfaz. La [Skill de JammmOptimizer](skills/jammmoptimizer/SKILL.md) incluye el flujo recomendado. También hay un [servidor MCP local](docs/agentes.md).
- Para planificar, usa `jammm webp ./fotos -o ./web --sizes 480,800 --dry-run --ai`. Para estimar el ahorro antes de convertir, usa `--estimate --ai`; no escribe nada. Para procesar, quita `--dry-run`. Ajusta rutas y opciones a la solicitud. El escaneo es recursivo.
- Usa `--file` y `--exclude` para seleccionar, `--estimate --all` para medir cada imagen y `--summary` para totales y errores. Comprueba `targetMet` si hay un peso objetivo. Tras una interrupción usa `--resume` con los mismos ajustes. Usa `--first-frame` solo si el usuario quiere una imagen fija.
- Los textos para personas, incluidos `error.message` y `message` del JSON, salen en español o en inglés según el idioma de la máquina (`JAMMM_LANG`, `LC_ALL`, `LC_MESSAGES` o `LANG`). Si necesitas un texto estable, ejecuta con `JAMMM_LANG=en`. Las claves del JSON no cambian. La carpeta de resultados predeterminada es `./resultado` en español y `./output` en inglés.
- Lee el JSON de la salida estándar incluso con código 1. Conserva las salidas anteriores salvo que el usuario solicite reemplazarlas. No atribuyas un ahorro a una simulación.
- En un clon sin instalar, usa `./target/release/jammm` tras compilar. En Windows, `install.ps1` descarga el paquete x64 de GitHub Releases cuando no hay uno local. Para comprobar una instalación, ejecuta `jammm doctor --ai`. `jammm update` y `jammm uninstall` solo actúan con `--yes`; no los uses con `--yes` sin que el usuario lo pida.

## Desarrollo

El motor compartido vive en `crates/core`. Mantén allí las reglas de planificación, exclusión de rutas y procesamiento. La CLI y el transporte MCP viven en `crates/cli`. La versión en `reference/node` sirve para comparar compatibilidad.

Los marcadores de salida `.jammmoptimizer-output` viven solo en `optimized/` y `originals/`. Nunca los escribas en la raíz de la salida, porque esa carpeta puede contener imágenes originales. `crates/cli/src/maintenance/mod.rs` lista los archivos que instalan `install.sh` e `install.ps1`; una prueba comprueba que coinciden, así que actualiza ambos lados.

Todo texto nuevo para personas va en los dos idiomas con `msg!` o `tr()` de `jammmoptimizer_core`, y la ayuda de clap se define en `crates/cli/src/help.rs`. No traduzcas claves JSON, encabezados CSV ni los nombres `optimized/` y `originals/`. Las pruebas que comprueban textos fijan `JAMMM_LANG`.

Preserva la separación entre mensajes para humanos y JSON para máquinas. Al cambiar opciones o formatos, actualiza las capacidades, el esquema MCP y la guía de agentes. Los instaladores de Linux y Windows incluyen sus propias copias de la documentación y la Skill.
