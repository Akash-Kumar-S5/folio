//! File-in/file-out PDF tools.
use crate::{PdfDocument, model::*};
use std::path::{Path, PathBuf};

/// Returns the files written, named `<stem>-<n>.pdf` in out_dir.
pub fn split(input: &Path, mode: &SplitMode, out_dir: &Path) -> Result<Vec<PathBuf>> {
    let count = page_count(input)?;
    let ranges: Vec<PageRange> = match mode {
        SplitMode::EveryPage => (0..count).map(|i| PageRange { start: i, end: i }).collect(),
        SplitMode::EveryN(n) if *n > 0 => (0..count)
            .step_by(*n)
            .map(|i| PageRange {
                start: i,
                end: (i + n - 1).min(count - 1),
            })
            .collect(),
        SplitMode::EveryN(_) => {
            return Err(FolioError::Other(
                "split page group size must be greater than zero".into(),
            ));
        }
        SplitMode::Ranges(r) => r.clone(),
    };
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document");
    std::fs::create_dir_all(out_dir)?;
    let mut outputs = Vec::new();
    for (i, range) in ranges.iter().enumerate() {
        if range.start > range.end || range.end >= count {
            return Err(FolioError::Other(format!(
                "invalid page range {}..={}",
                range.start, range.end
            )));
        }
        let mut doc = PdfDocument::open(input)?;
        for p in (0..count).rev() {
            if p < range.start || p > range.end {
                doc.delete_page(p)?;
            }
        }
        let path = out_dir.join(format!("{stem}-{}.pdf", i + 1));
        doc.save(&path)?;
        outputs.push(path);
    }
    Ok(outputs)
}

pub fn rotate(input: &Path, degrees: i32, pages: Option<&[usize]>, output: &Path) -> Result<()> {
    if degrees % 90 != 0 {
        return Err(FolioError::Other(
            "rotation must be a multiple of 90 degrees".into(),
        ));
    }
    let mut doc = PdfDocument::open(input)?;
    let count = doc.page_count();
    if let Some(pages) = pages {
        for &p in pages {
            doc.rotate_page(p, degrees)?;
        }
    } else {
        for p in 0..count {
            doc.rotate_page(p, degrees)?;
        }
    }
    doc.save(output)
}

pub fn compress(input: &Path, level: CompressLevel, output: &Path) -> Result<CompressReport> {
    let before = std::fs::metadata(input)?.len();
    let mut doc = lopdf::Document::load(input).map_err(|e| FolioError::Other(e.to_string()))?;
    doc.compress();
    if level == CompressLevel::High {
        doc.prune_objects();
    }
    doc.save(output)
        .map_err(|e| FolioError::Other(e.to_string()))?;
    let after = std::fs::metadata(output)?.len();
    Ok(CompressReport {
        output: output.to_path_buf(),
        bytes_before: before,
        bytes_after: after,
    })
}

pub fn watermark(input: &Path, spec: &WatermarkSpec, output: &Path) -> Result<()> {
    let mut doc = PdfDocument::open(input)?;
    let count = doc.page_count();
    let mut annotations = Vec::with_capacity(count);
    for page in 0..count {
        let s = doc.page_size(page)?;
        let w = (spec.text.chars().count() as f32 * spec.font_size * 0.6).min(s.width * 0.9);
        let h = (spec.font_size * 1.5).min(s.height);
        annotations.push(Annotation::Text {
            page,
            rect: PdfRect::new((s.width - w) / 2.0, (s.height - h) / 2.0, w, h),
            text: spec.text.clone(),
            font_size: spec.font_size,
            color: Color {
                a: (spec.opacity.clamp(0., 1.) * 255.) as u8,
                ..spec.color
            },
            font: FontFamily::Helvetica,
            bold: true,
            italic: false,
        });
    }
    doc.apply_annotations(&annotations)?;
    doc.save(output)
}

pub fn page_count(input: &Path) -> Result<usize> {
    Ok(PdfDocument::open(input)?.page_count())
}

#[cfg(target_os = "macos")]
pub fn merge(inputs: &[PathBuf], output: &Path) -> Result<()> {
    use objc2::{AnyThread, rc::Retained};
    use objc2_foundation::{NSString, NSURL};
    use objc2_pdf_kit::{PDFDocument, PDFPage};
    if inputs.is_empty() {
        return Err(FolioError::Other(
            "merge requires at least one input PDF".into(),
        ));
    }
    let dest = unsafe { PDFDocument::init(PDFDocument::alloc()) };
    let mut at = 0usize;
    for path in inputs {
        let url = unsafe { NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy())) };
        let src = unsafe { PDFDocument::initWithURL(PDFDocument::alloc(), &url) }
            .ok_or_else(|| FolioError::Open(path.clone()))?;
        for i in 0..unsafe { src.pageCount() } {
            let p: Retained<PDFPage> =
                unsafe { src.pageAtIndex(i) }.ok_or(FolioError::PageOutOfRange(i as usize))?;
            unsafe { dest.insertPage_atIndex(&p, at) };
            at += 1;
        }
    }
    if unsafe { dest.writeToFile(&NSString::from_str(&output.to_string_lossy())) } {
        Ok(())
    } else {
        Err(FolioError::Other(
            "PDFKit failed to write merged PDF".into(),
        ))
    }
}
#[cfg(not(target_os = "macos"))]
pub fn merge(inputs: &[PathBuf], output: &Path) -> Result<()> {
    let _ = (inputs, output);
    Err(FolioError::Unsupported(
        "PDF merge requires macOS PDFKit".into(),
    ))
}

/// Resolve the effective media box for a lopdf page, including inherited page-tree values.
#[cfg(not(target_os = "macos"))]
pub(crate) fn size_at(doc: &lopdf::Document, page: usize) -> Result<(f32, f32)> {
    let id = *doc
        .get_pages()
        .values()
        .nth(page)
        .ok_or(FolioError::PageOutOfRange(page))?;
    let mut current = id;
    for _ in 0..32 {
        let dict = doc
            .get_object(current)
            .and_then(lopdf::Object::as_dict)
            .map_err(|e| FolioError::Other(e.to_string()))?;
        if let Ok(b) = dict.get(b"MediaBox").and_then(lopdf::Object::as_array) {
            if b.len() >= 4 {
                let num = |i: usize| -> f32 {
                    b[i].as_float()
                        .or_else(|_| b[i].as_i64().map(|v| v as f32))
                        .unwrap_or(0.)
                };
                return Ok(((num(2) - num(0)).abs(), (num(3) - num(1)).abs()));
            }
        }
        match dict.get(b"Parent").and_then(lopdf::Object::as_reference) {
            Ok(id) => current = id,
            Err(_) => break,
        }
    }
    Ok((612., 792.))
}
