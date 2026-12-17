**Español** · [English](README.en.md)

<a id="readme-top"></a>

[![Contributors][contributors-shield]][contributors-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![Release][release-shield]][release-url]
[![License][license-shield]][license-url]

<br />
<div align="center">
  <a href="https://github.com/guillermo259/jammmoptimizer">
    <img src="JammmOptimizer-minimalista.svg" alt="Logo de JammmOptimizer" width="360">
  </a>

  <h3 align="center">JammmOptimizer</h3>

  <p align="center">
    Comprime carpetas completas de imágenes desde la terminal: WebP, AVIF, JPEG y PNG, con el ahorro medido en bytes reales.
    <br />
    <a href="https://github.com/guillermo259/jammmoptimizer/releases/latest"><strong>Descargar la última versión »</strong></a>
    <br />
    <br />
    <a href="CHANGELOG.md">Changelog</a>
    &middot;
    <a href="https://github.com/guillermo259/jammmoptimizer/issues/new?labels=bug">Reportar un error</a>
    &middot;
    <a href="https://github.com/guillermo259/jammmoptimizer/issues/new?labels=enhancement">Proponer una mejora</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Índice</summary>
  <ol>
    <li><a href="#acerca-del-proyecto">Acerca del proyecto</a>
      <ul><li><a href="#tecnologías">Tecnologías</a></li></ul>
    </li>
    <li><a href="#primeros-pasos">Primeros pasos</a>
      <ul>
        <li><a href="#requisitos">Requisitos</a></li>
        <li><a href="#instalación">Instalación</a></li>
      </ul>
    </li>
    <li><a href="#uso">Uso</a></li>
    <li><a href="#hoja-de-ruta">Hoja de ruta</a></li>
    <li><a href="#contribuir">Contribuir</a></li>
    <li><a href="#licencia">Licencia</a></li>
    <li><a href="#contacto">Contacto</a></li>
    <li><a href="#agradecimientos">Agradecimientos</a></li>
  </ol>
</details>

## Acerca del proyecto

JammmOptimizer convierte y comprime carpetas completas de imágenes con un solo comando. Eliges formato, calidad y tamaños. El programa recorre las subcarpetas, conserva los originales y muestra cuánto ahorró cada archivo.

Procesar un lote grande en un servicio web obliga a subir cada foto y revisarla de una en una. JammmOptimizer trabaja en tu equipo, procesa varias imágenes en paralelo y ofrece salida JSON y un servidor MCP para que un agente de IA pueda usarlo.

### Tecnologías

<p>
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/libvips-8.15-2B7BB9?style=for-the-badge" alt="libvips">
  <img src="https://img.shields.io/badge/MCP-servidor_local-6E56CF?style=for-the-badge" alt="MCP">
  <img src="https://img.shields.io/badge/Node.js-339933?style=for-the-badge&logo=nodedotjs&logoColor=white" alt="Node.js">
</p>

Rust y libvips forman el motor principal. Node.js con Sharp se mantiene como versión de referencia para comparar resultados (requiere Node.js 20.9 o superior).

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

## Primeros pasos

### Requisitos

- **Windows x64.** El instalador incluye los ejecutables y libvips. No necesita WSL, Rust, Node.js ni permisos de administrador.
- **Linux x86_64 con glibc.** El instalador autónomo no necesita `sudo`, Rust, Node.js ni conexión a Internet.
- **Para compilar desde el código:** Rust con edición 2024, Cargo, un compilador de C, Bash, curl, tar y OpenSSL.

### Instalación

**Windows.** Desde la carpeta del repositorio clonado o del ZIP, ejecuta en PowerShell:

```powershell
.\install.ps1
```

Si no hay un paquete local, el script descarga el ZIP de la última release y verifica su SHA-256. Para fijar una versión, usa `.\install.ps1 -Version v1.3.1`. Con una versión explícita, un paquete local de otra versión no se instala: el script lo avisa y descarga la release pedida. Si PowerShell bloquea el script, ejecuta `powershell -ExecutionPolicy Bypass -File .\install.ps1`.

**Linux, opción 1: instalador de la release.** Descarga [instalar-jammm.sh](https://github.com/guillermo259/jammmoptimizer/releases/latest/download/instalar-jammm.sh), abre una terminal en su carpeta y ejecuta:

```bash
bash instalar-jammm.sh
```

**Linux, opción 2: desde el código.** Clona el repositorio y ejecuta desde su raíz:

```bash
git clone https://github.com/guillermo259/jammmoptimizer.git
cd jammmoptimizer
bash install.sh
```

La primera compilación descarga libvips 8.15.3 y necesita conexión a Internet.

Ambas opciones de Linux instalan `jammm`, `jammmoptimizer` e `imgopt` en `~/.local/bin`, con los archivos en `~/.local/opt/JammmOptimizer`. Si `~/.local/bin` no está en tu `PATH`, el instalador lo añade a `~/.bashrc` o `~/.zshrc`. Abre una terminal nueva después de instalar.

Comprueba la instalación con:

```bash
jammm --version
jammm doctor
```

`jammm doctor` carga libvips como lo haría una conversión y revisa el ejecutable, el `PATH` y la instalación, sin modificar nada. Con `--ai` devuelve un único JSON. Termina con código 1 si el motor no se puede cargar.

### Actualizar y desinstalar

```bash
jammm update                 # informa de la última versión, sin instalar nada
jammm update --yes           # descarga el instalador de la release, comprueba su SHA-256 y lo ejecuta
jammm update --version v1.4.0 --force --yes   # versión concreta, también anterior
jammm uninstall              # muestra qué archivos se quitarían
jammm uninstall --yes        # los elimina
```

`update` y `uninstall` solo actúan con `--yes`; sin él muestran lo que harían. `update` necesita `curl`, descarga `SHA256SUMS` y el instalador de la release, y no ejecuta el instalador si la huella no coincide. `uninstall` quita únicamente los archivos y enlaces que crearon los instaladores. Si hay archivos ajenos en la carpeta de instalación, los conserva y los lista. En Linux no toca `~/.bashrc` ni `~/.zshrc`: te indica las líneas del `PATH` que puedes borrar a mano. En Windows, ambos comandos terminan su trabajo cuando se cierra el comando, porque Windows no permite reemplazar un `.exe` en uso.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

## Uso

Entra en la carpeta con tus imágenes y ejecuta:

```bash
cd "$HOME/Fotos del viaje"
jammm webp -q 75 --sizes 480,800
```

El comando genera WebP de calidad 75 con dos anchos máximos, 480 y 800 px. Los resultados quedan en `resultado/optimized/`, y las copias de tus originales en `resultado/originals/`. Si tu máquina está en inglés, esa carpeta se llama `output/` (consulta [Idioma](#idioma)). Tus archivos originales no se modifican.

```text
Fotos del viaje/
├── portada.jpg
├── playa/atardecer.png
└── resultado/
    ├── originals/
    │   ├── portada.jpg
    │   └── playa/atardecer.png
    └── optimized/
        ├── portada-480w.webp
        ├── portada-800w.webp
        └── playa/
            ├── atardecer-480w.webp
            └── atardecer-800w.webp
```

Cada línea del informe muestra la variante, sus dimensiones y el ahorro medido. `reducción 65.8%` compara los bytes del original con los del archivo generado. La calidad no equivale a un porcentaje de pérdida visual. Si pides un tamaño mayor que la imagen original, el informe lo marca como `sin ampliar`.

### Cómo funciona

1. **Escaneo.** Busca imágenes en la carpeta y en sus subcarpetas. Omite los enlaces simbólicos, la carpeta de salida actual y las carpetas `optimized/` y `originals/` de lotes anteriores, que tienen el marcador `.jammmoptimizer-output`.
2. **Planificación.** Calcula cada variante según `--sizes`, corrige la orientación EXIF y nunca amplía una imagen.
3. **Procesamiento.** Convierte varias imágenes a la vez, hasta el número de `-c` (5 por defecto). Las variantes de una misma imagen se generan en secuencia.
4. **Escritura e informe.** Publica los archivos de cada imagen cuando todas sus variantes están listas, y después muestra el resumen.

Si la configuración o los destinos tienen un problema, el programa se detiene antes de escribir. Si falla una sola imagen, el resto del lote continúa. Con `--dry-run` puedes ver los destinos y los tamaños sin crear archivos.

### Opciones principales

```text
jammm [formato] [carpeta] [opciones]
```

| Opción | Función | Por defecto |
|---|---|---|
| `formato` | `webp`, `avif`, `jpg`, `jpeg` o `png` | `webp` |
| `-q`, `--quality` | Calidad del codificador, de 1 a 100. Se ignora en PNG. | `75` |
| `-s`, `--sizes` | Anchos (`480,800`) o escalas (`1x,2x`) | Una versión por imagen |
| `-w`, `--width` | Ancho base para las escalas | Ancho original |
| `-o`, `--output` | Carpeta de resultados | `./resultado` (`./output` en inglés) |
| `-c`, `--concurrency` | Imágenes en paralelo | `5` |
| `--no-keep-originals` | No copia los originales | Se copian |
| `--overwrite` | Reemplaza los archivos de destino | Se protegen |
| `--include-generated` | Procesa también resultados de lotes anteriores | Se excluyen |
| `--report-format` | Informe en `text`, `csv` o `json` | `text` |
| `--dry-run` | Planifica sin escribir archivos | Desactivado |
| `--estimate` | Estima el ahorro con una muestra, sin escribir resultados | Desactivado |
| `--sample` | Imágenes de la muestra para `--estimate`, de 1 a 200 | `5` |
| `--ai` | Salida JSON para agentes, también en errores | Desactivado |

Para la lista completa, ejecuta `jammm --help`.

### Medir y optimizar un lote

Desde la carpeta de fotos puedes comparar el peso de cada variante antes de guardarla. El segundo comando aplica los mismos ajustes.

```bash
jammm webp -q 80 --sizes 480,800 --preset balanced --target-size 150kb --min-quality 50 --estimate --all
jammm webp -q 80 --sizes 480,800 --preset balanced --target-size 150kb --min-quality 50
```

- **Medición.** `--estimate` toma una muestra agrupada por formato, peso y resolución. `--all` mide cada imagen, incluso en lotes de más de 200 archivos. Usa temporales y puede tardar tanto como convertir. Los errores dejan la estimación parcial. Un conflicto de destino se comunica por separado.
- **Compresión.** `--preset fast` prioriza la velocidad, `balanced` ofrece un término medio y `maximum` mantiene el esfuerzo predeterminado. En WebP, JPEG y AVIF, `--target-size` busca una calidad entre `--min-quality` (1 por defecto) y `-q`. Acepta bytes enteros o sufijos KB, MB y GB decimales. Si no alcanza el objetivo, avisa y conserva el candidato más pequeño de los probados.
- **Ahorro.** `--skip-larger` omite variantes que no ahorren bytes. `--min-saving 10` exige un ahorro mínimo del 10 % por variante. Si se omiten todas, se cuenta el peso de la fuente y se deja en su sitio. `--deduplicate` guarda solo el primer nombre por ancho efectivo. Sin esta opción, los nombres repetidos en ancho comparten la codificación.
- **Selección.** Repite `--file ./portada.jpg --file galeria/01.png` o excluye rutas con `--exclude ./borradores`. Usa rutas relativas a la entrada. Para animaciones y archivos multipágina se requiere `--first-frame` y un decodificador compatible. El resultado es estático.
- **Recursos.** `-c auto --memory-limit 512mb` ajusta el paralelismo según los procesadores, el formato y la imagen de mayor resolución. El presupuesto es orientativo. Siempre hay al menos un trabajador.
- **Recuperación.** Pulsa Ctrl+C para cancelar. Repite el comando con `--resume` para completar lo pendiente. Conserva `.jammm-resume/` en la salida. Cada configuración tiene su propio registro. El motor usa una copia temporal por imagen en curso, incluso con `--no-keep-originals`. Si detecta cambios en la fuente, descarta los temporales de esa imagen. Se verifican la configuración, las versiones, las rutas, los tamaños y las fechas de modificación. Si hay discrepancias, elige otro destino. `--resume` es incompatible con `--overwrite` y `--estimate`.
- **Automatización.** `--summary` devuelve totales y errores en JSON. `--jsonl` emite un evento por línea durante la conversión. Úsalo por separado de `--ai` y `--summary`.

### Idioma

Los mensajes salen en español o en inglés según el idioma de tu máquina, sin que tengas que configurar nada. `jammm` mira, en este orden, `JAMMM_LANG`, `LC_ALL`, `LC_MESSAGES` y `LANG`, y en Windows el idioma del usuario. Si el valor empieza por `es` usa español. Con cualquier otro, o sin configuración, usa inglés.

```bash
JAMMM_LANG=en jammm --help   # fuerza inglés
JAMMM_LANG=es jammm --help   # fuerza español
```

Cambian la ayuda, los informes, los errores y la carpeta de resultados predeterminada (`./resultado` o `./output`). No cambian las claves del JSON, el esquema MCP, los encabezados del CSV ni los nombres `optimized/` y `originals/`. Los instaladores siguen la misma regla. Si escribes scripts, indica `-o` y fija `JAMMM_LANG` para obtener siempre el mismo resultado.

### Formatos

| Formato | Entrada | Salida | Notas |
|---|---|---|---|
| WebP | `.webp` | `webp` | Predeterminado. Admite transparencia. |
| AVIF | `.avif` | `avif` | Admite transparencia. |
| JPEG | `.jpg`, `.jpeg` | `jpg`, `jpeg` | MozJPEG, con fondo blanco en las zonas transparentes. |
| PNG | `.png` | `png` | Sin pérdida. Ignora `-q`. |
| TIFF | `.tif`, `.tiff` | Solo entrada | Se convierte al formato que elijas. |

### Agentes de IA y MCP

Para un agente, `jammm --capabilities` describe formatos y opciones en JSON, y `--dry-run --ai` previsualiza un lote sin escribir archivos. El servidor MCP local se configura así:

```json
{
  "mcpServers": {
    "jammmoptimizer": {
      "command": "jammm",
      "args": ["mcp", "--root", "/ruta/a/tus/imagenes"]
    }
  }
}
```

El servidor ofrece `jammm_capabilities`, `jammm_plan`, `jammm_estimate` y `jammm_optimize`. Con `"detail": "summary"` recibes solo el resumen en lotes grandes. `jammm_estimate` calcula el ahorro codificando una muestra, sin escribir nada. `jammm_optimize` envía `notifications/progress` si la petición lleva `_meta.progressToken`, y comprueba la cancelación durante el lote al recibir `notifications/cancelled`. Consulta la [guía de agentes y MCP](docs/agentes.md), la [Skill para Codex](skills/jammmoptimizer/SKILL.md) y las [instrucciones para agentes](AGENTS.md). Hay versión en inglés de cada una: [guía](docs/agents.en.md), [Skill](skills/jammmoptimizer/SKILL.en.md) y [instrucciones](AGENTS.en.md).

### Solución de problemas

| Problema | Solución |
|---|---|
| La terminal no encuentra `jammm` | Abre una terminal nueva y revisa que `~/.local/bin` (Linux) o la carpeta de instalación (Windows) esté en el `PATH`. |
| Error de libvips | Ejecuta `jammm doctor`. Si falta la biblioteca, vuelve a instalar. |
| El destino ya existe | Usa otra carpeta con `-o`, o `--overwrite` si quieres reemplazarlo. |
| Colisión de destinos | Dos archivos como `logo.jpg` y `logo.png` producen el mismo `logo.webp`. Renombra uno o sepáralos en subcarpetas. |
| Se procesan resultados anteriores | Desde la 1.3.0 se omiten las carpetas marcadas. Para incluirlas, usa `--include-generated`. |
| Consumo alto de memoria | Usa `-c 2` o `-c 1`. |
| La carpeta de resultados se llama `output` y no `resultado` (o al revés) | El nombre predeterminado sigue el idioma de la máquina. Indica `-o resultado` o fija `JAMMM_LANG=es`. |
| Los mensajes salen en otro idioma | Define `JAMMM_LANG=es` o `JAMMM_LANG=en`. |

La entrada y la salida deben ser carpetas distintas. El código de salida es `0` si el proceso termina bien y `1` si falla una imagen o se interrumpe el lote.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

## Hoja de ruta

Consulta [CHANGELOG.md](CHANGELOG.md) para el historial completo.

- [x] Marcador para no reprocesar resultados anteriores
- [x] Comando `jammm doctor`
- [x] Releases automatizadas con checksums y prueba en Windows
- [x] Modo resumido en MCP
- [x] Avisos de terceros completos
- [x] `jammm doctor --ai` para agentes
- [x] Comandos `jammm update` y `jammm uninstall`
- [x] Progreso y cancelación en MCP
- [x] Estimación de compresión para agentes (`--estimate`, `jammm_estimate`)
- [x] Interfaz y documentación en español e inglés según el idioma de la máquina
- [x] Estimación individual, perfiles, cancelación en consola y reanudación
- [x] Catálogo y caché de vistas previas del motor
- [ ] Interfaz de escritorio con Tauri

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

## Contribuir

Las contribuciones son bienvenidas.

1. Haz fork del proyecto.
2. Crea una rama desde `develop`: `git checkout -b feat/nombre-del-cambio`.
3. Escribe los commits con el formato `tipo(alcance): descripción`, por ejemplo `fix(cli): corregir ruta en Windows`.
4. Ejecuta `cargo test --workspace --locked` y `cargo clippy --workspace --all-targets -- -D warnings`.
5. Abre un pull request hacia `develop`.

Si cambias opciones o formatos, actualiza también las capacidades, el esquema MCP y la guía de agentes. Al contribuir aceptas que tu aporte se distribuya bajo AGPL-3.0-or-later.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

## Licencia

Copyright (C) 2026 Guillermo Hernandez.

JammmOptimizer se distribuye bajo la [GNU Affero General Public License v3.0 o posterior](LICENSE) (AGPL-3.0-or-later). Puedes usarlo, estudiarlo, modificarlo y redistribuirlo. Si lo distribuyes, o lo modificas y lo ofreces como servicio en red, debes publicar el código fuente correspondiente bajo la misma licencia.

Las licencias de libvips y de las dependencias de Rust están en [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

## Contacto

Guillermo Hernandez · [@guillermo259](https://github.com/guillermo259)

Enlace del proyecto: [github.com/guillermo259/jammmoptimizer](https://github.com/guillermo259/jammmoptimizer)

Para preguntas o errores, abre un [issue](https://github.com/guillermo259/jammmoptimizer/issues).

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

## Agradecimientos

* [libvips](https://www.libvips.org), el motor de procesamiento de imágenes
* [clap](https://github.com/clap-rs/clap) y [rayon](https://github.com/rayon-rs/rayon), crates de Rust que usa el proyecto
* [Sharp](https://sharp.pixelplumbing.com), usado por la versión de referencia en Node.js
* [Shields.io](https://shields.io), para los badges

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

<!-- MARKDOWN LINKS & IMAGES -->
[contributors-shield]: https://img.shields.io/github/contributors/guillermo259/jammmoptimizer.svg?style=for-the-badge
[contributors-url]: https://github.com/guillermo259/jammmoptimizer/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/guillermo259/jammmoptimizer.svg?style=for-the-badge
[forks-url]: https://github.com/guillermo259/jammmoptimizer/network/members
[stars-shield]: https://img.shields.io/github/stars/guillermo259/jammmoptimizer.svg?style=for-the-badge
[stars-url]: https://github.com/guillermo259/jammmoptimizer/stargazers
[issues-shield]: https://img.shields.io/github/issues/guillermo259/jammmoptimizer.svg?style=for-the-badge
[issues-url]: https://github.com/guillermo259/jammmoptimizer/issues
[release-shield]: https://img.shields.io/github/v/release/guillermo259/jammmoptimizer?style=for-the-badge
[release-url]: https://github.com/guillermo259/jammmoptimizer/releases/latest
[license-shield]: https://img.shields.io/github/license/guillermo259/jammmoptimizer.svg?style=for-the-badge
[license-url]: https://github.com/guillermo259/jammmoptimizer/blob/main/LICENSE
