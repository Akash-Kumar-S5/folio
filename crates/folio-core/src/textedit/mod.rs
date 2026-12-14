//! In-place editing of existing PDF text using the font codes already used by
//! the page content stream.

use crate::{Color, FolioError, PdfDocument, PdfRect, Result};
use harumi::TextFragment;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SpanId {
    pub page: usize,
    pub stream_index: usize,
    pub first_op_index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontKind {
    Type1,
    TrueType,
    Type0Cid,
    Type3,
    Std14,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpanFont {
    pub resource: String,
    pub base_font: String,
    pub family: String,
    pub bold: bool,
    pub italic: bool,
    pub monospace: bool,
    pub serif: bool,
    pub kind: FontKind,
    pub embedded: bool,
    pub subset: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextSpan {
    pub id: SpanId,
    pub page: usize,
    pub text: String,
    pub rect: PdfRect,
    pub baseline: f32,
    pub font: SpanFont,
    pub size: f32,
    pub color: Color,
}

/// Options for `edit_span_with` / `preview_edit_with`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditOptions {
    /// Squeeze or stretch the new text to the original line width with `Tz`.
    /// Off by default: the line keeps its natural width and its anchor.
    pub fit_width: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditOutcome {
    pub font_preserved: bool,
    pub resubset: bool,
    pub substituted_chars: Vec<char>,
    pub substitute_font: Option<String>,
}

impl PdfDocument {
    /// Extract original-font spans from page content streams.
    pub fn text_spans(&self, page: usize) -> Result<Vec<TextSpan>> {
        if page >= self.page_count() {
            return Err(FolioError::PageOutOfRange(page));
        }
        if let Some(spans) = self.textedit_cache.spans(page) {
            return Ok(spans);
        }
        let harumi_doc = self.textedit_cache.parsed(self.textedit_source_ref())?;
        let pdf = harumi_doc.as_lopdf();
        let pages = pdf.get_pages();
        let page_id = *pages
            .values()
            .nth(page)
            .ok_or(FolioError::PageOutOfRange(page))?;
        let (page_width, page_height, rotation) = page_geometry(pdf, page_id)?;
        let font_map = page_font_map(pdf, page_id)?;
        let fragments = harumi_doc
            .extract_text_runs(page as u32 + 1)
            .map_err(|error| FolioError::Other(format!("could not extract PDF text: {error}")))?;

        let mut groups: Vec<SpanGroup> = Vec::new();
        let mut text_colors = TextColors::default();
        for mut fragment in fragments {
            if fragment.text.is_empty()
                || fragment.invisible
                || fragment.source_stream.is_none()
                || fragment.source_op_start.is_none()
                || fragment.source_xobject.is_some()
            {
                continue;
            }
            if let Some(color) = text_colors.color(pdf, page_id, &fragment) {
                fragment.color = color;
            }
            let can_append = groups.last().is_some_and(|group| {
                let previous = &group.last;
                let vertical = is_vertical_text(previous);
                let same_baseline = if vertical {
                    (previous.x - fragment.x).abs()
                        <= (previous.font_size.max(fragment.font_size) * 0.22).max(1.5)
                } else {
                    (previous.y - fragment.y).abs()
                        <= (previous.font_size.max(fragment.font_size) * 0.22).max(1.5)
                };
                let advance_start = text_advance_start(&fragment);
                let previous_advance_end = text_advance_start(previous) + previous.width.max(0.0);
                let same_show_op = previous.source_op_start == fragment.source_op_start;
                previous.source_stream == fragment.source_stream
                    && previous.font_name == fragment.font_name
                    && same_baseline
                    && (previous.rotation_degrees - fragment.rotation_degrees).abs() < 1.0
                    && previous.color == fragment.color
                    && (previous.font_size - fragment.font_size).abs() < 0.1
                    && (same_show_op
                        || (advance_start >= previous_advance_end - 1.0
                            && advance_start - previous_advance_end
                                <= previous
                                    .space_advance
                                    .max(previous.font_size * 0.9)
                                    .max(3.0)))
            });
            if can_append {
                let group = groups.last_mut().expect("checked above");
                let (x_min, x_max, y_min, y_max) = fragment_bounds(&fragment);
                group.text.push_str(&fragment.text);
                group.x_min = group.x_min.min(x_min);
                group.x_max = group.x_max.max(x_max);
                group.y_min = group.y_min.min(y_min);
                group.y_max = group.y_max.max(y_max);
                group.last = fragment;
            } else {
                let (x_min, x_max, y_min, y_max) = fragment_bounds(&fragment);
                groups.push(SpanGroup {
                    x_min,
                    x_max,
                    y_min,
                    y_max,
                    first: fragment.clone(),
                    last: fragment.clone(),
                    text: fragment.text.clone(),
                });
            }
        }

        let mut spans = Vec::with_capacity(groups.len());
        for group in groups {
            let fragment = &group.first;
            let stream_index = fragment.source_stream.unwrap();
            let first_op_index = fragment.source_op_start.unwrap();
            let (base_font, family, kind, embedded, subset) = font_map
                .get(&fragment.font_name)
                .cloned()
                .unwrap_or_else(|| {
                    let base = fragment.base_font.clone();
                    (
                        base.clone(),
                        if fragment.font_family.is_empty() {
                            family_name(&base)
                        } else {
                            fragment.font_family.clone()
                        },
                        FontKind::Type1,
                        false,
                        base.contains('+'),
                    )
                });
            let (display_x, display_y, display_w, display_h, display_baseline) =
                displayed_bounds(&group, page_width, page_height, rotation, fragment);
            let color = fragment.color;
            let rect = PdfRect::new(display_x, display_y, display_w.max(1.0), display_h.max(1.0));
            spans.push(TextSpan {
                id: SpanId {
                    page,
                    stream_index,
                    first_op_index,
                },
                page,
                text: group.text.trim_end().to_owned(),
                rect,
                baseline: display_baseline,
                font: SpanFont {
                    resource: fragment.font_name.clone(),
                    base_font,
                    family: family.clone(),
                    bold: fragment.is_bold,
                    italic: fragment.is_italic,
                    monospace: is_monospace(&family),
                    serif: is_serif(&family),
                    kind,
                    embedded,
                    subset,
                },
                size: fragment.font_size,
                color: Color {
                    r: channel(color[0]),
                    g: channel(color[1]),
                    b: channel(color[2]),
                    a: channel(fragment.opacity),
                },
            });
        }
        let native_runs = self.text_runs(page)?;
        // Each PDFKit run backs at most one span; among runs with the same
        // text, take the one nearest the span's own position, so repeated
        // strings keep their own rectangles.
        let mut used = vec![false; native_runs.len()];
        for span in &mut spans {
            let centre = |rect: &PdfRect| (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
            let (sx, sy) = centre(&span.rect);
            let nearest = native_runs
                .iter()
                .enumerate()
                .filter(|(index, run)| {
                    !used[*index]
                        && run.text.trim() == span.text.trim()
                        && run.rect.w > 0.0
                        && run.rect.h > 0.0
                })
                .min_by(|(_, a), (_, b)| {
                    let distance = |rect: &PdfRect| {
                        let (x, y) = centre(rect);
                        (x - sx).powi(2) + (y - sy).powi(2)
                    };
                    distance(&a.rect).total_cmp(&distance(&b.rect))
                });
            if let Some((index, run)) = nearest {
                used[index] = true;
                span.rect = run.rect;
                span.baseline = run.rect.y + run.rect.h;
            }
        }
        // P3 (parse.rs): true baselines, per-code decoding, Form XObject spans.
        refine_spans(
            &pdf,
            page_id,
            page,
            page_width,
            page_height,
            rotation,
            &mut spans,
        );
        spans.sort_by(|a, b| {
            a.rect
                .y
                .total_cmp(&b.rect.y)
                .then_with(|| a.rect.x.total_cmp(&b.rect.x))
        });
        self.textedit_cache.store_spans(page, &spans);
        Ok(spans)
    }

    /// Return the smallest text span under a displayed top-left point.
    pub fn span_at(&self, page: usize, x: f32, y: f32) -> Result<Option<TextSpan>> {
        Ok(self
            .text_spans(page)?
            .into_iter()
            .filter(|span| span.rect.contains(x, y))
            .min_by(|a, b| (a.rect.w * a.rect.h).total_cmp(&(b.rect.w * b.rect.h))))
    }

    /// Validate an edit without changing this document (no fit-to-width).
    pub fn preview_edit(&self, id: &SpanId, new_text: &str) -> Result<EditOutcome> {
        self.preview_edit_with(id, new_text, EditOptions::default())
    }

    /// Validate an edit with explicit options, without changing this document.
    pub fn preview_edit_with(
        &self,
        id: &SpanId,
        new_text: &str,
        options: EditOptions,
    ) -> Result<EditOutcome> {
        self.prepare_edit(id, new_text, options)
            .map(|(_, outcome)| outcome)
    }

    /// Replace a text span in its content stream and reload PDFKit from the
    /// edited bytes. The line keeps its natural width (no fit-to-width) and
    /// its left, centre or right anchor.
    pub fn edit_span(&mut self, id: &SpanId, new_text: &str) -> Result<EditOutcome> {
        self.edit_span_with(id, new_text, EditOptions::default())
    }

    /// `edit_span` with explicit options, e.g. `fit_width` to squeeze or
    /// stretch the new text to the original width with `Tz`.
    pub fn edit_span_with(
        &mut self,
        id: &SpanId,
        new_text: &str,
        options: EditOptions,
    ) -> Result<EditOutcome> {
        let (bytes, outcome) = self.prepare_edit(id, new_text, options)?;
        if outcome.resubset || outcome.substitute_font.is_some() {
            // Font objects changed and may be shared with other pages.
            self.reload_from_pdf_bytes(&bytes)?;
        } else {
            self.reload_after_page_edit(&bytes, id.page)?;
        }
        Ok(outcome)
    }

    fn prepare_edit(
        &self,
        id: &SpanId,
        new_text: &str,
        options: EditOptions,
    ) -> Result<(Vec<u8>, EditOutcome)> {
        if new_text.is_empty() {
            return Err(FolioError::Other("replacement text cannot be empty".into()));
        }
        let page_spans = self.text_spans(id.page)?;
        let span = page_spans
            .iter()
            .find(|span| span.id == *id)
            .cloned()
            .ok_or_else(|| FolioError::Other("text span is stale or no longer exists".into()))?;
        ensure_editable(&span)?;
        let layout = RewriteLayout {
            align: detect_alignment(&span, &page_spans, self.page_size(id.page)?.width),
            fit_width: options.fit_width,
        };
        let source_bytes = self.textedit_source_bytes();
        let mut bytes = materialize_identity_cid_maps(&source_bytes)?;
        let missing_outlines = if span.font.embedded && span.font.subset {
            embedded_font_bytes(&bytes, id.page, &span.font.resource)
                .map(|font_data| {
                    let mut missing = Vec::new();
                    for character in new_text.chars() {
                        if !span.text.contains(character)
                            && !harumi::font_covers_char(&font_data, character)
                            && !missing.contains(&character)
                        {
                            missing.push(character);
                        }
                    }
                    missing
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut simple_font_expanded = false;
        if !missing_outlines.is_empty() && span.font.kind == FontKind::TrueType {
            if let Some((_, full_font)) = installed_font(&span.font, true)
                && missing_outlines
                    .iter()
                    .all(|character| harumi::font_covers_char(&full_font, *character))
            {
                bytes = expand_simple_true_type_font(
                    &bytes,
                    id.page,
                    &span.font.resource,
                    &full_font,
                    &span.text,
                    new_text,
                )?;
                simple_font_expanded = true;
            }
        }
        if simple_font_expanded {
            // The font now has a glyph and a code for every new character:
            // encode directly and rewrite exactly the span's show operators.
            let codes = encode_simple_font_text(&bytes, id.page, &span.font.resource, new_text)?;
            let edited = rewrite_span_in_place(
                &bytes,
                Replacement::Codes(codes),
                id.page,
                &span,
                layout,
            )?;
            let edited = repair_stream_lengths(&edited)?;
            let edited = std14::fix_winansi_hyphens(&edited, &span, new_text)?;
            return Ok((
                edited,
                EditOutcome {
                    font_preserved: true,
                    resubset: true,
                    substituted_chars: Vec::new(),
                    substitute_font: None,
                },
            ));
        }
        let mut doc = harumi::Document::from_bytes(&bytes)
            .map_err(|error| FolioError::Other(format!("could not edit PDF text: {error}")))?;
        let page_number = u32::try_from(id.page + 1)
            .map_err(|_| FolioError::Other("page index is too large".into()))?;
        let outcome = if !missing_outlines.is_empty() {
            self.replace_missing_glyphs(&mut doc, page_number, &span, new_text, missing_outlines)?
        } else {
            match doc
                .page(page_number)
                .and_then(|mut page| page.replace_text_preserve_font(&span.text, new_text))
            {
                Ok(1) => EditOutcome {
                    font_preserved: true,
                    resubset: false,
                    substituted_chars: Vec::new(),
                    substitute_font: None,
                },
                Ok(0) => {
                    return Err(FolioError::Other(
                        "the selected text could not be matched in its content stream".into(),
                    ));
                }
                Ok(replaced) => {
                    return Err(FolioError::Other(format!(
                        "the selected text is ambiguous ({replaced} identical occurrences)"
                    )));
                }
                Err(harumi::Error::FontCharNotMapped { .. }) => {
                    let missing =
                        missing_characters_in_subset(&bytes, page_number, &span, new_text)?;
                    self.replace_missing_glyphs(&mut doc, page_number, &span, new_text, missing)?
                }
                Err(error) => {
                    return Err(FolioError::Other(format!(
                        "could not preserve the original font: {error}"
                    )));
                }
            }
        };
        let edited = doc
            .save_to_bytes()
            .map_err(|error| FolioError::Other(format!("could not save edited text: {error}")))?;
        let measured_replacement_width = doc
            .extract_text_runs(page_number)
            .ok()
            .map(|runs| {
                runs.iter()
                    .filter(|run| run.text.trim_end() == new_text.trim())
                    .map(|run| run.width)
                    .sum::<f32>()
            })
            .unwrap_or(0.0);
        let edited = if outcome.font_preserved && !outcome.resubset {
            rewrite_span_in_place(
                &bytes,
                Replacement::Harumi {
                    bytes: &edited,
                    new_text,
                    measured_width: measured_replacement_width,
                },
                id.page,
                &span,
                layout,
            )?
        } else {
            edited
        };
        let edited = repair_stream_lengths(&edited)?;
        // std14.rs (P3): keep ASCII hyphens as 0x2D in WinAnsi simple fonts.
        let edited = std14::fix_winansi_hyphens(&edited, &span, new_text)?;
        Ok((edited, outcome))
    }

    fn replace_missing_glyphs(
        &self,
        doc: &mut harumi::Document,
        page_number: u32,
        span: &TextSpan,
        new_text: &str,
        missing: Vec<char>,
    ) -> Result<EditOutcome> {
        let exact_font = installed_font(&span.font, true);
        let original_face_available = exact_font.is_some();
        let (font_name, font_bytes) = exact_font
            .or_else(|| installed_font(&span.font, false))
            .ok_or_else(|| {
                FolioError::Other(format!(
                    "font '{}' is missing required glyphs and no suitable installed font was found",
                    span.font.base_font
                ))
            })?;
        if original_face_available && span.font.kind == FontKind::Type0Cid && span.font.subset {
            match doc
                .page(page_number)
                .and_then(|mut page| page.replace_text_resubset(&span.text, new_text, &font_bytes))
            {
                Ok(1) => {
                    return Ok(EditOutcome {
                        font_preserved: true,
                        resubset: true,
                        substituted_chars: Vec::new(),
                        substitute_font: None,
                    });
                }
                Ok(0) => {
                    return Err(FolioError::Other(
                        "the selected text could not be matched for font re-subsetting".into(),
                    ));
                }
                Ok(count) => {
                    return Err(FolioError::Other(format!(
                        "the selected text is ambiguous ({count} identical occurrences)"
                    )));
                }
                Err(_) => {}
            }
        }

        // Simple TrueType subsets cannot currently be expanded in place by the
        // re-subsetter. Embed the full installed face so all replacement glyphs
        // have outlines and retain the closest original family/style.
        let font = doc.embed_font(&font_bytes).map_err(|error| {
            FolioError::Other(format!("could not load substitute font: {error}"))
        })?;
        let replaced = doc
            .page(page_number)
            .and_then(|mut page| page.replace_text(&span.text, new_text, font))
            .map_err(|error| {
                FolioError::Other(format!("could not substitute missing glyphs: {error}"))
            })?;
        if replaced != 1 {
            return Err(FolioError::Other(format!(
                "the selected text could not be replaced uniquely ({replaced} matches)"
            )));
        }
        Ok(EditOutcome {
            font_preserved: false,
            resubset: false,
            substituted_chars: missing,
            substitute_font: Some(font_name),
        })
    }
}

mod decode;
mod encode;
mod font;
mod layout;
mod cache;
mod paragraph;
mod parse;
mod std14;
mod write;

use decode::*;
use encode::*;
use font::*;
use layout::*;
pub(crate) use cache::TexteditCache;
pub use paragraph::{Paragraph, ParagraphAlign, ParagraphId, ParagraphOutcome};
use parse::*;
use write::*;
