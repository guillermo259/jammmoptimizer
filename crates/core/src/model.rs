use crate::{Options, Size};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Variant {
    pub path: PathBuf,
    pub quality: Option<u8>,
    pub target_met: Option<bool>,
    pub omitted: bool,
    pub suffix: String,
    pub target_width: Option<u64>,
    pub width: u32,
    pub height: u32,
    pub was_clamped_by_enlargement: bool,
    pub optimized_bytes: u64,
    pub reduction_percent: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Success {
    pub original_dest: Option<PathBuf>,
    pub source_width: u32,
    pub variants: Vec<Variant>,
    pub variants_created: usize,
    pub optimized_bytes: u64,
    pub was_clamped_by_enlargement: bool,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Outcome {
    Success(Success),
    Failure { error: String },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageResult {
    pub relative_path: PathBuf,
    pub original_bytes: Option<u64>,
    #[serde(flatten)]
    pub outcome: Outcome,
}

#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub elapsed_seconds: f64,
    pub total: usize,
    pub processed: usize,
    pub failed: usize,
    pub failed_bytes: u64,
    pub omitted_variants: usize,
    pub retained_bytes: u64,
    pub backup_bytes: u64,
    pub delivery_bytes: u64,
    pub written_bytes: u64,
    pub unmet_targets: usize,
    pub variants_created: usize,
    pub original_bytes: u64,
    pub optimized_bytes: u64,
    pub reduction_percent: Option<f64>,
    pub originals_dir: Option<PathBuf>,
    pub optimized_dir: PathBuf,
    /// Imágenes encontradas que no llegaron a empezar porque se canceló el lote.
    pub skipped: usize,
    pub cancelled: bool,
}

pub(crate) fn reduction(input: u64, output: u64) -> f64 {
    (input as f64 - output as f64) / input as f64 * 100.
}

impl Summary {
    pub(crate) fn new(
        options: &Options,
        results: &[ImageResult],
        skipped: usize,
        elapsed_seconds: f64,
    ) -> Self {
        let mut s = Self {
            elapsed_seconds,
            total: results.len() + skipped,
            skipped,
            cancelled: skipped > 0,
            originals_dir: options
                .keep_originals
                .then(|| options.output.join("originals")),
            optimized_dir: options.output.join("optimized"),
            ..Self::default()
        };
        for item in results {
            let bytes = item.original_bytes.unwrap_or(0);
            match &item.outcome {
                Outcome::Success(ok) => {
                    s.processed += 1;
                    s.omitted_variants += ok.variants.iter().filter(|v| v.omitted).count();
                    s.unmet_targets += ok
                        .variants
                        .iter()
                        .filter(|v| v.target_met == Some(false))
                        .count();
                    if ok.original_dest.is_some() {
                        s.backup_bytes += bytes;
                    }
                    if ok.variants_created == 0 {
                        s.retained_bytes += bytes;
                    }
                    s.original_bytes += bytes;
                    s.optimized_bytes += ok.optimized_bytes;
                    s.variants_created += ok.variants_created;
                }
                Outcome::Failure { .. } => {
                    s.failed += 1;
                    s.failed_bytes += bytes;
                }
            }
        }
        s.delivery_bytes = s.optimized_bytes + s.retained_bytes;
        s.written_bytes = s.optimized_bytes + s.backup_bytes;
        s.reduction_percent =
            (s.original_bytes > 0).then(|| reduction(s.original_bytes, s.delivery_bytes));
        s
    }
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub options: Options,
    pub sizes: Vec<Size>,
    pub results: Vec<ImageResult>,
    pub summary: Summary,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(tag = "event", rename_all = "camelCase")]
pub enum Progress<'a> {
    Started {
        total: usize,
    },
    Image {
        completed: usize,
        total: usize,
        result: &'a ImageResult,
    },
    Finished {
        summary: &'a Summary,
    },
}
