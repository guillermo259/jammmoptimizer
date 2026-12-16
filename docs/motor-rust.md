# Motor de JammmOptimizer

[English](engine.en.md)

El paquete [jammmoptimizer-core](../crates/core/src/lib.rs) acepta opciones, procesa imágenes y devuelve resultados. La [CLI](../crates/cli/src/lib.rs) se ocupa de Clap, el formato del informe y el código de salida. El motor se puede importar en una aplicación Rust sin incluir la CLI.

## Integración con una aplicación de escritorio

Añade `jammmoptimizer-core` como dependencia local de la aplicación apuntando a `crates/core`. El siguiente ejemplo ilustra el cuerpo de una tarea ejecutada fuera del hilo de la interfaz.

```rust
use jammmoptimizer_core::{optimize, Options, Progress, Report};

fn ejecutar(
    opciones: Options,
    emitir: impl FnMut(Progress<'_>) + Send,
) -> Result<Report, String> {
    optimize(opciones, emitir).map_err(|e| format!("{e:#}"))
}
```

La llamada es bloqueante. En Tauri conviene iniciarla en una tarea de trabajo y enviar cada evento al frontend desde la función de progreso. El evento toma prestados los datos durante la llamada. Para encolarlos después, serializa el evento a un valor propio dentro de la función. El motor no necesita iniciar procesos externos. Distribuye la biblioteca nativa junto a la aplicación o configura su ubicación antes de iniciar el proceso.

### Opciones

El frontend puede enviar un objeto JSON que Serde deserializa como `Options`. Elige rutas absolutas en la interfaz para que la salida no dependa del directorio de trabajo de la aplicación.

```json
{
  "input": "/datos/fotos",
  "output": "/datos/exportacion",
  "format": "webp",
  "quality": 75,
  "width": 480,
  "sizes": "1x,2x",
  "concurrency": 3,
  "keepOriginals": true,
  "overwrite": false,
  "includeGenerated": false
}
```

Los campos omitidos adoptan los [valores predeterminados](../crates/core/src/options.rs). La carpeta de resultados predeterminada sigue el idioma activo: `./resultado` en español y `./output` en inglés. La entrada es obligatoria. `Options::validate()` valida y normaliza las variantes sin leer archivos. La CLI también delega esa validación al motor. Para PNG, `effective_quality()` devuelve `None`.

### Idioma

Los errores del motor son texto para personas y salen en español o en inglés. El idioma se decide una vez por proceso con `jammmoptimizer_core::lang()`: primero `JAMMM_LANG` (`es` o `en`), luego la primera variable no vacía entre `LC_ALL`, `LC_MESSAGES` y `LANG`, después el idioma del usuario en Windows y, si nada aplica, inglés. Una aplicación que incrusta el motor puede fijar el idioma antes de la primera llamada definiendo `JAMMM_LANG` en el proceso. Los textos nuevos usan `msg!("español", "english")` o `tr("español", "english")`. Las claves de `Options`, `Report` y `Progress` no se traducen.

### Progreso y errores

| Evento | Datos | Uso |
|---|---|---|
| `started` | `total` | Mostrar cuántas fuentes se descubrieron |
| `image` | `completed`, `total`, `result` | Actualizar el progreso y mostrar variantes o un error |
| `finished` | `summary` | Presentar tamaños, recuentos y ahorro total |

`preview_with`, `estimate_with` y `optimize_with` aceptan un `AtomicBool` compartido. La cancelación es cooperativa durante el escaneo, la planificación y entre codificaciones. Las llamadas nativas en curso terminan primero. Una cancelación antes de procesar puede devolver un error. Durante el procesamiento revisa `summary.cancelled` y `summary.skipped`. Activa `options.summary_only` para conservar solo las filas fallidas del plan y la conversión.

### Catálogo y vistas previas

Ejecuta `catalog(options, &cancel, receive)` fuera del hilo de interfaz. Cada `Source` incluye ruta relativa, peso y metadatos o un error. Pasa las rutas seleccionadas a `options.files` para evitar nuevos escaneos. El motor guarda hasta 8192 cabeceras por ruta, tamaño y fecha de modificación. `estimate_with(options, None, &cancel)` mide todos los archivos seleccionados. Mantén separada la estimación global de las mediciones de cada tarjeta.

Crea un `ThumbnailCache::new(presupuesto_en_bytes)` por sesión. `preview(path, &options, width, view, &cancel)` devuelve un PNG temporal. `View::Original` y `View::Compressed` trabajan al tamaño de la tarjeta. `View::Variant(ancho)` codifica la variante real antes de reducirla para mostrarla. Lee el archivo antes de que se expulse o se cierre la caché. Prioriza las tarjetas visibles y cancela solicitudes obsoletas desde el cliente. `options.resume` verifica los archivos ya guardados con un registro por fuente y configuración en `.jammm-resume/`. La conversión lee una copia temporal estable y verifica la identidad de la fuente antes de guardar. La reanudación usa metadatos del sistema de archivos y ajustes. Si cambia el contenido y se conservan todos los metadatos verificados, el cambio puede pasar inadvertido.

Los eventos se entregan en serie. El orden de finalización depende del tiempo que tarde cada imagen. El [informe](../crates/core/src/model.rs) conserva los resultados ordenados por ruta, las opciones, los tamaños normalizados y el resumen. Las rutas conflictivas y los errores de configuración devuelven `Err` y pueden terminar el lote antes de `finished`. Un archivo corrupto produce un resultado con `error` y el resto continúa. Revisa `summary.failed` incluso si la función devolvió `Ok`.

Las dimensiones se leen con la orientación EXIF aplicada al cálculo del ancho. [libvips thumbnail](https://www.libvips.org/API/current/ctor.Image.thumbnail.html) orienta y redimensiona durante la conversión. Para JPEG se usa fondo blanco y [opciones de MozJPEG](https://www.libvips.org/API/current/method.Image.jpegsave.html). El motor prepara archivos temporales en cada directorio de destino y espera a que todas las variantes de la fuente estén codificadas antes de publicarlas. La publicación es individual por archivo.

## Verificación y referencia

```bash
cargo test --workspace --locked
cargo clippy --workspace --all-targets -- -D warnings
```

Para ejecutar también las pruebas históricas de integración contra Rust, compila en modo release e instala las dependencias de referencia una sola vez. Ejecuta desde la raíz del repositorio.

```bash
npm ci --prefix reference/node
JAMMM_TEST_BIN="$PWD/target/release/jammmoptimizer" node --test reference/node/tests/integration.test.js
```

### Medición local de la migración

Se usaron doce copias de un JPEG sintético de 2000 × 1440 píxeles. Cada versión se ejecutó tres veces con `-f webp -q 75 -w 1200 -c 5 --no-keep-originals`, siempre con una carpeta de salida nueva. Se midió el pico de memoria residente del proceso con `/usr/bin/time -f '%M'` en Linux. El ejecutable Rust estaba compilado en modo release.

| Versión | Picos en KiB | Mediana en MiB |
|---|---|---:|
| Node.js y Sharp | 156004, 152900, 155408 | 151,8 |
| Rust y libvips | 116184, 113032, 110304 | 110,4 |

La reducción de la mediana fue del 27,3 %. Los doce archivos de salida de la primera ejecución de cada versión coincidieron byte por byte. Esta medición solo caracteriza ese lote, esos ajustes y ese equipo.
