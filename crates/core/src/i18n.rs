//! Idioma de los mensajes: español o inglés, según la configuración de la máquina.
//!
//! Orden de decisión:
//! 1. `JAMMM_LANG=es` o `JAMMM_LANG=en`, que manda sobre todo lo demás.
//! 2. La primera variable no vacía entre `LC_ALL`, `LC_MESSAGES` y `LANG`.
//!    Si empieza por `es` se usa español. Con cualquier otro valor, incluido `C`, inglés.
//! 3. En Windows, el idioma de la interfaz del usuario.
//! 4. Inglés.
//!
//! Solo se traducen los textos pensados para personas. Las claves del JSON, el esquema
//! MCP, los encabezados del CSV y los nombres `optimized/` y `originals/` no cambian.
use std::{env, path::PathBuf, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

fn starts_with_code(value: &str, code: &str) -> bool {
    let value = value.trim().to_ascii_lowercase();
    value
        .strip_prefix(code)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['_', '-', '.', '@']))
}

/// Decide el idioma a partir de una función que lee variables y del idioma del sistema.
pub fn detect(
    var: &dyn Fn(&str) -> Option<String>,
    system_locale: &dyn Fn() -> Option<String>,
) -> Lang {
    if let Some(value) = var("JAMMM_LANG") {
        if starts_with_code(&value, "es") {
            return Lang::Es;
        }
        if starts_with_code(&value, "en") {
            return Lang::En;
        }
    }
    let from_system = |value: String| {
        if starts_with_code(&value, "es") {
            Lang::Es
        } else {
            Lang::En
        }
    };
    for name in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Some(value) = var(name).filter(|value| !value.trim().is_empty()) {
            return from_system(value);
        }
    }
    system_locale().map_or(Lang::En, from_system)
}

#[cfg(windows)]
fn system_locale() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
    }
    let mut buffer = [0u16; 85];
    // SAFETY: el búfer tiene la longitud que se indica y la función escribe un texto terminado en NUL.
    let written = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
    (written > 1).then(|| String::from_utf16_lossy(&buffer[..written as usize - 1]))
}

#[cfg(not(windows))]
fn system_locale() -> Option<String> {
    None
}

/// Idioma activo en este proceso. Se calcula una sola vez.
pub fn lang() -> Lang {
    static LANG: OnceLock<Lang> = OnceLock::new();
    *LANG.get_or_init(|| detect(&|name| env::var(name).ok(), &system_locale))
}

/// Texto fijo en el idioma activo.
pub fn tr(es: &'static str, en: &'static str) -> &'static str {
    match lang() {
        Lang::Es => es,
        Lang::En => en,
    }
}

/// Carpeta de resultados cuando el usuario no indica una: sigue el idioma activo.
pub fn default_output() -> PathBuf {
    PathBuf::from(tr("./resultado", "./output"))
}

/// Mensaje con valores en el idioma activo. Admite capturas como `{nombre}` y argumentos.
#[macro_export]
macro_rules! msg {
    ($es:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        match $crate::i18n::lang() {
            $crate::i18n::Lang::Es => format!($es $(, $arg)*),
            $crate::i18n::Lang::En => format!($en $(, $arg)*),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn decide(vars: &[(&str, &str)], system: Option<&str>) -> Lang {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        detect(&|name| map.get(name).cloned(), &|| {
            system.map(str::to_owned)
        })
    }

    #[test]
    fn jammm_lang_wins_over_the_system() {
        assert_eq!(
            decide(&[("JAMMM_LANG", "en"), ("LANG", "es_ES.UTF-8")], None),
            Lang::En
        );
        assert_eq!(
            decide(&[("JAMMM_LANG", "ES"), ("LANG", "en_US.UTF-8")], None),
            Lang::Es
        );
        assert_eq!(decide(&[("JAMMM_LANG", "es-MX")], None), Lang::Es);
        // Un valor desconocido no decide: se sigue con el sistema.
        assert_eq!(
            decide(&[("JAMMM_LANG", "fr"), ("LANG", "es_CO.UTF-8")], None),
            Lang::Es
        );
    }

    #[test]
    fn the_first_non_empty_locale_variable_decides() {
        assert_eq!(decide(&[("LANG", "es_ES.UTF-8")], None), Lang::Es);
        assert_eq!(
            decide(&[("LANG", "es_ES.UTF-8"), ("LC_ALL", "en_US.UTF-8")], None),
            Lang::En
        );
        assert_eq!(
            decide(
                &[("LC_ALL", ""), ("LC_MESSAGES", "es_MX"), ("LANG", "en_US")],
                None
            ),
            Lang::Es
        );
        assert_eq!(decide(&[("LANG", "C")], None), Lang::En);
        assert_eq!(decide(&[("LANG", "POSIX")], Some("es-ES")), Lang::En);
    }

    #[test]
    fn falls_back_to_the_system_language_and_then_english() {
        assert_eq!(decide(&[], Some("es-ES")), Lang::Es);
        assert_eq!(decide(&[], Some("en-US")), Lang::En);
        assert_eq!(decide(&[], None), Lang::En);
        // «esperanto» o «est» no son español.
        assert_eq!(decide(&[("LANG", "est_EE")], None), Lang::En);
        assert_eq!(decide(&[("LANG", "eo")], None), Lang::En);
    }
}
