//! Background execution of folio-core batch ops and conversions.
use crate::{catalog::ToolKind, tools::options::ToolJobParams};
use folio_core::{convert, ops};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct ToolRunResult {
    pub outputs: Vec<PathBuf>,
    pub summary: String,
}

pub fn outputs_to_directory(kind: ToolKind) -> bool {
    matches!(
        kind,
        ToolKind::Split | ToolKind::PdfToJpg | ToolKind::PdfToPng
    )
}

pub fn default_output_for(kind: ToolKind, inputs: &[PathBuf]) -> Option<PathBuf> {
    let first = inputs.first()?;
    let parent = first
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));

    if outputs_to_directory(kind) {
        return Some(parent);
    }

    let stem = first
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("output");

    let filename = match kind {
        ToolKind::Merge => format!("{stem}-merged.pdf"),
        ToolKind::Rotate => format!("{stem}-rotated.pdf"),
        ToolKind::Compress => format!("{stem}-compressed.pdf"),
        ToolKind::Watermark => format!("{stem}-watermarked.pdf"),
        ToolKind::PdfToWord => format!("{stem}.docx"),
        ToolKind::WordToPdf | ToolKind::PptxToPdf | ToolKind::ExcelToPdf => format!("{stem}.pdf"),
        ToolKind::JpgToPdf | ToolKind::PngToPdf | ToolKind::TiffToPdf => {
            if inputs.len() > 1 {
                format!("{stem}-combined.pdf")
            } else {
                format!("{stem}.pdf")
            }
        }
        ToolKind::Split | ToolKind::PdfToJpg | ToolKind::PdfToPng => unreachable!(),
        ToolKind::EditPdf | ToolKind::Sign => format!("{stem}-edited.pdf"),
    };

    Some(parent.join(filename))
}

pub fn run_tool_blocking(
    params: ToolJobParams,
    inputs: Vec<PathBuf>,
    output: PathBuf,
) -> Result<ToolRunResult, String> {
    let first = inputs
        .first()
        .ok_or_else(|| "Add at least one input file first.".to_string())?;

    match params {
        ToolJobParams::Split(mode) => {
            let files = ops::split(first, &mode, &output).map_err(|e| e.to_string())?;
            let count = files.len();
            let noun = if count == 1 { "file" } else { "files" };
            Ok(ToolRunResult {
                outputs: files,
                summary: format!("Split into {count} PDF {noun}."),
            })
        }
        ToolJobParams::Merge => {
            ops::merge(&inputs, &output).map_err(|e| e.to_string())?;
            Ok(ToolRunResult {
                summary: format!("Merged {} PDFs.", inputs.len()),
                outputs: vec![output],
            })
        }
        ToolJobParams::Rotate { degrees, pages } => {
            ops::rotate(first, degrees, pages.as_deref(), &output).map_err(|e| e.to_string())?;
            Ok(ToolRunResult {
                summary: format!("Rotated pages by {degrees}°."),
                outputs: vec![output],
            })
        }
        ToolJobParams::Compress(level) => {
            let report = ops::compress(first, level, &output).map_err(|e| e.to_string())?;
            let before = format_bytes(report.bytes_before);
            let after = format_bytes(report.bytes_after);
            let summary = if report.bytes_before > 0 && report.bytes_after <= report.bytes_before {
                let saved_pct = ((report.bytes_before - report.bytes_after) as f64
                    / report.bytes_before as f64
                    * 100.0)
                    .round() as u64;
                format!("Compressed: {before} → {after} ({saved_pct}% smaller).")
            } else {
                format!("Compressed: {before} → {after}.")
            };
            Ok(ToolRunResult {
                outputs: vec![report.output],
                summary,
            })
        }
        ToolJobParams::Watermark(spec) => {
            ops::watermark(first, &spec, &output).map_err(|e| e.to_string())?;
            Ok(ToolRunResult {
                summary: "Applied watermark to all pages.".into(),
                outputs: vec![output],
            })
        }
        ToolJobParams::PdfToImages { format, scale } => {
            let files = convert::pdf_to_images(first, format, scale, &output)
                .map_err(|e| e.to_string())?;
            let count = files.len();
            let noun = if count == 1 { "image" } else { "images" };
            Ok(ToolRunResult {
                outputs: files,
                summary: format!("Exported {count} {noun}."),
            })
        }
        ToolJobParams::ImagesToPdf => {
            convert::images_to_pdf(&inputs, &output).map_err(|e| e.to_string())?;
            let count = inputs.len();
            let noun = if count == 1 { "image" } else { "images" };
            Ok(ToolRunResult {
                summary: format!("Combined {count} {noun} into PDF."),
                outputs: vec![output],
            })
        }
        ToolJobParams::PdfToDocx => {
            convert::pdf_to_docx(first, &output).map_err(|e| e.to_string())?;
            Ok(ToolRunResult {
                summary: "Converted PDF to Word (.docx).".into(),
                outputs: vec![output],
            })
        }
        ToolJobParams::OfficeToPdf => {
            convert::office_to_pdf(first, &output).map_err(|e| e.to_string())?;
            Ok(ToolRunResult {
                summary: "Converted document to PDF.".into(),
                outputs: vec![output],
            })
        }
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn is_pdf_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_outputs_match_spec() {
        let pdf = vec![PathBuf::from("/tmp/docs/report.pdf")];
        assert_eq!(
            default_output_for(ToolKind::Compress, &pdf),
            Some(PathBuf::from("/tmp/docs/report-compressed.pdf"))
        );
        assert_eq!(
            default_output_for(ToolKind::Split, &pdf),
            Some(PathBuf::from("/tmp/docs"))
        );
        assert_eq!(
            default_output_for(ToolKind::PdfToWord, &pdf),
            Some(PathBuf::from("/tmp/docs/report.docx"))
        );
        let imgs = vec![
            PathBuf::from("/tmp/a.png"),
            PathBuf::from("/tmp/b.png"),
        ];
        assert_eq!(
            default_output_for(ToolKind::PngToPdf, &imgs),
            Some(PathBuf::from("/tmp/a-combined.pdf"))
        );
    }
}
