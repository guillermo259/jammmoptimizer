use crate::{i18n::default_output, msg};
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
            _ => {
                return Err(msg!(
                    "Elige webp, avif, jpeg, jpg o png",
                    "Choose webp, avif, jpeg, jpg or png"
                ));
            }
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    Fast,
    Balanced,
    #[default]
    Maximum,
}

impl FromStr for Preset {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "fast" => Ok(Self::Fast),
            "balanced" => Ok(Self::Balanced),
            "maximum" => Ok(Self::Maximum),
            _ => Err(msg!(
                "Elige fast, balanced o maximum",
                "Choose fast, balanced or maximum"
            )),
        }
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
    pub first_frame: bool,
    pub resume: bool,
    pub files: Option<Vec<PathBuf>>,
    pub exclude: Vec<PathBuf>,
    #[serde(skip)]
    pub summary_only: bool,
    pub deduplicate: bool,
    pub memory_limit: Option<u64>,
    pub auto_concurrency: bool,
    pub preset: Preset,
    pub target_size: Option<u64>,
    pub min_quality: Option<u8>,
    pub skip_larger: bool,
    pub min_saving: Option<f64>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            input: PathBuf::new(),
            output: default_output(),
            format: Format::Webp,
            quality: 75,
            width: None,
            sizes: None,
            concurrency: 5,
            keep_originals: true,
            overwrite: false,
            include_generated: false,
            first_frame: false,
            resume: false,
            files: None,
            exclude: vec![],
            summary_only: false,
            deduplicate: false,
            memory_limit: None,
            auto_concurrency: false,
            preset: Preset::default(),
            target_size: None,
            min_quality: None,
            skip_larger: false,
            min_saving: None,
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
                    msg!(
                        "Ancho solicitado demasiado grande",
                        "Requested width is too large"
                    )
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
            msg!(
                "Indica carpetas de entrada y salida válidas",
                "Provide valid input and output folders"
            )
        );
        ensure!(
            (1..=100).contains(&self.quality),
            msg!(
                "--quality requiere un entero entre 1 y 100",
                "--quality requires an integer from 1 to 100"
            )
        );
        ensure!(
            self.width != Some(0),
            msg!(
                "--width requiere un entero positivo",
                "--width requires a positive integer"
            )
        );
        ensure!(
            self.concurrency > 0,
            msg!(
                "--concurrency requiere un entero positivo",
                "--concurrency requires a positive integer"
            )
        );
        ensure!(
            self.memory_limit != Some(0),
            msg!(
                "El presupuesto debe ser positivo",
                "Memory budget must be positive"
            )
        );
        ensure!(
            self.target_size != Some(0)
                && !(self.format == Format::Png && self.target_size.is_some()),
            msg!(
                "El peso objetivo debe ser positivo y requiere WebP, JPEG o AVIF",
                "Target size must be positive and requires WebP, JPEG or AVIF"
            )
        );
        ensure!(
            self.min_quality
                .is_none_or(|q| self.target_size.is_some() && (1..=self.quality).contains(&q)),
            msg!(
                "La calidad mínima requiere un peso objetivo y debe estar entre 1 y la calidad elegida",
                "Minimum quality requires a target size and must be between 1 and the chosen quality"
            )
        );
        ensure!(
            self.min_saving.is_none_or(|n| (0.0..=100.0).contains(&n)),
            msg!(
                "Ahorro mínimo fuera del rango 0–100",
                "Minimum saving outside 0–100"
            )
        );
        ensure!(
            !(self.resume && self.overwrite),
            msg!(
                "No combines reanudación y sobrescritura",
                "Do not combine resume and overwrite"
            )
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
                    msg!(
                        "Escala inválida en --sizes «{value}»",
                        "Invalid scale in --sizes «{value}»"
                    )
                );
                let factor: f64 = s.parse()?;
                ensure!(
                    factor > 0. && factor <= 9_007_199_254_740_991.,
                    msg!(
                        "Escala inválida en --sizes «{value}»",
                        "Invalid scale in --sizes «{value}»"
                    )
                );
                Size::Scale {
                    factor,
                    suffix: format!("@{factor}x"),
                }
            } else {
                let s = value.strip_suffix('w').unwrap_or(&value);
                let Ok(width) = s.parse::<u32>() else {
                    bail!(msg!(
                        "Ancho inválido en --sizes «{value}»",
                        "Invalid width in --sizes «{value}»"
                    ))
                };
                ensure!(
                    digits(s) && width > 0,
                    msg!(
                        "Ancho inválido en --sizes «{value}»",
                        "Invalid width in --sizes «{value}»"
                    )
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
