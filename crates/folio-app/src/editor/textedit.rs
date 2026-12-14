use folio_core::{Color, FolioError, PdfDocument, PdfRect};

#[derive(Clone)]
pub(super) struct SpanId;

#[derive(Clone)]
pub(super) struct SpanFont {
    pub family: String,
    pub bold: bool,
    pub italic: bool,
    pub monospace: bool,
    pub serif: bool,
}

#[derive(Clone)]
pub(super) struct TextSpan {
    pub id: SpanId,
    pub page: usize,
    pub text: String,
    pub rect: PdfRect,
    pub font: SpanFont,
    pub size: f32,
    pub color: Color,
}

pub(super) struct EditOutcome {
    pub font_preserved: bool,
    pub substituted_chars: Vec<char>,
    pub substitute_font: Option<String>,
}

pub(super) trait TextEditApi {
    fn span_at(&self, page: usize, x: f32, y: f32) -> Result<Option<TextSpan>, FolioError>;
    fn preview_edit(&self, id: &SpanId, text: &str) -> Result<EditOutcome, FolioError>;
    fn edit_span(&mut self, id: &SpanId, text: &str) -> Result<EditOutcome, FolioError>;
}

impl TextEditApi for PdfDocument {
    fn span_at(&self, _: usize, _: f32, _: f32) -> Result<Option<TextSpan>, FolioError> {
        Err(FolioError::Unsupported(
            "Original-font editing is waiting for the PDF engine.".into(),
        ))
    }

    fn preview_edit(&self, _: &SpanId, _: &str) -> Result<EditOutcome, FolioError> {
        Err(FolioError::Unsupported(
            "Original-font editing is waiting for the PDF engine.".into(),
        ))
    }

    fn edit_span(&mut self, _: &SpanId, _: &str) -> Result<EditOutcome, FolioError> {
        Err(FolioError::Unsupported(
            "Original-font editing is waiting for the PDF engine.".into(),
        ))
    }
}
