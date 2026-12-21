# Changelog y hoja de ruta

[English](CHANGELOG.en.md)

Este archivo resume de dónde viene JammmOptimizer, qué incluye cada versión y hacia dónde va. Las fechas usan el formato `AAAA-MM-DD`.

## [1.9.2] - 2026-12-17

### Seguridad

- El procesamiento abre la imagen de origen solo si la ruta relativa no contiene `..` ni es absoluta y el archivo es regular, no un enlace simbólico. Cubre un reemplazo del archivo entre el escaneo y la lectura.
- La comprobación de SHA256SUMS de `jammm update` rechaza nombres con separadores de ruta y archivos que no sean regulares.
- La versión de referencia en Node.js usa `minimatch` 11.0.20, que corrige un agotamiento de memoria por la caché de patrones (GHSA-x3pc-7mcg-p4r2).

## [1.9.1] - 2026-12-17

### Seguridad

- El servidor MCP rechaza las rutas de `input` y `output` que salen de la raíz a través de un enlace simbólico. Antes solo se bloqueaban `..`, las rutas absolutas y las unidades de Windows.
- La versión de referencia en Node.js usa Sharp 0.35.6, que corrige tres avisos de seguridad de gravedad alta (GHSA-wq5f-xc86-pv6w, GHSA-rgj7-g3m4-5g8c y GHSA-f88m-g3jw-g9cj). Exige Node.js 20.9 o superior.
- El workflow de publicación fija `actions/download-artifact` en la versión 4.3.0 (GHSA-cxww-7g56-2vh6) y desactiva `persist-credentials` en `actions/checkout`, para que el token no quede guardado en la configuración de git.

## [1.9.0]

- Añadimos selección por archivo, estimaciones individuales y exhaustivas, catálogo y caché de vistas previas para escritorio, cancelación con Ctrl+C y MCP, reanudación por variante, resúmenes JSON y eventos JSONL.
- La reanudación separa los ajustes por fuente y conserva el recuento de objetivos incumplidos. Si el original cambia durante la conversión, se descarta el resultado de esa imagen. La selección y las exclusiones aceptan `./`.

## [1.8.0]

- Perfiles de compresión, búsqueda de calidad por peso objetivo, ahorro mínimo y desglose de bytes.

## [1.7.0]

- Reutilización de anchos, muestreo por grupos, concurrencia automática y presupuesto de memoria.

## [1.6.1]

- Protección de animaciones, nombres no UTF-8, carpetas ajenas y estimaciones parciales. Mejoras de instalación y mantenimiento.

## [1.6.0] - 2026-12-16

### Añadido

- Idioma automático: la CLI, el servidor MCP y los instaladores escriben los textos para personas en español o en inglés según el idioma de la máquina. Se decide con `JAMMM_LANG` (`es` o `en`), después `LC_ALL`, `LC_MESSAGES` y `LANG`, en Windows con el idioma del usuario, y si nada aplica con inglés. No hay que configurar nada.
- Cambian la ayuda de `--help` y de cada comando, los informes de texto, los errores, `error.message` y `message` del JSON, las descripciones del servidor MCP y los mensajes de `install.sh` e `install.ps1`.
- Documentación en los dos idiomas: `README.en.md`, `AGENTS.en.md`, `docs/agents.en.md`, `docs/engine.en.md`, `skills/jammmoptimizer/SKILL.en.md` y `CHANGELOG.en.md`. Los instaladores copian las versiones en inglés junto a las españolas.
- Pruebas del idioma: la regla de decisión, la ayuda completa de cada comando en inglés y en español, los informes, los errores, el JSON y el servidor MCP.

### Cambiado

- La carpeta de resultados predeterminada sigue el idioma: `./resultado` en español y `./output` en inglés. Indica `-o` para fijarla. Las claves del JSON, el esquema MCP, los encabezados del CSV y los nombres `optimized/` y `originals/` no cambian, así que los lotes y scripts existentes siguen funcionando.
- La ayuda de clap se construye al ejecutar para poder cambiar de idioma. Los textos integrados de clap, como `Usage:` o `Print help`, siguen en inglés.
- Las pruebas que comprueban textos fijan `JAMMM_LANG=es`.

### Nota de actualización

Quien tenga la máquina en inglés verá ahora los mensajes en inglés y los resultados en `./output`. Si un script depende de `./resultado` o de textos en español, define `JAMMM_LANG=es` o pasa `-o resultado`.

## [1.5.1] - 2026-12-16

### Corregido

- La estimación (`--estimate` y `jammm_estimate`) terminaba con código 0 y `success: true` aunque fallara parte de la muestra, y descartaba el error. Ahora un fallo al codificar una imagen de la muestra hace que `success` sea `false` y que el código de salida sea 1, igual que la conversión real de ese lote. `estimate.sampleErrors` indica qué imagen falló y por qué, y la CLI de texto lo muestra con la indicación «parcial». La cifra se sigue calculando con las imágenes que sí se codificaron.

## [1.5.0] - 2026-12-16

### Añadido

- Progreso en MCP: si la llamada a `jammm_optimize` lleva `_meta.progressToken`, el servidor envía `notifications/progress` con las imágenes terminadas, el total y la imagen actual. Sin token no envía nada.
- Cancelación en MCP: `notifications/cancelled` detiene `jammm_optimize` antes de empezar la siguiente imagen. La imagen en curso termina y se publica completa, las pendientes no se procesan y el servidor no responde a la petición cancelada, como indica el protocolo. Para recibir la cancelación mientras trabaja, la entrada se lee en un hilo aparte.
- `optimize_with` en el motor, con un indicador de cancelación, y los campos `summary.skipped` y `summary.cancelled` en los informes JSON.
- Estimación de compresión: `jammm webp ./fotos --estimate [--sample N]` y la herramienta MCP `jammm_estimate` codifican una muestra en una carpeta temporal y extrapolan el ahorro. No escriben resultados ni marcadores. Con una muestra que cubre todo el lote el resultado es exacto y coincide con la conversión real. En otro caso informan de `sampleFraction` para juzgar su fiabilidad.
- Pruebas de cancelación en el motor y por el protocolo MCP, de progreso con y sin token, y de que la estimación coincide con la conversión real.

### Cambiado

- `jammm --capabilities` y el esquema MCP incluyen `--estimate`, `--sample`, `jammm_estimate` y las notificaciones de progreso y cancelación.
- Los informes de resumen incluyen `skipped` y `cancelled`. Son campos nuevos que no cambian los existentes.

## [1.4.0] - 2026-12-16

### Añadido

- `jammm update`: consulta la última release de GitHub, descarga `SHA256SUMS` y el instalador de tu plataforma, comprueba la huella SHA-256 y solo entonces lo ejecuta. Sin `--yes` solo informa. Admite `--version vX.Y.Z` y `--force` para reinstalar o volver a una versión anterior.
- `jammm uninstall`: elimina únicamente los archivos y enlaces que crearon los instaladores. Conserva y lista lo que no es suyo, no edita `~/.bashrc` ni `~/.zshrc` y avisa de la línea del `PATH`. Sin `--yes` solo muestra el plan.
- `jammm doctor --ai`: un único JSON con una lista de comprobaciones (`ok`, `info`, `warning`, `error`). Comprueba también si `curl` está disponible para `update`.
- SHA-256 implementado en el propio proyecto y verificado con los vectores del NIST, para no añadir dependencias ni avisos de terceros.
- En Windows, `update` y `uninstall` terminan su trabajo cuando el comando se cierra, porque no se puede reemplazar un `.exe` en uso. El CI de Windows reinstala 1.3.1 con `update` y desinstala con `uninstall` para comprobar ambos flujos y la limpieza del `PATH`.
- Pruebas con un servidor de releases local: actualización correcta, huella manipulada, versiones inválidas, rechazo de orígenes no seguros y desinstalación sin tocar archivos ajenos.

### Cambiado

- `doctor`, `update` y `uninstall` aparecen en `jammm --help` y en `--capabilities`, con su comportamiento sin `--yes`.

## [1.3.1] - 2026-12-16

### Corregido

- El marcador `.jammmoptimizer-output` ya no se escribe en la raíz de la salida. Con `-o clientes/A` sobre `clientes/A/fotos`, el siguiente lote sobre `clientes` omitía toda la carpeta `A`, incluidas sus imágenes originales. Ahora el marcador vive solo en `optimized/` y `originals/`, que son las carpetas que genera el programa.
- `jammm doctor` carga libvips con el mismo método que una conversión y muestra su versión. Antes solo comprobaba que existiera un archivo y daba por bueno un `JAMMM_LIBVIPS` inexistente. Ahora termina con código 1 si el motor no se puede cargar.
- `install.ps1 -Version vX.Y.Z` comprueba la versión del paquete local antes de instalarlo. Si no coincide, avisa y descarga la release solicitada.
- `AGENTS.md` describe la distribución actual por GitHub Releases. `jammm doctor` aparece en `--help` y en `--capabilities`.

### Añadido

- Pruebas de regresión del marcador, de `doctor` con una biblioteca inexistente y del flujo de `-Version` en Windows.
- Una prueba que compara la lista de archivos de `install.sh` e `install.ps1` con la que usa la CLI, para que no se desincronicen.

### Nota de actualización

Las carpetas de salida creadas con 1.3.0 llevan el marcador en su raíz y 1.3.1 ya no lo reconoce, así que un lote nuevo las procesará una vez más. Usa `--include-generated` solo si quieres hacerlo a propósito.

## [1.3.0] - 2026-12-16

### Añadido

- Publicación automatizada en GitHub Releases al crear una etiqueta `v*`. Cada release incluye el paquete de Windows, el paquete de Linux, el instalador autónomo, `install.ps1`, las licencias y `SHA256SUMS`.
- Comprobación automática de la instalación y de una conversión real en Linux y en un runner Windows antes de publicar.
- `jammm doctor` para revisar el ejecutable, libvips, el comando en `PATH` y la instalación de usuario sin modificar archivos.
- Opción `--include-generated` en la CLI y campo `includeGenerated` en MCP para incluir resultados anteriores cuando se solicita expresamente.
- Campo `detail` en `jammm_plan` y `jammm_optimize`. El valor `summary` omite la lista de imágenes y reduce el tamaño de la respuesta.
- Pruebas automáticas para MCP, exclusión de resultados anteriores, rutas fuera de la raíz y protección contra sobrescrituras.
- `THIRD_PARTY_NOTICES.md` con los avisos y textos de las dependencias de Rust y de libvips, junto con un generador para mantenerlo actualizado.

### Cambiado

- El ZIP de Windows ya no se versiona. Los paquetes se generan en CI y se distribuyen como assets de GitHub Releases.
- `install.ps1` usa una copia local completa si existe, después un ZIP cercano y, si no hay ninguno, descarga la release indicada y verifica su SHA-256.
- Los instaladores y paquetes incluyen `THIRD_PARTY_NOTICES.md`.
- La guía de agentes y la Skill documentan el marcador de salida, `includeGenerated` y el modo resumido.

### Corregido

- Los resultados de lotes anteriores ya no se vuelven a procesar cuando se ejecuta otro lote con una carpeta de salida distinta dentro de la misma entrada. El escaneo omite las carpetas que contienen `.jammmoptimizer-output`.

## [1.2.0] - Base anterior

### Lo que ya teníamos

- Motor compartido en Rust, separado de la CLI, con procesamiento por lotes y eventos de progreso para una futura interfaz gráfica.
- Comandos `jammm`, `jammmoptimizer` e `imgopt` para WebP, AVIF, JPEG y PNG, con entrada TIFF, orientación EXIF, varios tamaños, límites de concurrencia y sin ampliación de imágenes pequeñas.
- Copias de originales, exclusión de la salida actual, detección de colisiones, protección de archivos existentes e informes en texto, CSV y JSON.
- Salida JSON para agentes, `--capabilities`, `--dry-run` y servidor MCP local con `jammm_capabilities`, `jammm_plan` y `jammm_optimize`.
- Instaladores para Linux x86_64 y Windows x64 con libvips incluido, licencia AGPL-3.0-or-later y documentación para agentes.

## Punto de partida

La primera versión de referencia vive en `reference/node`. Era una CLI de Node.js que usaba Sharp para convertir, redimensionar y comprimir imágenes. Resolvía el problema original de procesar carpetas completas sin depender de herramientas externas como Squoosh, pero mantenía el motor ligado a ese entorno.

La migración a Rust separó el motor de la interfaz de terminal, mantuvo la compatibilidad de formatos e informes y redujo el consumo de memoria en la medición documentada en `docs/motor-rust.md`. La CLI Rust pasó a ser la implementación principal y la versión de Node.js quedó como referencia para comparar comportamiento.

## Hacia dónde vamos

- **2.0.0, aplicación de escritorio:** integrar `jammmoptimizer-core` en Tauri. El motor ya ofrece eventos de progreso, cancelación y estimación, y la distribución, el diagnóstico y las actualizaciones de la CLI están resueltos.
- **Distribución sostenible:** mantener los binarios fuera del historial de Git y publicar cada versión con su código fuente, checksums y avisos de terceros.
