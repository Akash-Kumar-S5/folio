//! An open PDF for the editor. Main-thread use; not Send.
use crate::model::*;
use std::path::{Path, PathBuf};

pub struct PdfDocument {
    path: Option<PathBuf>,
    // lane CORE: hold the PDFKit PDFDocument (objc2 Retained<PDFDocument>) here.
}

impl PdfDocument {
    pub fn open(path: &Path) -> Result<Self> {
        let _ = path;
        Err(FolioError::Unsupported("PdfDocument::open not implemented yet".into()))
    }
    pub fn open_bytes(bytes: &[u8]) -> Result<Self> {
        let _ = bytes;
        Err(FolioError::Unsupported("open_bytes not implemented yet".into()))
    }
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
    pub fn page_count(&self) -> usize {
        0
    }
    /// Size in points as displayed (rotation applied).
    pub fn page_size(&self, page: usize) -> Result<PageSize> {
        Err(FolioError::PageOutOfRange(page))
    }
    /// Render a page; scale 1.0 = 72 dpi. Annotations already in the file are drawn.
    pub fn render_page(&self, page: usize, scale: f32) -> Result<RenderedPage> {
        let _ = scale;
        Err(FolioError::PageOutOfRange(page))
    }
    /// Existing text lines with bounds, for click-to-edit.
    pub fn text_runs(&self, page: usize) -> Result<Vec<TextRun>> {
        Err(FolioError::PageOutOfRange(page))
    }
    pub fn page_text(&self, page: usize) -> Result<String> {
        Err(FolioError::PageOutOfRange(page))
    }
    /// Rotate by a multiple of 90 degrees (clockwise positive).
    pub fn rotate_page(&mut self, page: usize, degrees: i32) -> Result<()> {
        let _ = degrees;
        Err(FolioError::PageOutOfRange(page))
    }
    pub fn delete_page(&mut self, page: usize) -> Result<()> {
        Err(FolioError::PageOutOfRange(page))
    }
    pub fn move_page(&mut self, from: usize, to: usize) -> Result<()> {
        let _ = to;
        Err(FolioError::PageOutOfRange(from))
    }
    /// Insert a blank page (same size as neighbour, or US Letter) at index `at`.
    pub fn insert_blank_page(&mut self, at: usize) -> Result<()> {
        Err(FolioError::PageOutOfRange(at))
    }
    pub fn form_fields(&self) -> Result<Vec<FormFieldInfo>> {
        Ok(vec![])
    }
    pub fn set_form_value(&mut self, name: &str, value: &str) -> Result<()> {
        let _ = (name, value);
        Err(FolioError::Unsupported("set_form_value".into()))
    }
    /// Write editor annotations into the document (in memory). Call before save.
    pub fn apply_annotations(&mut self, annotations: &[Annotation]) -> Result<()> {
        let _ = annotations;
        Err(FolioError::Unsupported("apply_annotations".into()))
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        let _ = path;
        Err(FolioError::Unsupported("save".into()))
    }
}
