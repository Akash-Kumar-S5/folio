//! File-in/file-out page tools. Safe to call from a background thread (create PDFKit objects locally).
use crate::model::*;
use std::path::{Path, PathBuf};

fn todo<T>(what: &str) -> Result<T> {
    Err(FolioError::Unsupported(format!("{what} not implemented yet")))
}

pub fn merge(inputs: &[PathBuf], output: &Path) -> Result<()> {
    let _ = (inputs, output);
    todo("merge")
}
/// Returns the files written, named `<stem>-<n>.pdf` in out_dir.
pub fn split(input: &Path, mode: &SplitMode, out_dir: &Path) -> Result<Vec<PathBuf>> {
    let _ = (input, mode, out_dir);
    todo("split")
}
/// `pages`: None = all pages.
pub fn rotate(input: &Path, degrees: i32, pages: Option<&[usize]>, output: &Path) -> Result<()> {
    let _ = (input, degrees, pages, output);
    todo("rotate")
}
pub fn compress(input: &Path, level: CompressLevel, output: &Path) -> Result<CompressReport> {
    let _ = (input, level, output);
    todo("compress")
}
pub fn watermark(input: &Path, spec: &WatermarkSpec, output: &Path) -> Result<()> {
    let _ = (input, spec, output);
    todo("watermark")
}
pub fn page_count(input: &Path) -> Result<usize> {
    let _ = input;
    todo("page_count")
}
