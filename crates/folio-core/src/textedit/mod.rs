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
                        || (advance_start
                            >= previous_advance_end
                                - (previous.font_size.max(fragment.font_size) * 0.3).max(1.0)
                            && advance_start - previous_advance_end
                                <= previous
                                    .space_advance
                                    .max(previous.font_size * 0.9)
                                    .max(3.0)))
            });
            if can_append {
                let group = groups.last_mut().expect("checked above");
                let (x_min, x_max, y_min, y_max) = fragment_bounds(&fragment);
                // A word-sized gap with no space glyph (positioned words) reads
                // as a space, as PDFKit shows it.
                let gap = text_advance_start(&fragment)
                    - (text_advance_start(&group.last) + group.last.width.max(0.0));
                if group.last.source_op_start != fragment.source_op_start
                    && gap > group.last.font_size.max(fragment.font_size) * 0.2
                    && !group.text.ends_with(char::is_whitespace)
                    && !fragment.text.starts_with(char::is_whitespace)
                {
                    group.text.push(' ');
                }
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
        // Whitespace-only runs (e.g. blank lines padded with spaces) draw
        // nothing a reader can click or edit.
        spans.retain(|span| !span.text.trim().is_empty());
        // Some producers map a glyph to a control character (Chrome maps its
        // space glyph to U+000A). Show those as spaces; edits use the raw text.
        for span in &mut spans {
            if span.text.chars().any(char::is_control) {
                let shown = span
                    .text
                    .chars()
                    .map(|c| if c.is_control() { ' ' } else { c })
                    .collect();
                let raw = std::mem::replace(&mut span.text, shown);
                self.textedit_cache.store_raw_text(span.id.clone(), raw);
            }
        }
        self.textedit_cache.store_spans(page, &spans);
        Ok(spans)
    }

    /// Effective page rotation in degrees (0, 90, 180 or 270): the nearest
    /// /Rotate on the page or its ancestors, normalised to a multiple of 90.
    pub fn page_rotation(&self, page: usize) -> Result<u16> {
        if page >= self.page_count() {
            return Err(FolioError::PageOutOfRange(page));
        }
        let parsed = self.textedit_cache.parsed(self.textedit_source_ref())?;
        let pdf = parsed.as_lopdf();
        let page_id = *pdf
            .get_pages()
            .values()
            .nth(page)
            .ok_or(FolioError::PageOutOfRange(page))?;
        let (_, _, rotation) = page_geometry(pdf, page_id)?;
        Ok(((rotation / 90) * 90) as u16)
    }

    /// Return the smallest text span under a displayed top-left point.
    /// Why `id` cannot be edited, as a sentence the UI can show (Type3 font,
    /// Form XObject, no visible text), or `None` when it is editable. Cheap:
    /// uses the cached spans and does not attempt the edit. Errors only when
    /// the span no longer exists.
    pub fn span_read_only_reason(&self, id: &SpanId) -> Result<Option<String>> {
        let span = self
            .text_spans(id.page)?
            .into_iter()
            .find(|span| span.id == *id)
            .ok_or_else(|| FolioError::Other("text span is stale or no longer exists".into()))?;
        Ok(read_only_reason(&span))
    }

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
            .map(|(_, outcome, _)| outcome)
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
        let (bytes, outcome, page_only) = self.prepare_edit(id, new_text, options)?;
        if !page_only {
            // Fonts or other pages may have changed (font objects are shared).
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
    ) -> Result<(Vec<u8>, EditOutcome, bool)> {
        // The bool is true when only the span's own page content changed
        // (direct path), so other pages' cached spans stay valid.
        if new_text.is_empty() {
            return Err(FolioError::Other("replacement text cannot be empty".into()));
        }
        if new_text.trim().is_empty() {
            // Only spaces would leave an invisible line nobody can select
            // again; removing a line is a different operation.
            return Err(FolioError::Other(
                "replacement text has no visible characters".into(),
            ));
        }
        let page_spans = self.text_spans(id.page)?;
        let span = page_spans
            .iter()
            .find(|span| span.id == *id)
            .cloned()
            .ok_or_else(|| FolioError::Other("text span is stale or no longer exists".into()))?;
        ensure_editable(&span)?;
        // harumi and our record matching work on the decoded text.
        let mut span = span;
        if let Some(raw) = self.textedit_cache.raw_text(id) {
            span.text = raw;
        }
        let layout = RewriteLayout {
            align: detect_alignment(&span, &page_spans, self.page_size(id.page)?.width),
            fit_width: options.fit_width,
        };
        // Fast, exact path: every character already has a glyph in the
        // span's font, so encode it directly and rewrite only the span's own
        // show operators (no text search, no font change).
        let parsed = self.textedit_cache.parsed(self.textedit_source_ref())?;
        let direct = encode_for_span(parsed.as_lopdf(), id.page, &span, new_text, layout);
        if let Ok(pieces) = direct.clone() {
            let edited = rewrite_span_in_place(
                self.textedit_source_ref(),
                Replacement::Pieces(pieces),
                id.page,
                &span,
                new_text,
                layout,
            )?;
            return Ok((
                edited,
                EditOutcome {
                    font_preserved: true,
                    resubset: false,
                    substituted_chars: Vec::new(),
                    substitute_font: None,
                },
                true,
            ));
        }
        let source_bytes = self.textedit_source_bytes();
        let mut bytes = materialize_identity_cid_maps(&source_bytes)?;
        // For embedded simple TrueType fonts the encoder knows exactly which
        // characters have no code (e.g. "f" drawn only inside an "fi" ligature).
        let direct_missing = match &direct {
            Err(missing)
                if !missing.is_empty()
                    && span.font.kind == FontKind::TrueType
                    && span.font.embedded =>
            {
                Some(missing.clone())
            }
            _ => None,
        };
        let missing_outlines = if let Some(missing) = direct_missing {
            missing
        } else if span.font.embedded && span.font.subset {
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
                if let Some(expanded) = expand_simple_true_type_font(
                    &bytes,
                    id.page,
                    &span.font.resource,
                    &full_font,
                    &span.text,
                    new_text,
                )? {
                    bytes = expanded;
                    simple_font_expanded = true;
                }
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
                new_text,
                layout,
            )?;
            let edited = repair_stream_lengths(&edited, id.page)?;
            let edited = std14::fix_winansi_hyphens(&edited, &span, new_text)?;
            return Ok((
                edited,
                EditOutcome {
                    font_preserved: true,
                    resubset: true,
                    substituted_chars: Vec::new(),
                    substitute_font: None,
                },
                false,
            ));
        }
        match self.harumi_stage(
            id,
            &span,
            &bytes,
            parsed.as_lopdf(),
            new_text,
            layout,
            &missing_outlines,
        ) {
            // harumi finds spans by text: when the same text is drawn
            // elsewhere, first redraw this span as text unique on the page.
            Err(FolioError::Other(message))
                if message.contains("ambiguous") || message.contains("replaced uniquely") =>
            {
                let (unique_bytes, unique_span) = make_span_unique(&bytes, id.page, &span)?
                    .ok_or_else(|| FolioError::Other(message.clone()))?;
                let unique_doc = lopdf::Document::load_mem(&unique_bytes)
                    .map_err(|error| FolioError::Other(format!("could not reopen PDF: {error}")))?;
                self.harumi_stage(
                    id,
                    &unique_span,
                    &unique_bytes,
                    &unique_doc,
                    new_text,
                    layout,
                    &missing_outlines,
                )
            }
            result => result,
        }
    }

    /// The harumi-based edit: re-subset or substitute a font, then make sure
    /// exactly the span draws `new_text`. `original` is the document `bytes`
    /// was parsed into (before harumi's changes).
    #[allow(clippy::too_many_arguments)]
    fn harumi_stage(
        &self,
        id: &SpanId,
        span: &TextSpan,
        bytes: &[u8],
        original: &lopdf::Document,
        new_text: &str,
        layout: RewriteLayout,
        missing_outlines: &[char],
    ) -> Result<(Vec<u8>, EditOutcome, bool)> {
        // First try re-subsetting the original font; if harumi cannot add
        // the glyphs (e.g. per-glyph runs it cannot find), substitute.
        let mut allow_resubset = true;
        loop {
            let mut doc = harumi::Document::from_bytes(bytes)
                .map_err(|error| FolioError::Other(format!("could not edit PDF text: {error}")))?;
            let page_number = u32::try_from(id.page + 1)
                .map_err(|_| FolioError::Other("page index is too large".into()))?;
            let outcome = if !missing_outlines.is_empty() {
                self.replace_missing_glyphs(
                    bytes,
                    &mut doc,
                    page_number,
                    span,
                    new_text,
                    missing_outlines.to_vec(),
                    allow_resubset,
                )?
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
                            missing_characters_in_subset(bytes, page_number, span, new_text)?;
                        self.replace_missing_glyphs(
                            bytes,
                            &mut doc,
                            page_number,
                            span,
                            new_text,
                            missing,
                            allow_resubset,
                        )?
                    }
                    Err(error) => {
                        return Err(FolioError::Other(format!(
                            "could not preserve the original font: {error}"
                        )));
                    }
                }
            };
            let edited = doc.save_to_bytes().map_err(|error| {
                FolioError::Other(format!("could not save edited text: {error}"))
            })?;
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
                    bytes,
                    Replacement::Harumi {
                        bytes: &edited,
                        new_text,
                        measured_width: measured_replacement_width,
                    },
                    id.page,
                    span,
                    new_text,
                    layout,
                )?
            } else if outcome.resubset {
                // harumi changed the font; make sure the span itself now draws
                // the new text (its text search misses per-glyph runs).
                let relocated = match rewrite_relocated_span(
                    original, &edited, id.page, span, new_text, layout,
                ) {
                    Ok(relocated) => relocated,
                    // harumi reported success but the font still lacks glyphs.
                    Err(_) if allow_resubset => {
                        allow_resubset = false;
                        continue;
                    }
                    Err(error) => return Err(error),
                };
                let edited = relocated.unwrap_or(edited);
                restore_resubset_unicode(original, &edited, span)?
            } else {
                edited
            };
            let edited = repair_stream_lengths(&edited, id.page)?;
            // std14.rs (P3): keep ASCII hyphens as 0x2D in WinAnsi simple fonts.
            let edited = std14::fix_winansi_hyphens(&edited, span, new_text)?;
            return Ok((edited, outcome, false));
        }
    }

    fn replace_missing_glyphs(
        &self,
        bytes: &[u8],
        doc: &mut harumi::Document,
        page_number: u32,
        span: &TextSpan,
        new_text: &str,
        missing: Vec<char>,
        allow_resubset: bool,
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
        if allow_resubset
            && original_face_available
            && is_glyf_font(&font_bytes)
            && span.font.kind == FontKind::Type0Cid
            && span.font.subset
        {
            // A glyph mapped to a control character (Chrome's space = U+000A)
            // leaves harumi without a space to draw; give it a copy where those
            // glyphs read as spaces. restore_resubset_unicode puts the original
            // mapping back afterwards.
            let mut spaced = None;
            if span.text.chars().any(char::is_control)
                && let Some(prepared) =
                    spaced_control_mappings(bytes, page_number as usize - 1, &span.font.resource)?
            {
                spaced = Some(harumi::Document::from_bytes(&prepared).map_err(|error| {
                    FolioError::Other(format!("could not reopen PDF for re-subsetting: {error}"))
                })?);
            }
            let search_text: String = if spaced.is_some() {
                span.text
                    .chars()
                    .map(|c| if c.is_control() { ' ' } else { c })
                    .collect()
            } else {
                span.text.clone()
            };
            let target = spaced.as_mut().unwrap_or(&mut *doc);
            let result = target.page(page_number).and_then(|mut page| {
                page.replace_text_resubset(&search_text, new_text, &font_bytes)
            });
            if matches!(result, Ok(1))
                && let Some(spaced) = spaced
            {
                *doc = spaced;
            }
            match result {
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

        // harumi embeds only glyf-based TrueType faces: for a CFF face (e.g.
        // Hiragino, PingFang) pick an installed TrueType face that covers the
        // new text.
        let (font_name, font_bytes) = if is_glyf_font(&font_bytes) {
            (font_name, font_bytes)
        } else {
            truetype_substitute(&span.font, new_text).ok_or_else(|| {
                FolioError::Other(format!(
                    "no installed TrueType font can draw the new text in place of '{}'",
                    span.font.base_font
                ))
            })?
        };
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

mod cache;
mod decode;
mod encode;
mod font;
mod layout;
mod paragraph;
mod parse;
mod std14;
mod write;

pub(crate) use cache::TexteditCache;
use decode::*;
use encode::*;
use font::*;
use layout::*;
pub use paragraph::{Paragraph, ParagraphAlign, ParagraphId, ParagraphOutcome};
use parse::*;
use write::*;
