# Usar JammmOptimizer con agentes de IA

[English](agents.en.md)

Si el agente tiene acceso a una terminal, puede ejecutar `jammm` y leer un único objeto JSON. Si el cliente admite MCP por entrada y salida estándar, puede iniciar el servidor local y descubrir las herramientas. Ambas rutas usan el motor Rust y trabajan con archivos locales.

## Desde una terminal

```bash
jammm --version
jammm --capabilities
jammm webp ./fotos -o ./web -q 75 --sizes 480,800 --dry-run --ai
jammm webp ./fotos -o ./web -q 75 --sizes 480,800 --ai
```

El tercer comando lee las cabeceras de las imágenes y revisa rutas y colisiones sin crear archivos. El cuarto ejecuta la conversión. Usa rutas explícitas para delimitar el trabajo. Si omites la entrada, la CLI recorre la carpeta actual y sus subcarpetas. La salida predeterminada es `./resultado` en español y `./output` en inglés, respecto de la terminal (consulta [Idioma de los mensajes](#idioma-de-los-mensajes)).

| Opción | Comportamiento |
|---|---|
| `--capabilities` | Describe formatos, opciones, valores predeterminados, ejemplos y herramientas MCP sin leer imágenes. |
| `--dry-run` | Planifica destinos. El informe incluye `plannedWidth` y `wasClampedByEnlargement`. |
| `--ai` | Escribe un único objeto JSON en stdout y omite el progreso. Incluye `schemaVersion`, `success` y los datos de la operación. |
| `--quiet` | Suprime los mensajes de progreso y el resumen en texto. Conserva los errores y la salida estructurada solicitada. |
| `--estimate` | Codifica una muestra en una carpeta temporal y extrapola el ahorro. No escribe resultados ni marcadores. Con `--sample N` (1 a 200, 5 por defecto) elige cuántas imágenes. Si la muestra cubre todo el lote, `estimate.exact` es `true` y el resultado coincide con el de la conversión. |
| `--include-generated` | Incluye carpetas marcadas como resultados de lotes anteriores. Por defecto se omiten para no reprocesarlas. |

Para pedir un CSV de la conversión usa `--report-format csv` sin `--ai` ni `--dry-run`. La salida de `--report-format json` sigue disponible para las integraciones anteriores.

Para comprobar la instalación sin modificar archivos, ejecuta `jammm doctor --ai`. Devuelve `success`, `version` y una lista `checks`, cada una con `id`, `level` (`ok`, `info`, `warning` o `error`) y `detail`. Solo un `error` hace que `success` sea `false` y que el código de salida sea 1. La comprobación `libvips` carga la biblioteca igual que una conversión y respeta `JAMMM_LIBVIPS`.

### Actualizar y desinstalar

`jammm update --ai` y `jammm uninstall --ai` informan sin cambiar nada. Solo `--yes` aplica los cambios, y solo debes añadirlo si el usuario lo pidió.

| Comando | Sin `--yes` | Con `--yes` |
|---|---|---|
| `jammm update` | Devuelve `currentVersion`, `targetVersion` y `updateAvailable` | Descarga el instalador de la release, comprueba su SHA-256 en `SHA256SUMS` y lo ejecuta |
| `jammm uninstall` | Lista en `remove`, `removeLinks` y `keep` lo que quitaría y lo que conservaría | Elimina únicamente lo que instalaron los scripts de instalación |

`update --version vX.Y.Z` fija la versión. Con una versión igual o anterior hace falta `--force`. En Windows el resultado trae `deferred: true`: el trabajo termina cuando el comando se cierra, y `update` indica el archivo de registro en `log`. `update` necesita `curl`. `JAMMM_RELEASES_URL` cambia el origen de las releases y solo admite `https`, salvo en localhost.

### Idioma de los mensajes

La CLI y el servidor MCP escriben los textos para personas en español o en inglés. El idioma se decide en este orden:

1. `JAMMM_LANG=es` o `JAMMM_LANG=en`, que manda sobre todo lo demás.
2. La primera variable no vacía entre `LC_ALL`, `LC_MESSAGES` y `LANG`. Si empieza por `es` se usa español. Con cualquier otro valor, incluido `C`, inglés.
3. En Windows, el idioma del usuario.
4. Inglés.

Cambian la ayuda de `--help`, los informes de texto, los mensajes de error, `error.message` y `message` del JSON, las descripciones del servidor y la carpeta de resultados predeterminada. **No cambian** las claves del JSON, el esquema MCP, los encabezados del CSV ni los nombres `optimized/` y `originals/`. Un agente que necesite el mismo texto en cualquier máquina debe ejecutar con `JAMMM_LANG=en` (o `es`). En MCP, defínelo en el entorno del servidor. Si dependes de la carpeta de resultados, indica `-o` o `output` explícitamente.

### Interpretar los resultados

- Una simulación válida incluye `dryRun: true`, `summary.planned`, `summary.failed` y `summary.variantsPlanned`. El ahorro solo se conoce tras codificar.
- Una conversión incluye `dryRun: false`, `results` y `summary`. Las claves superiores `processed`, `failed`, `variantsCreated`, `originalMB`, `optimizedMB` y `reductionPercent` facilitan un resumen breve. Los MB son decimales.
- Lee el JSON incluso si la CLI devuelve código 1. `success: false` con `error.message` corresponde a un fallo general. Con `results`, revisa las filas que contienen `error`. Las imágenes correctas ya pueden estar guardadas.
- El código 0 indica éxito. Si el lote está vacío, `total` es 0 y el ahorro es `null`. Un ahorro negativo significa aumento. Las copias de respaldo quedan fuera de la suma.

## Servidor MCP local

Configura el cliente para iniciar `jammm mcp --root <carpeta>` por **stdio**. El servidor espera mensajes JSON-RPC en su entrada estándar hasta que el cliente cierra la conexión. No abre puertos. Las herramientas reciben rutas relativas a la raíz configurada. Se rechazan `..`, las rutas absolutas y los enlaces simbólicos que apunten fuera de la raíz. La raíz predeterminada es el directorio de trabajo del servidor.

En clientes que admiten la clave `mcpServers`, adapta este ejemplo con la carpeta que contiene tus proyectos.

```json
{
  "mcpServers": {
    "jammmoptimizer": {
      "command": "jammm",
      "args": ["mcp", "--root", "/home/usuario/Imagenes"]
    }
  }
}
```

Si el cliente no hereda el PATH, usa la ruta completa al ejecutable. En Windows, por ejemplo, puedes usar `"command": "C:/Users/Ana/AppData/Local/Programs/JammmOptimizer/jammm.exe"` y `"args": ["mcp", "--root", "C:/Users/Ana/Pictures"]`.

Para clientes que usan TOML con una sección `mcp_servers`, el equivalente es el siguiente.

```toml
[mcp_servers.jammmoptimizer]
command = "jammm"
args = ["mcp", "--root", "/home/usuario/Imagenes"]
```

Reinicia el cliente si lo requiere. La instalación de la CLI deja el servidor disponible. Cada cliente elige qué carpeta compartir al configurarlo.

| Herramienta | Acción |
|---|---|
| `jammm_capabilities` | Recibe `{}` y devuelve capacidades, raíz del servidor y permiso de sobrescritura. |
| `jammm_plan` | Planifica variantes y revisa conflictos sin escribir. |
| `jammm_estimate` | Estima el ahorro codificando una muestra. No escribe resultados. Acepta `sample` (1 a 200, 5 por defecto). |
| `jammm_optimize` | Genera los archivos y devuelve el informe medido. Envía progreso y admite cancelación. |

Las tres herramientas de lotes requieren `input`. Para la raíz usa `"input": "."`. Las listas `files` y `exclude` contienen rutas relativas a la entrada. Solo `jammm_estimate` admite `sample` o `all`. Solo el plan y la conversión admiten `resume`.

`preset` admite `fast`, `balanced` y `maximum`. Usa enteros en bytes para `targetSize` y `memoryLimit`. `minQuality` requiere un peso objetivo. `minSaving` es un porcentaje. Otros indicadores son `autoConcurrency`, `deduplicate`, `skipLarger` y `firstFrame`. Usa `firstFrame` solo si se solicitó una extracción estática.

La CLI admite `--summary` para totales y errores o `--jsonl` para eventos de conversión (`started`, `image`, `finished`). Revisa `targetMet` y `omitted` en cada variante. En `summary`, `writtenBytes` incluye resultados nuevos y copias. `deliveryBytes` suma resultados nuevos, variantes reutilizadas y fuentes retenidas si se omitieron todas las variantes. `reusedVariants` cuenta las variantes ya guardadas y verificadas al reanudar. `summary.unmetTargets` incluye las variantes reutilizadas que superan el objetivo. `reusedUnmetTargets` indica cuántas de ellas corresponden a cada imagen.

```json
{
  "input": "viaje",
  "output": "web",
  "format": "webp",
  "quality": 75,
  "sizes": "480,800",
  "concurrency": 3,
  "keepOriginals": true,
  "includeGenerated": false,
  "detail": "summary"
}
```

El servidor rechaza rutas absolutas y componentes `..`. Por defecto, solicita una salida nueva si los resultados ya existen. Para reemplazarlos se necesitan dos ajustes explícitos, iniciar el servidor con `--allow-overwrite` y enviar `"overwrite": true`. Las colisiones dentro del lote siguen bloqueadas.

El escaneo omite las carpetas `optimized/` y `originals/` de lotes anteriores, que contienen el marcador `.jammmoptimizer-output`. La raíz de la salida no se marca, porque puede contener imágenes originales. Envía `"includeGenerated": true` solo si el usuario quiere reprocesarlas. El valor predeterminado `"detail": "full"` incluye `results`; `"summary"` lo omite y conserva los totales, las opciones y el ahorro medido. Usa el resumen para lotes grandes.

### Estimar antes de convertir

`jammm_estimate` agrupa la muestra por formato, peso y resolución. Usa `"all": true` o `--estimate --all` para medir cada archivo. Lee `sample[].measurements` por variante. Evita asignar el porcentaje global a imágenes sin medir. Revisa `lowCoverage`, `planErrors` y `outputConflict` antes de convertir.

- `exact` indica cobertura completa sin fallos. Compara `estimatedOptimizedBytes` con `summary.deliveryBytes` en una conversión nueva.
- `sampleFraction`: parte de los bytes originales que cubre la muestra. Cuanto menor sea, menos fiable es la extrapolación, sobre todo si las imágenes son muy distintas entre sí.
- `estimatedOptimizedBytes` y `estimatedReductionPercent`: el resultado. Preséntalos como una estimación cuando `exact` sea `false`.
- `sample`: las imágenes medidas, con sus bytes. `"detail": "summary"` la omite.
- `sampleFailed` y `sampleErrors`: las imágenes de la muestra que no se pudieron codificar, con la ruta y el motivo. Si hay alguna, `success` es `false`, el código de salida es 1 y `exact` es `false`: la cifra se calculó solo con las imágenes que sí se codificaron, así que trátala como parcial y revisa el error antes de fiarte de ella.

### Progreso y cancelación

Con `_meta.progressToken`, `jammm_optimize` envía `notifications/progress` con `progress`, `total` y `message`. Los clientes lentos pueden perder eventos intermedios. La cola admite hasta 64 peticiones pendientes.

Envía `notifications/cancelled` con el `requestId` de la llamada. El servidor comprueba la señal durante el escaneo, la planificación, la estimación y entre codificaciones. Las solicitudes canceladas quedan sin respuesta. Los archivos publicados se conservan. Usa `jammm_plan` con `resume: true` y los mismos ajustes para revisar lo pendiente. En la CLI se cancela con Ctrl+C.

El servidor admite `initialize`, `ping`, `tools/list` y `tools/call`. Cada llamada devuelve los datos en `structuredContent` y una copia en `content` para clientes que leen texto. Revisa `isError` antes de indicar que el lote terminó correctamente. Las solicitudes se procesan en serie y el paralelismo se aplica dentro de cada lote. La entrada se lee en un hilo aparte para poder recibir cancelaciones mientras una herramienta trabaja. Consulta las especificaciones de [transporte](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports) y [herramientas MCP](https://modelcontextprotocol.io/specification/2025-11-25/server/tools).

## Skill para agentes

La carpeta `skills/jammmoptimizer` contiene `SKILL.md` y los metadatos para Codex. Copia esa carpeta en el directorio de Skills del cliente si deseas que la descubra automáticamente. En Codex, el destino habitual es `~/.codex/skills/jammmoptimizer/`. Para usarla en una conversación nueva, puedes pedir lo siguiente.

> Usa $jammmoptimizer para revisar la carpeta fotos, generar versiones WebP de 480 y 800 píxeles en web y resumir el ahorro y los errores.

La Skill puede usar la CLI directamente aunque el cliente no tenga MCP configurado.
