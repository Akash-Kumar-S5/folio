//! folio-core: the PDF engine. macOS only; backed by Apple PDFKit (via objc2) plus pure-Rust helpers.
//! Public API is the contract the UI codes against. Signatures are fixed by the orchestrator;
//! lane CORE implements bodies and may add private helpers/modules freely.

pub mod model;
pub mod document;
pub mod ops;
pub mod convert;

pub use document::PdfDocument;
pub use model::*;
