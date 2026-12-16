# Changelog y hoja de ruta

Este archivo resume de dónde viene JammmOptimizer, qué incluye cada versión y hacia dónde va. Las fechas usan el formato `AAAA-MM-DD`.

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

- **MCP para lotes grandes:** progreso durante la compresión, cancelación de operaciones y pruebas adicionales sin cambiar el comportamiento de los clientes actuales.
- **Mantenimiento sencillo:** `jammm uninstall` y después `jammm update`, con verificación de las descargas y sin borrar archivos ajenos.
- **Aplicación de escritorio:** integrar `jammmoptimizer-core` en Tauri cuando la distribución, el diagnóstico y las actualizaciones de la CLI estén consolidados.
- **Distribución sostenible:** mantener los binarios fuera del historial de Git y publicar cada versión con su código fuente, checksums y avisos de terceros.
