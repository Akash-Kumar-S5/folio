//! The tool list shown on the home screen. OWNED BY THE ORCHESTRATOR.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolKind {
    EditPdf,
    PdfToWord,
    WordToPdf,
    PdfToJpg,
    JpgToPdf,
    PdfToPng,
    PngToPdf,
    TiffToPdf,
    PptxToPdf,
    ExcelToPdf,
    Split,
    Merge,
    Compress,
    Watermark,
    Rotate,
    Sign,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolGroup {
    Edit,
    Convert,
    Organize,
}

impl ToolKind {
    pub const ALL: [ToolKind; 16] = [
        ToolKind::EditPdf,
        ToolKind::Sign,
        ToolKind::PdfToWord,
        ToolKind::WordToPdf,
        ToolKind::PdfToJpg,
        ToolKind::JpgToPdf,
        ToolKind::PdfToPng,
        ToolKind::PngToPdf,
        ToolKind::TiffToPdf,
        ToolKind::PptxToPdf,
        ToolKind::ExcelToPdf,
        ToolKind::Split,
        ToolKind::Merge,
        ToolKind::Compress,
        ToolKind::Watermark,
        ToolKind::Rotate,
    ];

    pub fn title(self) -> &'static str {
        match self {
            ToolKind::EditPdf => "Edit PDF",
            ToolKind::PdfToWord => "PDF to Word",
            ToolKind::WordToPdf => "Word to PDF",
            ToolKind::PdfToJpg => "PDF to JPG",
            ToolKind::JpgToPdf => "JPG to PDF",
            ToolKind::PdfToPng => "PDF to PNG",
            ToolKind::PngToPdf => "PNG to PDF",
            ToolKind::TiffToPdf => "TIFF to PDF",
            ToolKind::PptxToPdf => "PowerPoint to PDF",
            ToolKind::ExcelToPdf => "Excel to PDF",
            ToolKind::Split => "Split PDF",
            ToolKind::Merge => "Merge PDF",
            ToolKind::Compress => "Compress PDF",
            ToolKind::Watermark => "Watermark PDF",
            ToolKind::Rotate => "Rotate PDF",
            ToolKind::Sign => "Sign PDF",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            ToolKind::EditPdf => "Change text, add notes, shapes and form fields",
            ToolKind::PdfToWord => "Turn a PDF into an editable .docx",
            ToolKind::WordToPdf => "Word, RTF or text documents to PDF",
            ToolKind::PdfToJpg => "Every page as a JPG image",
            ToolKind::JpgToPdf => "Combine JPG photos into one PDF",
            ToolKind::PdfToPng => "Every page as a PNG image",
            ToolKind::PngToPdf => "Combine PNG images into one PDF",
            ToolKind::TiffToPdf => "Scans and TIFF files to PDF",
            ToolKind::PptxToPdf => "Slides to PDF (needs LibreOffice)",
            ToolKind::ExcelToPdf => "Spreadsheets to PDF (needs LibreOffice)",
            ToolKind::Split => "Pull pages out into separate files",
            ToolKind::Merge => "Join several PDFs in the order you choose",
            ToolKind::Compress => "Shrink file size for email and upload",
            ToolKind::Watermark => "Stamp text across every page",
            ToolKind::Rotate => "Turn pages the right way up",
            ToolKind::Sign => "Draw or type a signature and place it",
        }
    }

    /// Short glyph used as the card icon (no icon assets needed).
    pub fn glyph(self) -> &'static str {
        match self {
            ToolKind::EditPdf => "✎",
            ToolKind::Sign => "✍",
            ToolKind::PdfToWord | ToolKind::WordToPdf => "W",
            ToolKind::PdfToJpg
            | ToolKind::JpgToPdf
            | ToolKind::PdfToPng
            | ToolKind::PngToPdf
            | ToolKind::TiffToPdf => "▣",
            ToolKind::PptxToPdf => "P",
            ToolKind::ExcelToPdf => "X",
            ToolKind::Split => "✂",
            ToolKind::Merge => "⧉",
            ToolKind::Compress => "⇲",
            ToolKind::Watermark => "≋",
            ToolKind::Rotate => "↻",
        }
    }

    pub fn group(self) -> ToolGroup {
        match self {
            ToolKind::EditPdf | ToolKind::Sign | ToolKind::Watermark => ToolGroup::Edit,
            ToolKind::Split | ToolKind::Merge | ToolKind::Compress | ToolKind::Rotate => {
                ToolGroup::Organize
            }
            _ => ToolGroup::Convert,
        }
    }

    /// File extensions the tool accepts as input (lowercase, no dot).
    pub fn accepts(self) -> &'static [&'static str] {
        match self {
            ToolKind::WordToPdf => &["docx", "doc", "rtf", "txt", "odt", "html"],
            ToolKind::JpgToPdf => &["jpg", "jpeg"],
            ToolKind::PngToPdf => &["png"],
            ToolKind::TiffToPdf => &["tif", "tiff"],
            ToolKind::PptxToPdf => &["pptx", "ppt", "odp"],
            ToolKind::ExcelToPdf => &["xlsx", "xls", "ods", "csv"],
            _ => &["pdf"],
        }
    }

    /// True when the tool takes several input files.
    pub fn multi_input(self) -> bool {
        matches!(
            self,
            ToolKind::Merge | ToolKind::JpgToPdf | ToolKind::PngToPdf | ToolKind::TiffToPdf
        )
    }

    /// Edit and Sign open the editor instead of a batch tool panel.
    pub fn opens_editor(self) -> bool {
        matches!(self, ToolKind::EditPdf | ToolKind::Sign)
    }
}
