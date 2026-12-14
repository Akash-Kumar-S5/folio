//! Shared data types. OWNED BY THE ORCHESTRATOR: other lanes import, never redefine.
//! Coordinates: PDF points (1/72 in), origin at the TOP-LEFT of the page as displayed
//! (after page rotation), y grows downward. folio-core converts to PDF space internally.

use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PdfRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl PdfRect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageSize {
    pub width: f32,
    pub height: f32,
}

/// Straight (non-premultiplied) RGBA8, row-major, `width * height * 4` bytes.
#[derive(Clone, Debug)]
pub struct RenderedPage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const BLACK: Color = Color {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    pub const WHITE: Color = Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };
    pub const YELLOW: Color = Color {
        r: 255,
        g: 230,
        b: 0,
        a: 110,
    };
    pub const RED: Color = Color {
        r: 220,
        g: 38,
        b: 38,
        a: 255,
    };
    pub const BLUE: Color = Color {
        r: 37,
        g: 99,
        b: 235,
        a: 255,
    };
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FontFamily {
    #[default]
    Helvetica,
    Times,
    Courier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    Checkbox,
}

/// One edit placed on a page. The editor keeps a Vec of these; `PdfDocument::apply_annotations`
/// writes them into the document (as real PDF annotations / page content) before saving.
#[derive(Clone, Debug, PartialEq)]
pub enum Annotation {
    /// New text box. Also used for "edit existing text" (Whiteout over the old run + Text on top).
    Text {
        page: usize,
        rect: PdfRect,
        text: String,
        font_size: f32,
        color: Color,
        font: FontFamily,
        bold: bool,
        italic: bool,
    },
    /// Opaque rectangle that hides what is under it.
    Whiteout {
        page: usize,
        rect: PdfRect,
        color: Color,
    },
    Highlight {
        page: usize,
        rect: PdfRect,
        color: Color,
    },
    Rect {
        page: usize,
        rect: PdfRect,
        stroke: Color,
        fill: Option<Color>,
        width: f32,
    },
    Ellipse {
        page: usize,
        rect: PdfRect,
        stroke: Color,
        fill: Option<Color>,
        width: f32,
    },
    Line {
        page: usize,
        from: (f32, f32),
        to: (f32, f32),
        color: Color,
        width: f32,
    },
    /// Freehand drawing. A drawn signature is an Ink inside its bounding rect.
    Ink {
        page: usize,
        strokes: Vec<Vec<(f32, f32)>>,
        color: Color,
        width: f32,
    },
    /// Raster image (PNG or JPEG bytes) stretched to rect. Used for image/typed signatures.
    Image {
        page: usize,
        rect: PdfRect,
        bytes: Vec<u8>,
    },
    /// Fillable AcroForm field created by the user ("create your own PDF forms").
    FormField {
        page: usize,
        rect: PdfRect,
        kind: FieldKind,
        name: String,
        value: String,
    },
}

impl Annotation {
    pub fn page(&self) -> usize {
        match self {
            Annotation::Text { page, .. }
            | Annotation::Whiteout { page, .. }
            | Annotation::Highlight { page, .. }
            | Annotation::Rect { page, .. }
            | Annotation::Ellipse { page, .. }
            | Annotation::Line { page, .. }
            | Annotation::Ink { page, .. }
            | Annotation::Image { page, .. }
            | Annotation::FormField { page, .. } => *page,
        }
    }
}

/// A line of existing text on a page, with its bounds, for click-to-edit.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    pub page: usize,
    pub rect: PdfRect,
    pub text: String,
    pub font_size: f32,
}

/// An existing AcroForm field in an opened document.
#[derive(Clone, Debug, PartialEq)]
pub struct FormFieldInfo {
    pub page: usize,
    pub rect: PdfRect,
    pub name: String,
    pub kind: FieldKind,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WatermarkSpec {
    pub text: String,
    pub font_size: f32,
    /// 0.0..=1.0
    pub opacity: f32,
    pub angle_deg: f32,
    pub color: Color,
}

impl Default for WatermarkSpec {
    fn default() -> Self {
        Self {
            text: "CONFIDENTIAL".into(),
            font_size: 64.0,
            opacity: 0.2,
            angle_deg: 45.0,
            color: Color::RED,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CompressLevel {
    Low,
    #[default]
    Medium,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Jpeg,
}

/// Inclusive, 0-based page range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageRange {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SplitMode {
    /// One output file per page.
    EveryPage,
    /// One file per N pages.
    EveryN(usize),
    /// One file per range.
    Ranges(Vec<PageRange>),
}

#[derive(Clone, Debug)]
pub struct CompressReport {
    pub output: PathBuf,
    pub bytes_before: u64,
    pub bytes_after: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum FolioError {
    #[error("could not open {0}")]
    Open(PathBuf),
    #[error("page {0} out of range")]
    PageOutOfRange(usize),
    #[error("unsupported: {0}")]
    Unsupported(String),
    #[error("{0}")]
    Other(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, FolioError>;
