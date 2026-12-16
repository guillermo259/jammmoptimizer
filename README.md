<p align="center">
  <img src="JammmOptimizer-minimalista.svg" alt="JammmOptimizer" width="420">
</p>

Comprime una carpeta completa de imágenes desde la terminal. Elige un formato, una calidad y los tamaños que necesitas. JammmOptimizer procesa las subcarpetas de tu equipo, conserva los originales y muestra el ahorro de cada imagen.

## Instalación

Los instaladores incluyen la biblioteca de procesamiento de imágenes, así que no necesitas instalar nada más. Ninguno pide permisos de administrador.

### Windows x64

Abre PowerShell en la carpeta del proyecto después de clonarlo y ejecuta el instalador. Si no encuentra un paquete local, descarga el ZIP y su huella SHA-256 de la última release. Usa `-Version` para fijar una versión concreta.

```powershell
.\install.ps1
```

También puedes descargar el [paquete de Windows](https://github.com/guillermo259/jammmoptimizer/releases/latest/download/JammmOptimizer-windows-x64.zip), descomprimirlo y abrir PowerShell en la carpeta extraída. El ZIP incluye `install.ps1`. Para fijar una versión, usa `.\install.ps1 -Version v1.3.0`.

Si PowerShell bloquea el script, ejecuta `powershell -ExecutionPolicy Bypass -File .\install.ps1`.

El instalador incluye los ejecutables y libvips. Instala en `%LOCALAPPDATA%\Programs\JammmOptimizer` y añade esa carpeta al PATH de tu usuario y de la sesión actual. Funciona sin WSL, Rust, Node.js ni permisos de administrador. Cierra los procesos de JammmOptimizer antes de actualizar.

```powershell
cd "$HOME\Pictures"
jammm webp -q 75 --sizes "480,800"
```

Si tu equipo impide ejecutar scripts de PowerShell, puedes usar directamente `.\jammm.exe --help` desde el ZIP descomprimido. Mantén `libvips-42.dll` junto al ejecutable. El flujo de publicación comprueba la instalación y una conversión en un equipo Windows antes de crear cada release.

### Linux x86_64

Requiere Linux x86_64 con glibc. Elige una de estas dos opciones. Ambas instalan los mismos archivos.

**Opción 1: instalador autónomo.** Descarga [instalar-jammm.sh](https://github.com/guillermo259/jammmoptimizer/releases/latest/download/instalar-jammm.sh), guárdalo en una carpeta, abre una terminal en esa carpeta y ejecuta:

```bash
bash instalar-jammm.sh
```

No necesita conexión a Internet, `sudo`, Rust ni Node.js. Puedes borrar el archivo al terminar. También está disponible en cada [release](https://github.com/guillermo259/jammmoptimizer/releases).

**Opción 2: código fuente o paquete descomprimido.** Si clonaste el repositorio, ejecuta este comando desde su raíz:

```bash
bash install.sh
```

Si descomprimiste [JammmOptimizer-linux-x86_64.tar.gz](https://github.com/guillermo259/jammmoptimizer/releases/latest/download/JammmOptimizer-linux-x86_64.tar.gz), ejecuta el mismo comando dentro de la carpeta `JammmOptimizer`. Desde el código fuente, el instalador compila con Cargo. La primera compilación descarga libvips 8.15.3, así que necesita conexión a Internet.

Ambas opciones instalan:

- Los comandos `jammm`, `jammmoptimizer` e `imgopt` en `~/.local/bin`, como enlaces a `~/.local/opt/JammmOptimizer`.
- Si `~/.local/bin` no está en tu `PATH`, el instalador añade la línea necesaria a `~/.bashrc` o `~/.zshrc`. Abre una terminal nueva después de instalar.

Para comprobar la instalación, ejecuta `jammm --version` y después `jammm doctor`. El diagnóstico revisa el ejecutable, la biblioteca libvips, el comando en `PATH` y la instalación de usuario. No modifica archivos. Para actualizar, vuelve a ejecutar el instalador de la versión nueva. Para desinstalar, borra `~/.local/opt/JammmOptimizer` y los tres enlaces de `~/.local/bin`.

## Cómo funciona

Cada ejecución de `jammm` sigue cuatro pasos:

1. **Escaneo.** Busca imágenes en la carpeta indicada y en todas sus subcarpetas, en los formatos de la tabla de [Formatos compatibles](#formatos-compatibles). Omite los enlaces simbólicos, la carpeta de salida de la ejecución actual y las carpetas de resultados de lotes anteriores marcadas por JammmOptimizer.
2. **Planificación.** Calcula las versiones de cada imagen según `--sizes`. Sin esa opción, genera una sola versión. Corrige la orientación EXIF antes de calcular los tamaños. Si un tamaño supera el ancho original, guarda la imagen al ancho original y lo indica como `sin ampliar`.
3. **Procesamiento.** Convierte varias imágenes a la vez, hasta el número indicado con `-c` (5 por defecto). Las versiones de una misma imagen se generan en secuencia.
4. **Escritura e informe.** Guarda las copias en `originals/` y las versiones nuevas en `optimized/`, con la misma estructura de subcarpetas que la entrada. Después muestra el informe. El ahorro se calcula con los bytes del original y del archivo generado.

Si los destinos o la configuración tienen un problema, JammmOptimizer se detiene antes de escribir. Si falla una sola imagen durante el proceso, el resto del lote continúa. Para ver qué haría sin escribir archivos, añade `--dry-run`.

## Primer lote

Entra en la carpeta que contiene tus imágenes. Sustituye la ruta del ejemplo por la tuya.

```bash
cd "$HOME/Fotos del viaje"
jammm webp -q 75 --sizes 480,800
```

El comando convierte cada imagen a WebP con calidad 75 y genera dos versiones de hasta 480 y 800 píxeles de ancho. Encontrarás los archivos listos para usar en **`resultado/optimized/`**, dentro de la carpeta actual.

```text
Fotos del viaje/
├── portada.jpg
├── playa/
│   └── atardecer.png
└── resultado/
    ├── originals/
    │   ├── portada.jpg
    │   └── playa/
    │       └── atardecer.png
    └── optimized/
        ├── portada-480w.webp
        ├── portada-800w.webp
        └── playa/
            ├── atardecer-480w.webp
            └── atardecer-800w.webp
```

**Tus fotos de origen quedan intactas.** La carpeta `originals/` contiene copias adicionales con sus metadatos. Puedes omitirlas con `--no-keep-originals`. JammmOptimizer excluye la carpeta de salida del escaneo y escribe en ella un marcador `.jammmoptimizer-output` para que los lotes siguientes no vuelvan a procesar sus resultados. Si necesitas incluir esas carpetas, usa `--include-generated`.

Si solo quieres comprimir en WebP con calidad 75 y conservar el tamaño original, basta con ejecutar `jammm`. Para ver todas las opciones, usa `jammm --help`.

### Cómo leer el resultado

Verás una línea por cada versión generada. Esta es una posible salida para una de las versiones del ejemplo.

```text
✅ [1/2] portada.jpg → optimized/portada-800w.webp | WEBP calidad 75 | 800×450 | 2.40 MB (2400000 B) → 820.00 KB (820000 B) | reducción 65.8%
```

**Calidad 75** es el ajuste del codificador. **Reducción 65,8 %** es el ahorro real de espacio que se obtuvo al comparar los bytes del original y del archivo generado. La calidad no representa un porcentaje de pérdida visual. Si el archivo pesa más, la terminal muestra el aumento.

El resumen cuenta una sola vez cada original procesado correctamente y suma todas sus versiones optimizadas. Excluye las copias de respaldo y los archivos fallidos. Si generas tres tamaños de una foto, los tres juntos pueden ocupar más que el original aunque cada uno sea más pequeño.

## Agentes de IA y MCP

Para conocer las opciones y previsualizar los destinos sin modificar archivos, ejecuta los dos primeros comandos. El tercero realiza la compresión y devuelve el resultado en JSON.

```bash
jammm --capabilities
jammm webp ./fotos -o ./web --sizes 480,800 --dry-run --ai
jammm webp ./fotos -o ./web --sizes 480,800 --ai
```

Para conectar un cliente MCP, configura el comando `jammm` con los argumentos `mcp --root /ruta/a/tus/imagenes`. El servidor local ofrece las herramientas `jammm_capabilities`, `jammm_plan` y `jammm_optimize`. En `jammm_plan` y `jammm_optimize`, usa `"detail":"summary"` para omitir la lista de imágenes y recibir solo el resumen. El argumento `includeGenerated` permite incluir resultados de lotes anteriores; por defecto se excluyen.

Consulta la [guía de agentes y configuración MCP](docs/agentes.md), la [Skill para Codex](skills/jammmoptimizer/SKILL.md) y las [instrucciones para agentes](AGENTS.md).

## Ejemplos

Estos comandos trabajan en la carpeta donde estás. También puedes pasar una ruta después del formato para procesar otra carpeta.

```bash
jammm webp "$HOME/Fotos" -o "$HOME/Fotos optimizadas"
```

Si comparas configuraciones distintas, usa una salida diferente para cada lote. Así evitas sobrescribir los resultados o volver a procesarlos.

### Preparar fotos para una web

Convierte a WebP, limita el ancho a 1200 píxeles y omite las copias de respaldo.

```bash
jammm webp -o "$HOME/Web" -q 75 -w 1200 --no-keep-originals
```

### Comparar dos formatos

Ejecuta el mismo lote dos veces. Compara el tamaño de los archivos y abre algunas fotos de cada carpeta para decidir qué calidad te conviene.

```bash
jammm webp -o "$HOME/WebP-75" -q 75 --no-keep-originals
jammm avif -o "$HOME/AVIF-60" -q 60 --no-keep-originals
```

### Generar varios tamaños por imagen

Para obtener anchos fijos, separa los valores con comas.

```bash
jammm webp -o "$HOME/Adaptables" --sizes 480,800,1200
```

Para generar versiones a escala, elige un ancho base con `-w`.

```bash
jammm webp -o "$HOME/App" -w 360 --sizes 1x,2x,3x
```

| Configuración | Archivos generados a partir de `foto.jpg` | Anchos solicitados |
|---|---|---|
| `--sizes 480,800,1200` | `foto-480w.webp`, `foto-800w.webp`, `foto-1200w.webp` | 480, 800 y 1200 px |
| `-w 360 --sizes 1x,2x,3x` | `foto@1x.webp`, `foto@2x.webp`, `foto@3x.webp` | 360, 720 y 1080 px |
| `--sizes 0.5x,1x` | `foto@0.5x.webp`, `foto@1x.webp` | La mitad del ancho original y el ancho completo |

JammmOptimizer corrige la orientación según EXIF antes de calcular los tamaños, mantiene las proporciones y **nunca amplía** una imagen. Si pides 1200 px para una foto de 800 px, el nombre conserva el sufijo `-1200w` y el informe muestra los 800 px reales con la indicación `sin ampliar`.

### Guardar un informe en CSV o JSON

Elige CSV para abrir los resultados en una hoja de cálculo o JSON para utilizarlos en otro programa.

```bash
jammm webp -o "$HOME/Lote-CSV" --report-format csv > "$HOME/informe.csv"
jammm webp -o "$HOME/Lote-JSON" --report-format json > "$HOME/informe.json"
```

El símbolo `>` guarda el informe en el archivo indicado y reemplaza su contenido si ya existe. El progreso y los errores siguen visibles en la terminal. CSV contiene una fila por versión y registra los fallos. JSON incluye la configuración, los resultados y el resumen. Un valor negativo de `reductionPercent` indica que el archivo creció.

## Formatos compatibles

| Formato | Extensiones de entrada | Formato después de `jammm` | Detalle de la salida |
|---|---|---|---|
| WebP | `.webp` | `webp` | Predeterminado. Admite transparencia. |
| AVIF | `.avif` | `avif` | Admite transparencia. |
| JPEG | `.jpg`, `.jpeg` | `jpg` o `jpeg` | Genera `.jpg` con MozJPEG y fondo blanco en las zonas transparentes. |
| PNG | `.png` | `png` | Compresión sin pérdida. Ignora `-q`. |
| TIFF | `.tif`, `.tiff` | Solo entrada | Se convierte al formato que elijas. |

Se reconocen extensiones en mayúsculas y minúsculas. Cada ejecución aplica el mismo formato al lote completo. Las imágenes optimizadas se guardan sin los metadatos EXIF personales. Para archivos compatibles con varias páginas o fotogramas, se procesa solo el primero.

## Opciones

```text
jammm [formato] [carpeta] [opciones]
```

| Opción | Función | Valor predeterminado |
|---|---|---|
| `-o`, `--output` | Carpeta de resultados | `./resultado` en la carpeta actual de la terminal |
| `formato` | `webp`, `avif`, `jpg`, `jpeg` o `png` | `webp` |
| `carpeta` | Directorio de entrada | Carpeta actual |
| `-q`, `--quality` | Calidad del codificador, entero de 1 a 100 | `75` |
| `-w`, `--width` | Ancho en píxeles o base para las escalas | Ancho original orientado |
| `-s`, `--sizes` | Lista de anchos o escalas separados por comas | Una versión por imagen |
| `-c`, `--concurrency` | Máximo de imágenes en paralelo, entero positivo | `5` |
| `--no-keep-originals` | Omite la copia en `originals/` | Se copian los originales |
| `--include-generated` | Incluye carpetas marcadas como resultados de lotes anteriores | Se excluyen |
| `--overwrite` | Reemplaza los archivos de destino previstos, incluidas las copias | Se protegen los archivos existentes |
| `--report-format` | Informe en `text`, `csv` o `json` | `text` |
| `--ai` | Devuelve un objeto JSON, incluso ante errores de procesamiento | Desactivado |
| `--capabilities` | Describe formatos y opciones en JSON | Desactivado |
| `--dry-run` | Planifica tamaños y destinos sin crear archivos | Desactivado |
| `--quiet` | Oculta progreso y resumen en texto | Desactivado |
| `-h`, `--help` | Muestra la ayuda | — |
| `-V`, `--version` | Muestra la versión | — |

Los comandos anteriores siguen disponibles con su sintaxis habitual. Por ejemplo, `jammmoptimizer ./fotos -f webp -q 75` e `imgopt ./fotos -f webp -q 75` equivalen a `jammm webp ./fotos -q 75`.

## Problemas frecuentes

| Qué sucede | Cómo resolverlo |
|---|---|
| La terminal no encuentra `jammm` | Abre una terminal nueva. Si sigue ocurriendo, ejecuta `~/.local/bin/jammm --help` y revisa que `~/.local/bin` esté en tu `PATH`. |
| Aparece un error de libvips | Comprueba que `libvips-cpp.so.42` esté junto al ejecutable. Si compilaste desde el código fuente, vuelve a ejecutar el script de instalación en la raíz del proyecto. |
| El destino ya existe | Elige otra carpeta con `-o` para conservar ambos lotes. Usa `--overwrite` solo si quieres reemplazar los resultados anteriores. |
| Aparece una colisión de destinos | `logo.jpg` y `logo.png` en la misma carpeta producirían `logo.webp`. Renombra uno o sepáralos en subcarpetas. La colisión detiene el lote incluso con `--overwrite`. |
| No se procesa ninguna imagen | Comprueba que la entrada sea una carpeta con formatos compatibles. El programa omite los enlaces simbólicos y excluye la carpeta de salida si está dentro de la entrada. |
| El equipo consume mucha memoria | Prueba con `-c 2` o `-c 1`. Cada tarea procesa los tamaños de una misma imagen en secuencia. La opción controla el paralelismo, sin fijar un límite de RAM. |
| Una imagen falla | Revisa la ruta y el mensaje de error. El resto del lote continúa. Para repetirlo, elige otra salida o usa `--overwrite`. |
| El instalador dice que ya existe otro programa en `~/.local/bin` | El instalador no reemplaza archivos que no son suyos. Renombra o borra ese archivo y vuelve a ejecutar el instalador. |
| PowerShell bloquea `install.ps1` | Ejecuta `powershell -ExecutionPolicy Bypass -File .\install.ps1`, o usa `.\jammm.exe` desde la carpeta extraída. |
| El lote procesa resultados de una ejecución anterior | Desde la versión 1.3.0 se omiten las carpetas con el marcador `.jammmoptimizer-output`. Si quieres reprocesarlas, usa `--include-generated`. |

La entrada y la salida deben ser carpetas distintas. Los errores de configuración y los conflictos de destino se detectan antes de escribir. Para automatizaciones, el código de salida es `0` si el proceso termina correctamente y `1` si falla una imagen o se interrumpe el lote por un error.

## Desarrollo

Para compilar desde Linux, necesitas Rust con soporte para la edición 2024, Cargo, un compilador de C, Bash, curl, tar y OpenSSL. Desde la raíz del proyecto, `bash install.sh` prepara libvips 8.15.3, compila los ejecutables y los instala para tu usuario. La primera compilación requiere conexión a Internet.

Para generar el paquete Windows desde Linux con el destino Rust `x86_64-pc-windows-gnu`, MinGW-w64 y `zip`, usa `bash scripts/package-windows.sh`. El script comprueba la huella SHA-512 de la distribución de libvips y genera el ZIP y su archivo SHA-256 en `packages/`. Si ya compilaste los ejecutables en `target/x86_64-pc-windows-gnu/release/`, usa `--from-build`.

Los paquetes generados no se versionan. Al hacer push de una etiqueta `v*`, el workflow `.github/workflows/release.yml` ejecuta las pruebas, prueba la instalación en Linux y Windows y publica en GitHub Releases el ZIP, el `.tar.gz`, `instalar-jammm.sh`, `install.ps1`, `LICENSE`, `THIRD_PARTY_NOTICES.md` y `SHA256SUMS`.

Cuando cambien las dependencias, regenera `THIRD_PARTY_NOTICES.md` con `python3 scripts/third-party-notices.py`. Los textos de las bibliotecas de libvips se conservan en `third_party/libvips-licenses/`.

Para compilar y generar el instalador sin instalar nada en tu cuenta, ejecuta `bash scripts/package-linux.sh`. Los archivos generados son `target/instalar-jammm.sh` y `target/JammmOptimizer-linux-x86_64.tar.gz`. Puedes usar `./target/release/jammm --help` directamente. Si ejecutas `cargo clean`, vuelve a preparar la biblioteca con `bash scripts/libvips-linux.sh`. La variable `JAMMM_LIBVIPS` permite indicar la ruta absoluta a otra biblioteca compatible.

Desde la raíz del proyecto, ejecuta `cargo test --workspace --locked` para correr las pruebas. La [guía del motor Rust](docs/motor-rust.md) explica la integración futura con Tauri y la comparación con la [versión de referencia en Node.js](reference/node).

Los accesos opcionales `npm start -- ./fotos` y `node ./bin/imgopt.js ./fotos` utilizan el ejecutable Rust de `target/release`. El historial y la hoja de ruta están en [CHANGELOG.md](CHANGELOG.md).

## Licencia

Copyright (C) 2026 Guillermo Hernandez.

JammmOptimizer se distribuye bajo la [GNU Affero General Public License v3.0 o posterior](LICENSE) (AGPL-3.0-or-later). Puedes usar, estudiar, modificar y redistribuir el programa.

- Si distribuyes el programa o una versión modificada, debes entregar su código fuente bajo la misma licencia.
- Si modificas el programa y lo ofreces como servicio accesible por red, también debes ofrecer el código fuente de tu versión modificada.

Las bibliotecas incluidas en los paquetes, como libvips, mantienen sus propias licencias. `THIRD_PARTY_NOTICES.md` reúne sus avisos y textos, junto con los de las dependencias de Rust. `libvips-LICENSES.md` conserva el listado original de upstream.
