# JammmOptimizer

## Uso desde un agente

- Consulta `jammm --capabilities` para descubrir la interfaz. La [Skill de JammmOptimizer](skills/jammmoptimizer/SKILL.md) incluye el flujo recomendado. También hay un [servidor MCP local](docs/agentes.md).
- Para planificar, usa `jammm webp ./fotos -o ./web --sizes 480,800 --dry-run --ai`. Para procesar, quita `--dry-run`. Ajusta rutas y opciones a la solicitud. El escaneo es recursivo.
- Lee el JSON de la salida estándar incluso con código 1. Conserva las salidas anteriores salvo que el usuario solicite reemplazarlas. No atribuyas un ahorro a una simulación.
- En un clon sin instalar, usa `./target/release/jammm` tras compilar. En Windows, el paquete x64 y el instalador están incluidos en el proyecto.

## Desarrollo

El motor compartido vive en `crates/core`. Mantén allí las reglas de planificación, exclusión de rutas y procesamiento. La CLI y el transporte MCP viven en `crates/cli`. La versión en `reference/node` sirve para comparar compatibilidad.

Preserva la separación entre mensajes para humanos y JSON para máquinas. Al cambiar opciones o formatos, actualiza las capacidades, el esquema MCP y la guía de agentes. Los instaladores de Linux y Windows incluyen sus propias copias de la documentación y la Skill.
