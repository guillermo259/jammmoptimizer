//! Única frontera con la ABI C de libvips 8.15+. Las imágenes nunca cruzan hilos.
use crate::{Format, i18n::tr, msg};
use anyhow::{Context, Result, bail, ensure};
use libloading::Library;
use std::{
    env,
    ffi::{CStr, CString, c_char, c_int, c_void},
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
    ptr,
    sync::OnceLock,
};

type Raw = *mut c_void;
type Str = *const c_char;
const END: Str = ptr::null();

// La biblioteca se conserva durante toda la vida del proceso, incluidos los hilos de libvips.
macro_rules! api {
    ($($name:ident: fn($($args:tt)*) -> $ret:ty),+ $(,)?) => {
        struct Api {
            $($name: unsafe extern "C" fn($($args)*) -> $ret,)+
            _library:Library,
        }
        impl Api {
            fn bind(lib:Library)->Result<Self> {
                // SAFETY: firmas de las funciones públicas de libvips y GObject.
                unsafe { Ok(Self {
                    $($name:*lib.get(stringify!($name).as_bytes())?,)+
                    _library:lib,
                }) }
            }
        }
    }
}
api! {
    vips_init: fn(Str)->c_int,
    vips_version: fn(c_int)->c_int,
    vips_cache_set_max: fn(c_int)->(),
    vips_concurrency_set: fn(c_int)->(),
    vips_error_buffer_copy: fn()->*mut c_char,
    g_free: fn(Raw)->(),
    g_object_unref: fn(Raw)->(),
    vips_image_new_from_file: fn(Str,...)->Raw,
    vips_image_get_n_pages: fn(Raw)->c_int,
    vips_image_get_width: fn(Raw)->c_int,
    vips_image_get_height: fn(Raw)->c_int,
    vips_image_get_orientation_swap: fn(Raw)->c_int,
    vips_image_hasalpha: fn(Raw)->c_int,
    vips_thumbnail: fn(Str,*mut Raw,c_int,...)->c_int,
    vips_array_double_new: fn(*const f64,c_int)->Raw,
    vips_area_unref: fn(Raw)->(),
    vips_flatten: fn(Raw,*mut Raw,...)->c_int,
    vips_image_write_to_file: fn(Raw,Str,...)->c_int,
}

fn library() -> Result<Library> {
    let mut candidates: Vec<std::path::PathBuf> = vec![];
    if let Some(file) = env::var_os("JAMMM_LIBVIPS") {
        candidates.push(file.into());
    } else {
        let exe = env::current_exe()?;
        let dir = exe.parent().context(tr(
            "Ejecutable sin directorio",
            "Executable without a directory",
        ))?;
        #[cfg(target_os = "linux")]
        {
            candidates.push(dir.join("libvips-cpp.so.42"));
            if dir.ends_with("deps") {
                candidates.push(dir.parent().unwrap().join("libvips-cpp.so.42"));
            }
            candidates.push("libvips.so.42".into());
        }
        #[cfg(target_os = "macos")]
        candidates.extend([
            dir.join("libvips.42.dylib"),
            "libvips.42.dylib".into(),
            "/opt/homebrew/lib/libvips.42.dylib".into(),
        ]);
        #[cfg(windows)]
        candidates.push(dir.join("libvips-42.dll"));
    }
    let mut reasons = vec![];
    for file in candidates {
        // SAFETY: solo se carga la biblioteca instalada, o la ruta configurada por el usuario.
        match unsafe { Library::new(&file) } {
            Ok(lib) => return Ok(lib),
            Err(e) => reasons.push(e.to_string()),
        }
    }
    bail!(msg!(
        "Instala libvips o configura JAMMM_LIBVIPS. {}",
        "Install libvips or set JAMMM_LIBVIPS. {}",
        reasons.join(" / ")
    ))
}

fn initialize() -> Result<Api> {
    let api = Api::bind(library()?)?;
    // SAFETY: inicialización única antes de lanzar tareas, nombre estático terminado en NUL.
    unsafe {
        ensure!(
            (api.vips_init)(c"jammmoptimizer".as_ptr()) == 0,
            msg!("No se pudo iniciar libvips", "Could not start libvips")
        );
        ensure!(
            (api.vips_version)(0) == 8 && (api.vips_version)(1) >= 15,
            msg!(
                "Se requiere libvips 8.15 o posterior de la serie 8",
                "libvips 8.15 or later in the 8 series is required"
            )
        );
        // Rayon administra las imágenes en paralelo. Evitar retener operaciones de lotes previos.
        (api.vips_concurrency_set)(1);
        (api.vips_cache_set_max)(0);
    }
    Ok(api)
}

pub fn init() -> Result<()> {
    api().map(|_| ())
}
/// Versión de la biblioteca realmente cargada, con el mismo método de búsqueda que el motor.
pub fn version() -> Result<String> {
    let a = api()?;
    // SAFETY: vips_version solo devuelve números de versión, sin efectos secundarios.
    let (major, minor, micro) = unsafe {
        (
            (a.vips_version)(0),
            (a.vips_version)(1),
            (a.vips_version)(2),
        )
    };
    Ok(format!("{major}.{minor}.{micro}"))
}

fn api() -> Result<&'static Api> {
    static API: OnceLock<Result<Api, String>> = OnceLock::new();
    API.get_or_init(|| initialize().map_err(|e| e.to_string()))
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

impl Api {
    fn error(&self) -> anyhow::Error {
        // SAFETY: libvips devuelve una copia propia que se libera con g_free.
        unsafe {
            let p = (self.vips_error_buffer_copy)();
            if !p.is_null() {
                let msg = CStr::from_ptr(p).to_string_lossy().trim().to_owned();
                (self.g_free)(p.cast());
                if !msg.is_empty() {
                    return anyhow::anyhow!("{msg}");
                }
            }
        }
        anyhow::anyhow!(tr(
            "Error al leer o codificar la imagen",
            "Error reading or encoding the image"
        ))
    }
    fn image(&self, raw: Raw) -> Result<Image<'_>> {
        if raw.is_null() {
            return Err(self.error());
        }
        Ok(Image { api: self, raw })
    }
}

struct Image<'a> {
    api: &'a Api,
    raw: Raw,
}
impl Drop for Image<'_> {
    fn drop(&mut self) {
        // SAFETY: cada Image posee exactamente una referencia no nula.
        unsafe { (self.api.g_object_unref)(self.raw) }
    }
}

fn filename(path: &Path) -> Result<CString> {
    Ok(CString::new(path.to_str().context(tr(
        "Ruta sin codificación UTF-8",
        "Path is not valid UTF-8",
    ))?)?)
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub width: u32,
    pub height: u32,
    pub format: &'static str,
    pub alpha: bool,
    pub pages: u32,
    pub sequence: bool,
    pub orientation_swapped: bool,
}

// APNG can be exposed as a single frame by the PNG loader. acTL precedes IDAT.
fn png_frames(mut file: File) -> Result<u32> {
    file.seek(SeekFrom::Start(8))?;
    let mut chunk = [0; 8];
    while file.read_exact(&mut chunk).is_ok() {
        match &chunk[4..] {
            b"IDAT" | b"IEND" => break,
            b"acTL" => {
                let mut count = [0; 4];
                file.read_exact(&mut count)?;
                return Ok(u32::from_be_bytes(count));
            }
            _ => file.seek(SeekFrom::Current(
                i64::from(u32::from_be_bytes(chunk[..4].try_into().unwrap())) + 4,
            ))?,
        };
    }
    Ok(1)
}
pub fn metadata(path: &Path) -> Result<Metadata> {
    let mut header = [0; 12];
    let mut file = File::open(path)?;
    file.read_exact(&mut header)
        .context(tr("Archivo incompleto", "Incomplete file"))?;
    ensure!(
        header.starts_with(b"\xff\xd8\xff")
            || header.starts_with(b"\x89PNG\r\n\x1a\n")
            || header.starts_with(b"II*\0")
            || header.starts_with(b"MM\0*")
            || header.starts_with(b"II+\0")
            || header.starts_with(b"MM\0+")
            || (&header[..4] == b"RIFF" && &header[8..] == b"WEBP")
            || matches!(&header[4..], b"ftypavif" | b"ftypavis"),
        msg!("Formato de imagen no admitido", "Unsupported image format")
    );
    // AVIF sequences can expose just the primary still through libheif.
    let mut sequence = &header[4..] == b"ftypavis";
    if &header[4..] == b"ftypavif" {
        let len = u32::from_be_bytes(header[..4].try_into().unwrap());
        ensure!(
            (16..=65536).contains(&len),
            msg!("Cabecera AVIF inválida", "Invalid AVIF header")
        );
        let mut brands = vec![0; (len - 16) as usize];
        file.seek(SeekFrom::Start(16))?;
        file.read_exact(&mut brands)?;
        sequence = brands.as_chunks::<4>().0.contains(b"avis");
    }
    let a = api()?;
    let name = filename(path)?;
    // SAFETY: las cadenas y referencias se conservan durante la llamada. END cierra los varargs.
    unsafe {
        let opened = a.image((a.vips_image_new_from_file)(name.as_ptr(), END));
        let img = if sequence {
            opened.context(tr(
                "El decodificador no puede abrir esta secuencia AVIF",
                "Decoder cannot open this AVIF sequence",
            ))?
        } else {
            opened?
        };
        let w = (a.vips_image_get_width)(img.raw);
        let h = (a.vips_image_get_height)(img.raw);
        ensure!(
            w > 0 && h > 0 && i64::from(w) * i64::from(h) <= 268_402_689,
            msg!(
                "Dimensiones de imagen no admitidas",
                "Unsupported image dimensions"
            )
        );
        let swapped = (a.vips_image_get_orientation_swap)(img.raw) != 0;
        let (width, height) = if swapped { (h, w) } else { (w, h) };
        let mut pages = (a.vips_image_get_n_pages)(img.raw).max(1) as u32;
        let format = match &header[..2] {
            b"II" | b"MM" => "tiff",
            b"RI" => "webp",
            b"\x89P" => {
                pages = pages.max(png_frames(file)?);
                "png"
            }
            b"\xff\xd8" => "jpeg",
            _ => "avif",
        };
        Ok(Metadata {
            width: width as u32,
            height: height as u32,
            format,
            alpha: (a.vips_image_hasalpha)(img.raw) != 0,
            pages,
            sequence: sequence || pages > 1,
            orientation_swapped: swapped,
        })
    }
}

pub fn encode(
    src: &Path,
    dest: &Path,
    width: u32,
    format: Format,
    q: u8,
    preset: crate::Preset,
) -> Result<(u32, u32)> {
    let a = api()?;
    let name = filename(src)?;
    use crate::Preset::*;
    let settings = match (format, preset) {
        (Format::Webp, Fast) => format!("Q={q},effort=3"),
        (Format::Webp, Balanced) | (Format::Avif, Fast) => format!("Q={q},effort=4"),
        (Format::Avif, Balanced) => format!("Q={q},effort=5"),
        (Format::Png, Fast) => "compression=3".into(),
        (Format::Png, Balanced) => "compression=6".into(),
        (Format::Jpeg, Fast) => format!("Q={q}"),
        (Format::Jpeg, Balanced) => format!("Q={q},optimize-coding,interlace"),
        (Format::Webp | Format::Avif, Maximum) => format!("Q={q},effort=6"),
        (Format::Png, Maximum) => "compression=9".to_owned(),
        (Format::Jpeg, Maximum) => format!(
            "Q={q},optimize-coding,interlace,optimize-scans,trellis-quant,overshoot-deringing,quant-table=3"
        ),
    };
    let target = CString::new(format!(
        "{}[strip,{settings}]",
        dest.to_str()
            .context(tr("Ruta sin codificación UTF-8", "Path is not valid UTF-8"))?
    ))?;
    // SAFETY: las funciones escriben referencias nuevas en out. Image libera cada una al salir.
    unsafe {
        let mut out = ptr::null_mut();
        // thumbnail orienta según EXIF y puede reducir durante la decodificación.
        if (a.vips_thumbnail)(
            name.as_ptr(),
            &mut out,
            width as c_int,
            c"height".as_ptr(),
            10_000_000i32,
            END,
        ) != 0
        {
            return Err(a.error());
        }
        let mut img = a.image(out)?;
        if format == Format::Jpeg && (a.vips_image_hasalpha)(img.raw) != 0 {
            let white = (a.vips_array_double_new)(&255., 1);
            if white.is_null() {
                return Err(a.error());
            }
            let mut flat = ptr::null_mut();
            let status = (a.vips_flatten)(img.raw, &mut flat, c"background".as_ptr(), white, END);
            (a.vips_area_unref)(white);
            if status != 0 {
                return Err(a.error());
            }
            img = a.image(flat)?;
        }
        if (a.vips_image_write_to_file)(img.raw, target.as_ptr(), END) != 0 {
            return Err(a.error());
        }
        Ok((
            (a.vips_image_get_width)(img.raw) as u32,
            (a.vips_image_get_height)(img.raw) as u32,
        ))
    }
}
