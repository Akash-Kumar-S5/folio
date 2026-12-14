use super::{EditorView, History, toolbar};
use folio_core::{
    PdfDocument, PdfRect,
    textedit::{EditOutcome, SpanId, TextSpan},
};
use gpui::{Context, Window, point, px};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SearchHighlight {
    pub page: usize,
    pub rect: PdfRect,
}

#[derive(Clone, Debug)]
pub struct SpanReplacement {
    pub span: TextSpan,
    pub text: String,
}

#[derive(Debug)]
pub struct SpanReplacementResult {
    pub id: SpanId,
    pub outcome: Result<EditOutcome, String>,
}

fn document_bytes(document: &PdfDocument) -> Result<Vec<u8>, String> {
    toolbar::with_temporary_pdf(|path| {
        document.save(path).map_err(|error| error.to_string())?;
        std::fs::read(path).map_err(|error| error.to_string())
    })
}

fn same_location(a: &TextSpan, b: &TextSpan) -> bool {
    a.page == b.page
        && a.font.resource == b.font.resource
        && (a.rect.y - b.rect.y).abs() <= 2.
        && (a.rect.x - b.rect.x).abs() <= a.rect.w.max(b.rect.w) + 2.
}

impl EditorView {
    pub fn all_text_spans(&self) -> Result<Vec<TextSpan>, String> {
        let document = self.document.as_ref().ok_or("No document open")?;
        let mut spans = Vec::new();
        for page in 0..document.page_count() {
            spans.extend(
                document
                    .text_spans(page)
                    .map_err(|error| error.to_string())?,
            );
        }
        Ok(spans)
    }

    pub fn set_find_bar(&mut self, bar: Option<gpui::AnyView>, cx: &mut Context<Self>) {
        self.find_bar = bar;
        cx.notify();
    }

    pub fn set_search_highlights(
        &mut self,
        highlights: Vec<SearchHighlight>,
        active: Option<usize>,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let document = self.document.as_ref().ok_or("No document open")?;
        if active.is_some_and(|index| index >= highlights.len()) {
            return Err("Active search highlight is out of range".into());
        }
        for highlight in &highlights {
            let rect = highlight.rect;
            if highlight.page >= document.page_count()
                || ![rect.x, rect.y, rect.w, rect.h]
                    .into_iter()
                    .all(f32::is_finite)
                || rect.w < 0.
                || rect.h < 0.
            {
                return Err("Invalid search highlight".into());
            }
        }
        self.search_highlights = highlights;
        self.active_search_highlight = active;
        cx.notify();
        Ok(())
    }

    pub fn scroll_to_search_match(
        &mut self,
        index: usize,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let highlight = *self
            .search_highlights
            .get(index)
            .ok_or("Search highlight is out of range")?;
        let item = self
            .scroll
            .bounds_for_item(highlight.page)
            .ok_or("Page layout is not ready")?;
        let viewport = self.scroll.bounds();
        if viewport.size.height <= px(0.) {
            return Err("Page viewport is not ready".into());
        }
        let center = item.top() + px((highlight.rect.y + highlight.rect.h / 2.) * self.zoom);
        let page_width = self
            .document
            .as_ref()
            .ok_or("No document open")?
            .page_size(highlight.page)
            .map_err(|error| error.to_string())?
            .width
            * self.zoom;
        let center_x = item.left()
            + (item.size.width - px(page_width)) / 2.
            + px((highlight.rect.x + highlight.rect.w / 2.) * self.zoom);
        let offset_y = (viewport.top() + viewport.size.height / 2. - center)
            .max(-self.scroll.max_offset().y)
            .min(px(0.));
        let offset_x = (viewport.left() + viewport.size.width / 2. - center_x)
            .max(-self.scroll.max_offset().x)
            .min(px(0.));
        self.scroll.set_offset(point(offset_x, offset_y));
        self.page = highlight.page;
        self.active_search_highlight = Some(index);
        cx.notify();
        Ok(())
    }

    /// Applies valid replacements to a staged document, creating one undo step.
    /// Substitutions and stale or unsuccessful edits are reported per span.
    pub fn replace_text_spans(
        &mut self,
        replacements: Vec<SpanReplacement>,
        cx: &mut Context<Self>,
    ) -> Result<Vec<SpanReplacementResult>, String> {
        if self.text_edit.is_some() || self.signature.is_some() || self.pending_signature.is_some()
        {
            return Err("Finish or cancel the current edit before replacing text".into());
        }
        let previous = self.document_history()?;
        let History::Document { ref bytes, .. } = previous else {
            return Err("Document history is unavailable".into());
        };
        let mut working = PdfDocument::open_bytes(bytes).map_err(|error| error.to_string())?;
        let mut results: Vec<_> = replacements
            .iter()
            .map(|replacement| SpanReplacementResult {
                id: replacement.span.id.clone(),
                outcome: Err("Replacement was not processed".into()),
            })
            .collect();
        let mut order: Vec<_> = (0..replacements.len()).collect();
        order.sort_by(|&a, &b| {
            let a = &replacements[a].span.id;
            let b = &replacements[b].span.id;
            (b.page, b.stream_index, b.first_op_index).cmp(&(
                a.page,
                a.stream_index,
                a.first_op_index,
            ))
        });
        let mut seen = HashSet::new();
        let mut changed = false;
        for index in order {
            let replacement = &replacements[index];
            let original_id = &replacement.span.id;
            if !seen.insert(original_id.clone()) {
                results[index].outcome = Err("Duplicate span replacement".into());
                continue;
            }
            let current = match working.text_spans(original_id.page) {
                Ok(spans) => spans,
                Err(error) => {
                    results[index].outcome = Err(error.to_string());
                    continue;
                }
            };
            let candidates: Vec<_> = current
                .iter()
                .filter(|span| {
                    span.text == replacement.span.text && same_location(span, &replacement.span)
                })
                .collect();
            if candidates.len() != 1 {
                results[index].outcome = Err("Text span is stale or no longer exists".into());
                continue;
            }
            let current_span = candidates[0].clone();
            let id = &current_span.id;
            if replacement.text == replacement.span.text {
                results[index].outcome = Err("Replacement does not change text".into());
                continue;
            }
            match working.preview_edit(id, &replacement.text) {
                Ok(outcome) if outcome.font_preserved && outcome.substituted_chars.is_empty() => {}
                Ok(_) => {
                    results[index].outcome =
                        Err("Replacement would substitute the original font".into());
                    continue;
                }
                Err(error) => {
                    results[index].outcome = Err(error.to_string());
                    continue;
                }
            }
            let before = document_bytes(&working)?;
            let applied = working
                .edit_span(id, &replacement.text)
                .map_err(|error| error.to_string())
                .and_then(|outcome| {
                    if !outcome.font_preserved || !outcome.substituted_chars.is_empty() {
                        return Err("Replacement substituted the original font".into());
                    }
                    let spans = working
                        .text_spans(id.page)
                        .map_err(|error| error.to_string())?;
                    let before_matching = current
                        .iter()
                        .filter(|span| {
                            span.text == replacement.text && same_location(span, &current_span)
                        })
                        .count();
                    let after_matching = spans
                        .iter()
                        .filter(|span| {
                            span.text == replacement.text && same_location(span, &current_span)
                        })
                        .count();
                    if after_matching != before_matching + 1
                        || spans.iter().any(|span| {
                            span.text == current_span.text && same_location(span, &current_span)
                        })
                    {
                        return Err(
                            "Replacement could not be verified in the edited document".into()
                        );
                    }
                    Ok(outcome)
                });
            if applied.is_err() {
                working = PdfDocument::open_bytes(&before)
                    .map_err(|error| format!("Could not restore staged document: {error}"))?;
            } else {
                changed = true;
            }
            results[index].outcome = applied;
        }
        if changed {
            self.document = Some(working);
            self.record_history(previous);
            self.cache.clear();
            self.cached_scales.clear();
            self.hovered_span = None;
            self.search_highlights.clear();
            self.active_search_highlight = None;
            self.edit_badge = None;
            self.dirty = true;
            self.error = None;
            cx.notify();
        }
        Ok(results)
    }
}
