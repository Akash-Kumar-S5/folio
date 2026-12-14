//! Format conversions. Safe to call from a background thread.
use crate::model::*;
use std::path::{Path, PathBuf};

fn todo<T>(what: &str) -> Result<T> {
    Err(FolioError::Unsupported(format!("{what} not implemented yet")))
}

/// One image per page, `<stem>-<n>.png|jpg` in out_dir. scale 1.0 = 72 dpi (use ~2.0).
pub fn pdf_to_images(input: &Path, format: ImageFormat, scale: f32, out_dir: &Path) -> Result<Vec<PathBuf>> {
    let _ = (input, format, scale, out_dir);
    todo("pdf_to_images")
}
/// JPG / PNG / TIFF (multi-page TIFF => multiple pages) into one PDF, one image per page.
pub fn images_to_pdf(inputs: &[PathBuf], output: &Path) -> Result<()> {
    let _ = (inputs, output);
    todo("images_to_pdf")
}
/// Text-flow .docx from the PDF's text (paragraphs per page, page breaks between pages).
pub fn pdf_to_docx(input: &Path, output: &Path) -> Result<()> {
    let _ = (input, output);
    todo("pdf_to_docx")
}
/// .docx/.doc/.rtf/.txt/.html/.odt via macOS textutil + cupsfilter; .pptx/.xlsx/.xls via LibreOffice
/// `soffice` when installed, else FolioError::Unsupported with an install hint.
pub fn office_to_pdf(input: &Path, output: &Path) -> Result<()> {
    let _ = (input, output);
    todo("office_to_pdf")
}
