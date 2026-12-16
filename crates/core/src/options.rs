use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::PathBuf, str::FromStr};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    #[default]
    Webp,
    Avif,
    #[serde(alias = "jpg")]
    Jpeg,
    Png,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Webp => "webp",
            Self::Avif => "avif",
            Self::Jpeg => "jpg",
            Self::Png => "png",
        }
    }
    pub fn name(self) -> &'static str {
        if self == Self::Jpeg {
            "jpeg"
        } else {
            self.extension()
        }
    }
}

impl FromStr for Format {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Ok(match s {
            "jpg" | "jpeg" => Self::Jpeg,
            "avif" => Self::Avif,
            "png" => Self::Png,
            "webp" => Self::Webp,
            _ => return Err("Elige webp, avif, jpeg, jpg o png".into()),
        })
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Options {
    pub input: PathBuf,
    pub output: PathBuf,
    pub format: Format,
    pub quality: u8,
    pub width: Option<u32>,
    pub sizes: Option<String>,
    pub concurrency: usize,
    pub keep_originals: bool,
    pub overwrite: bool,
    pub include_generated: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            input: PathBuf::new(),
            output: "./resultado".into(),
            format: Format::Webp,
            quality: 75,
            width: None,
            sizes: None,
            concurrency: 5,
            keep_originals: true,
            overwrite: false,
            include_generated: false,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Size {
    Scale { factor: f64, suffix: String },
    Width { width: u32, suffix: String },
}

impl Size {
    pub(crate) fn suffix(&self) -> &str {
        match self {
            Self::Scale { suffix, .. } | Self::Width { suffix, .. } => suffix,
        }
    }
    pub(crate) fn target(&self, base: u32) -> Result<u64> {
        match self {
            Self::Width { width, .. } => Ok(*width as u64),
            Self::Scale { factor, .. } => {
                let n = (base as f64 * factor).round().max(1.);
                ensure!(
                    n <= 9_007_199_254_740_991.,
                    "Ancho solicitado demasiado grande"
                );
                Ok(n as u64)
            }
        }
    }
}

impl Options {
    pub fn effective_quality(&self) -> Option<u8> {
        (self.format != Format::Png).then_some(self.quality)
    }

    pub fn validate(&self) -> Result<Vec<Size>> {
        ensure!(
            !self.input.to_string_lossy().trim().is_empty()
                && !self.output.to_string_lossy().trim().is_empty(),
            "Indica carpetas de entrada y salida válidas"
        );
        ensure!(
            (1..=100).contains(&self.quality),
            "--quality requiere un entero entre 1 y 100"
        );
        ensure!(self.width != Some(0), "--width requiere un entero positivo");
        ensure!(
            self.concurrency > 0,
            "--concurrency requiere un entero positivo"
        );
        let mut sizes = Vec::new();
        let mut seen = HashSet::new();
        let list = self.sizes.as_deref().unwrap_or("").trim();
        if list.is_empty() {
            return Ok(sizes);
        }
        for part in list.split(',') {
            let value = part.trim().to_ascii_lowercase();
            let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
            let size = if let Some(s) = value.strip_suffix('x') {
                ensure!(
                    s.split_once('.')
                        .map_or_else(|| digits(s), |(a, b)| digits(a) && digits(b)),
                    "Escala inválida en --sizes «{value}»"
                );
                let factor: f64 = s.parse()?;
                ensure!(
                    factor > 0. && factor <= 9_007_199_254_740_991.,
                    "Escala inválida en --sizes «{value}»"
                );
                Size::Scale {
                    factor,
                    suffix: format!("@{factor}x"),
                }
            } else {
                let s = value.strip_suffix('w').unwrap_or(&value);
                let Ok(width) = s.parse::<u32>() else {
                    bail!("Ancho inválido en --sizes «{value}»")
                };
                ensure!(
                    digits(s) && width > 0,
                    "Ancho inválido en --sizes «{value}»"
                );
                Size::Width {
                    width,
                    suffix: format!("-{width}w"),
                }
            };
            if seen.insert(size.suffix().to_owned()) {
                sizes.push(size)
            }
        }
        Ok(sizes)
    }
}
