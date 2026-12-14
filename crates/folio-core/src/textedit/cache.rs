//! Per-document cache for text editing: the parsed PDF (one harumi parse,
//! whose lopdf view serves our own interpreter too) and each page's spans.
//! Any change to the source bytes drops the parse; an in-place text edit
//! drops only the spans of the edited page.

use super::{SpanId, TextSpan};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

#[derive(Default)]
pub(crate) struct TexteditCache {
    parsed: Mutex<Option<Arc<harumi::Document>>>,
    spans: Mutex<HashMap<usize, Vec<TextSpan>>>,
    /// Decoded text of spans whose shown text was normalised (control
    /// characters from a producer's ToUnicode shown as spaces).
    raw_text: Mutex<HashMap<SpanId, String>>,
}

impl TexteditCache {
    /// The parsed source, parsing `bytes` on first use.
    pub(crate) fn parsed(&self, bytes: &[u8]) -> crate::Result<Arc<harumi::Document>> {
        let mut slot = self.parsed.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(parsed) = slot.as_ref() {
            return Ok(parsed.clone());
        }
        let parsed = Arc::new(harumi::Document::from_bytes(bytes).map_err(|error| {
            crate::FolioError::Other(format!("could not parse PDF text: {error}"))
        })?);
        *slot = Some(parsed.clone());
        Ok(parsed)
    }

    pub(crate) fn spans(&self, page: usize) -> Option<Vec<TextSpan>> {
        self.spans
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&page)
            .cloned()
    }

    pub(crate) fn store_spans(&self, page: usize, spans: &[TextSpan]) {
        self.spans
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(page, spans.to_vec());
    }

    pub(crate) fn store_raw_text(&self, id: SpanId, text: String) {
        self.raw_text
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id, text);
    }

    pub(crate) fn raw_text(&self, id: &SpanId) -> Option<String> {
        self.raw_text
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
            .cloned()
    }

    /// The source bytes changed in unknown ways.
    pub(crate) fn clear(&self) {
        *self.parsed.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.spans.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.raw_text
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }

    /// Only `page`'s content changed (fonts and other pages are untouched).
    pub(crate) fn invalidate_page(&self, page: usize) {
        *self.parsed.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.spans
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&page);
        self.raw_text
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|id, _| id.page != page);
    }
}
