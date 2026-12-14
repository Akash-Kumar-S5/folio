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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditOutcome {
    pub font_preserved: bool,
    pub resubset: bool,
    pub substituted_chars: Vec<char>,
    pub substitute_font: Option<String>,
}

#[derive(Clone)]
struct SpanGroup {
    first: TextFragment,
    last: TextFragment,
    text: String,
    x_min: f32,
    x_max: f32,
    y_min: f32,
    y_max: f32,
}

impl PdfDocument {
    /// Extract original-font spans from page content streams.
    pub fn text_spans(&self, page: usize) -> Result<Vec<TextSpan>> {
        if page >= self.page_count() {
            return Err(FolioError::PageOutOfRange(page));
        }
        let bytes = self.textedit_source_bytes();
        let pdf = lopdf::Document::load_mem(&bytes)
            .map_err(|error| FolioError::Other(format!("could not parse PDF text: {error}")))?;
        let pages = pdf.get_pages();
        let page_id = *pages
            .values()
            .nth(page)
            .ok_or(FolioError::PageOutOfRange(page))?;
        let (page_width, page_height, rotation) = page_geometry(&pdf, page_id)?;
        let font_map = page_font_map(&pdf, page_id)?;
        let harumi_doc = harumi::Document::from_bytes(&bytes)
            .map_err(|error| FolioError::Other(format!("could not extract PDF text: {error}")))?;
        let fragments = harumi_doc
            .extract_text_runs(page as u32 + 1)
            .map_err(|error| FolioError::Other(format!("could not extract PDF text: {error}")))?;

        let mut groups: Vec<SpanGroup> = Vec::new();
        for mut fragment in fragments {
            if fragment.text.is_empty()
                || fragment.invisible
                || fragment.source_stream.is_none()
                || fragment.source_op_start.is_none()
                || fragment.source_xobject.is_some()
            {
                continue;
            }
            if let Some(color) = source_text_color(&pdf, page_id, &fragment) {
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
        for span in &mut spans {
            if let Some(run) = native_runs.iter().find(|run| {
                run.text.trim() == span.text.trim() && run.rect.w > 0.0 && run.rect.h > 0.0
            }) {
                span.rect = run.rect;
                span.baseline = run.rect.y + run.rect.h;
            }
        }
        spans.sort_by(|a, b| {
            a.rect
                .y
                .total_cmp(&b.rect.y)
                .then_with(|| a.rect.x.total_cmp(&b.rect.x))
        });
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

    /// Validate an edit without changing this document.
    pub fn preview_edit(&self, id: &SpanId, new_text: &str) -> Result<EditOutcome> {
        self.prepare_edit(id, new_text).map(|(_, outcome)| outcome)
    }

    /// Replace a text span in its content stream and reload PDFKit from the edited bytes.
    pub fn edit_span(&mut self, id: &SpanId, new_text: &str) -> Result<EditOutcome> {
        let (bytes, outcome) = self.prepare_edit(id, new_text)?;
        self.reload_from_pdf_bytes(&bytes)?;
        Ok(outcome)
    }

    fn prepare_edit(&self, id: &SpanId, new_text: &str) -> Result<(Vec<u8>, EditOutcome)> {
        if new_text.is_empty() {
            return Err(FolioError::Other("replacement text cannot be empty".into()));
        }
        let span = self
            .text_spans(id.page)?
            .into_iter()
            .find(|span| span.id == *id)
            .ok_or_else(|| FolioError::Other("text span is stale or no longer exists".into()))?;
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
        let mut doc = harumi::Document::from_bytes(&bytes)
            .map_err(|error| FolioError::Other(format!("could not edit PDF text: {error}")))?;
        let page_number = u32::try_from(id.page + 1)
            .map_err(|_| FolioError::Other("page index is too large".into()))?;
        let outcome = if simple_font_expanded {
            let replaced = doc
                .page(page_number)
                .and_then(|mut page| page.replace_text_preserve_font(&span.text, new_text))
                .map_err(|error| {
                    FolioError::Other(format!(
                        "could not re-subset the original TrueType font: {error}"
                    ))
                })?;
            if replaced != 1 {
                return Err(FolioError::Other(format!(
                    "the selected text could not be re-subset uniquely ({replaced} matches)"
                )));
            }
            EditOutcome {
                font_preserved: true,
                resubset: true,
                substituted_chars: Vec::new(),
                substitute_font: None,
            }
        } else if !missing_outlines.is_empty() {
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
        let edited = repair_stream_lengths(&edited)?;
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

fn missing_characters_in_subset(
    bytes: &[u8],
    page_number: u32,
    span: &TextSpan,
    new_text: &str,
) -> Result<Vec<char>> {
    let mut missing = Vec::new();
    for character in new_text.chars() {
        if missing.contains(&character) {
            continue;
        }
        let mut doc = harumi::Document::from_bytes(bytes)
            .map_err(|error| FolioError::Other(format!("could not inspect PDF font: {error}")))?;
        let result = doc.page(page_number).and_then(|mut page| {
            page.replace_text_preserve_font(&span.text, &character.to_string())
        });
        if matches!(result, Err(harumi::Error::FontCharNotMapped { .. })) {
            missing.push(character);
        }
    }
    Ok(missing)
}

#[cfg(target_os = "macos")]
fn installed_font(font: &SpanFont, exact_only: bool) -> Option<(String, Vec<u8>)> {
    use objc2_core_foundation::{CFString, CFURL, CFURLPathStyle};
    use objc2_core_text::{CTFontDescriptor, kCTFontNameAttribute, kCTFontURLAttribute};

    let plain = font
        .base_font
        .split('+')
        .next_back()
        .unwrap_or(&font.base_font);
    let style = match (font.bold, font.italic) {
        (true, true) => "BoldItalic",
        (true, false) => "Bold",
        (false, true) => "Italic",
        (false, false) => "",
    };
    let mut names = vec![plain.to_owned(), font.family.clone()];
    if !style.is_empty() {
        names.push(format!("{}-{style}", font.family));
    }
    if !exact_only {
        let fallbacks: &[&str] = if font.monospace {
            &["Menlo", "Courier"]
        } else if font.serif {
            &["Times New Roman", "Georgia", "Times-Roman"]
        } else {
            &["Helvetica", "Arial"]
        };
        for fallback in fallbacks {
            names.push(if style.is_empty() {
                (*fallback).to_owned()
            } else {
                format!("{fallback}-{style}")
            });
        }
    }
    names.dedup();

    for name in names {
        let cf_name = CFString::from_str(&name);
        let descriptor = unsafe { CTFontDescriptor::with_name_and_size(&cf_name, 12.0) };
        let url_value = unsafe { descriptor.attribute(kCTFontURLAttribute) }?;
        let url = url_value.downcast_ref::<CFURL>()?;
        let path = url
            .file_system_path(CFURLPathStyle::CFURLPOSIXPathStyle)?
            .to_string();
        let extension = std::path::Path::new(&path)
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if extension != "ttf" && extension != "otf" && extension != "ttc" {
            continue;
        }
        let ps_name = unsafe { descriptor.attribute(kCTFontNameAttribute) }
            .and_then(|value| value.downcast_ref::<CFString>().map(ToString::to_string))
            .unwrap_or(name);
        let bytes = if extension == "ttc" {
            coretext_font_data(&ps_name)?
        } else {
            std::fs::read(&path).ok()?
        };
        return Some((ps_name, bytes));
    }
    None
}

#[cfg(target_os = "macos")]
fn coretext_font_data(postscript_name: &str) -> Option<Vec<u8>> {
    use objc2_core_foundation::CFString;
    use objc2_core_text::{CTFont, CTFontTableOptions};
    use std::collections::BTreeMap;

    let name = CFString::from_str(postscript_name);
    let font = unsafe { CTFont::with_name(&name, 12.0, std::ptr::null()) };
    let tables = unsafe { font.available_tables(CTFontTableOptions::NoOptions) }?;
    let mut table_data: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
    for index in 0..tables.count() {
        let tag = unsafe { tables.value_at_index(index) } as usize as u32;
        let Some(data) = (unsafe { font.table(tag, CTFontTableOptions::NoOptions) }) else {
            continue;
        };
        let length = usize::try_from(data.length()).ok()?;
        if length > 64 * 1024 * 1024 {
            return None;
        }
        let ptr = data.byte_ptr();
        if ptr.is_null() {
            return None;
        }
        let bytes = unsafe { std::slice::from_raw_parts(ptr, length) }.to_vec();
        table_data.insert(tag, bytes);
    }
    build_sfnt(table_data)
}

#[cfg(target_os = "macos")]
fn build_sfnt(mut tables: std::collections::BTreeMap<u32, Vec<u8>>) -> Option<Vec<u8>> {
    fn checksum(bytes: &[u8]) -> u32 {
        bytes.chunks(4).fold(0u32, |sum, chunk| {
            let mut word = [0u8; 4];
            word[..chunk.len()].copy_from_slice(chunk);
            sum.wrapping_add(u32::from_be_bytes(word))
        })
    }
    let head_tag = u32::from_be_bytes(*b"head");
    let head = tables.get_mut(&head_tag)?;
    if head.len() < 12 {
        return None;
    }
    head[8..12].fill(0);
    let num_tables = u16::try_from(tables.len()).ok()?;
    let max_power = 1u16 << (15 - num_tables.leading_zeros() as u16);
    let search_range = max_power.checked_mul(16)?;
    let entry_selector = max_power.trailing_zeros() as u16;
    let range_shift = num_tables.checked_mul(16)?.checked_sub(search_range)?;
    let directory_len = usize::from(num_tables).checked_mul(16)?;
    let mut output = vec![0u8; 12 + directory_len];
    output[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
    output[4..6].copy_from_slice(&num_tables.to_be_bytes());
    output[6..8].copy_from_slice(&search_range.to_be_bytes());
    output[8..10].copy_from_slice(&entry_selector.to_be_bytes());
    output[10..12].copy_from_slice(&range_shift.to_be_bytes());
    let mut head_offset = 0usize;
    for (index, (tag, data)) in tables.iter().enumerate() {
        let offset = output.len();
        let padded_len = (data.len() + 3) & !3;
        let directory = 12 + index * 16;
        output[directory..directory + 4].copy_from_slice(&tag.to_be_bytes());
        output[directory + 4..directory + 8].copy_from_slice(&checksum(data).to_be_bytes());
        output[directory + 8..directory + 12]
            .copy_from_slice(&u32::try_from(offset).ok()?.to_be_bytes());
        output[directory + 12..directory + 16]
            .copy_from_slice(&u32::try_from(data.len()).ok()?.to_be_bytes());
        if *tag == head_tag {
            head_offset = offset;
        }
        output.extend_from_slice(data);
        output.resize(offset + padded_len, 0);
    }
    let adjustment = 0xB1B0_AFBAu32.wrapping_sub(checksum(&output));
    output[head_offset + 8..head_offset + 12].copy_from_slice(&adjustment.to_be_bytes());
    Some(output)
}

#[cfg(not(target_os = "macos"))]
fn installed_font(_font: &SpanFont, _exact_only: bool) -> Option<(String, Vec<u8>)> {
    None
}

fn channel(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn source_text_color(
    pdf: &lopdf::Document,
    page_id: lopdf::ObjectId,
    fragment: &TextFragment,
) -> Option<[f32; 3]> {
    let stream_index = fragment.source_stream?;
    let target_offset = fragment.source_op_start?;
    let stream_id = *pdf.get_page_contents(page_id).get(stream_index)?;
    let stream = pdf.get_object(stream_id).ok()?.as_stream().ok()?;
    let data = stream.decompressed_content().ok()?;
    let mut color = [0.0f32; 3];
    let mut stack = Vec::new();
    let mut operands = Vec::<f32>::new();
    for (offset, token) in pdf_operator_tokens(&data) {
        if offset >= target_offset {
            break;
        }
        match token.as_str() {
            "q" => stack.push(color),
            "Q" => {
                if let Some(saved) = stack.pop() {
                    color = saved;
                }
            }
            "rg" if operands.len() >= 3 => {
                color = [
                    operands[operands.len() - 3],
                    operands[operands.len() - 2],
                    operands[operands.len() - 1],
                ];
                operands.clear();
            }
            "sc" | "scn" if operands.len() >= 3 => {
                let count = operands.len();
                color = [
                    operands[count - 3],
                    operands[count - 2],
                    operands[count - 1],
                ];
                operands.clear();
            }
            "g" if !operands.is_empty() => {
                let gray = *operands.last()?;
                color = [gray; 3];
                operands.clear();
            }
            "k" if operands.len() >= 4 => {
                let offset = operands.len() - 4;
                let (c, m, y, k) = (
                    operands[offset],
                    operands[offset + 1],
                    operands[offset + 2],
                    operands[offset + 3],
                );
                color = [
                    1.0 - (c + k).min(1.0),
                    1.0 - (m + k).min(1.0),
                    1.0 - (y + k).min(1.0),
                ];
                operands.clear();
            }
            operator
                if operator
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '+') =>
            {
                if let Ok(value) = operator.parse::<f32>() {
                    operands.push(value);
                }
            }
            _ => operands.clear(),
        }
    }
    Some(color)
}

fn pdf_operator_tokens(data: &[u8]) -> Vec<(usize, String)> {
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < data.len() {
        match data[index] {
            byte if byte.is_ascii_whitespace() => index += 1,
            b'%' => {
                while index < data.len() && data[index] != b'\n' && data[index] != b'\r' {
                    index += 1;
                }
            }
            b'(' => {
                index += 1;
                let mut depth = 1usize;
                while index < data.len() && depth > 0 {
                    match data[index] {
                        b'\\' => index = (index + 2).min(data.len()),
                        b'(' => {
                            depth += 1;
                            index += 1;
                        }
                        b')' => {
                            depth -= 1;
                            index += 1;
                        }
                        _ => index += 1,
                    }
                }
            }
            b'<' if data.get(index + 1) == Some(&b'<') => index += 2,
            b'<' => {
                index += 1;
                while index < data.len() && data[index] != b'>' {
                    index += 1;
                }
                index = (index + 1).min(data.len());
            }
            b'/' => {
                index += 1;
                while index < data.len() && !is_pdf_delimiter(data[index]) {
                    index += 1;
                }
            }
            byte if is_pdf_delimiter(byte) => index += 1,
            _ => {
                let start = index;
                while index < data.len() && !is_pdf_delimiter(data[index]) {
                    index += 1;
                }
                if let Ok(token) = std::str::from_utf8(&data[start..index]) {
                    tokens.push((start, token.to_owned()));
                }
            }
        }
    }
    tokens
}

fn is_pdf_delimiter(byte: u8) -> bool {
    byte.is_ascii_whitespace() || b"()<>[]{}/%".contains(&byte)
}

fn family_name(base_font: &str) -> String {
    let name = base_font.split('+').next_back().unwrap_or(base_font);
    let lower = name.to_ascii_lowercase();
    let mut end = name.len();
    for suffix in [
        "-bolditalic",
        "-boldoblique",
        "-semibolditalic",
        "-semibold",
        "-demibold",
        "-extrabold",
        "-italic",
        "-oblique",
        "-bold",
        "-black",
        "-heavy",
        "-regular",
        "-medium",
        "-light",
        "-roman",
    ] {
        if let Some(index) = lower.find(suffix) {
            end = end.min(index);
        }
    }
    name[..end].to_owned()
}

fn is_monospace(family: &str) -> bool {
    let family = family.to_ascii_lowercase();
    ["mono", "courier", "menlo", "consolas", "typewriter"]
        .iter()
        .any(|s| family.contains(s))
}

fn is_serif(family: &str) -> bool {
    let family = family.to_ascii_lowercase();
    [
        "times",
        "georgia",
        "garamond",
        "baskerville",
        "palatino",
        "bodoni",
        "minion",
        "cambria",
        "didot",
        "bookman",
        "serif",
    ]
    .iter()
    .any(|s| family.contains(s))
}

fn page_geometry(pdf: &lopdf::Document, page_id: lopdf::ObjectId) -> Result<(f32, f32, i32)> {
    let mut id = page_id;
    let mut box_values = None;
    let mut rotation = 0;
    for _ in 0..32 {
        let dictionary = pdf
            .get_object(id)
            .and_then(lopdf::Object::as_dict)
            .map_err(|error| FolioError::Other(error.to_string()))?;
        if box_values.is_none() {
            if let Ok(value) = dictionary.get(b"MediaBox") {
                let value = resolve(pdf, value);
                if let Some(Ok(values)) = value.map(lopdf::Object::as_array) {
                    if values.len() >= 4 {
                        let n = |index: usize| number(&values[index]);
                        box_values = Some((n(0), n(1), n(2), n(3)));
                    }
                }
            }
        }
        if rotation == 0 {
            rotation = dictionary
                .get(b"Rotate")
                .ok()
                .and_then(|value| value.as_i64().ok())
                .unwrap_or(0) as i32;
        }
        match dictionary
            .get(b"Parent")
            .and_then(lopdf::Object::as_reference)
        {
            Ok(parent) => id = parent,
            Err(_) => break,
        }
    }
    let (x0, y0, x1, y1) = box_values.unwrap_or((0.0, 0.0, 612.0, 792.0));
    Ok(((x1 - x0).abs(), (y1 - y0).abs(), rotation.rem_euclid(360)))
}

fn is_vertical_text(fragment: &TextFragment) -> bool {
    (fragment.rotation_degrees.abs() % 180.0 - 90.0).abs() < 1.0
}

fn text_advance_start(fragment: &TextFragment) -> f32 {
    if is_vertical_text(fragment) && fragment.rotation_degrees.rem_euclid(360.0) < 180.0 {
        -fragment.y
    } else if is_vertical_text(fragment) {
        fragment.y
    } else {
        fragment.x
    }
}

fn fragment_bounds(fragment: &TextFragment) -> (f32, f32, f32, f32) {
    let width = fragment.width.max(0.0);
    let height = fragment.height.max(0.0);
    if is_vertical_text(fragment) {
        if fragment.rotation_degrees.rem_euclid(360.0) < 180.0 {
            (
                fragment.x,
                fragment.x + height,
                fragment.y - width,
                fragment.y,
            )
        } else {
            (
                fragment.x - height,
                fragment.x,
                fragment.y,
                fragment.y + width,
            )
        }
    } else {
        (
            fragment.x,
            fragment.x + width,
            fragment.y,
            fragment.y + height,
        )
    }
}

fn displayed_bounds(
    group: &SpanGroup,
    page_width: f32,
    page_height: f32,
    rotation: i32,
    fragment: &TextFragment,
) -> (f32, f32, f32, f32, f32) {
    let x0 = group.x_min;
    let y0 = group.y_min;
    let x1 = group.x_max;
    let y1 = group.y_max;
    match rotation.rem_euclid(360) {
        90 => (y0, x0, y1 - y0, x1 - x0, x0),
        180 => (page_width - x1, y0, x1 - x0, y1 - y0, y0),
        270 => (
            page_height - y1,
            page_width - x1,
            y1 - y0,
            x1 - x0,
            page_width - x1,
        ),
        _ => (
            x0,
            page_height - y1,
            x1 - x0,
            y1 - y0,
            page_height - fragment.y,
        ),
    }
}

fn page_font_map(
    pdf: &lopdf::Document,
    page_id: lopdf::ObjectId,
) -> Result<std::collections::HashMap<String, (String, String, FontKind, bool, bool)>> {
    use lopdf::Object;

    let mut id = page_id;
    let mut resources = None;
    for _ in 0..32 {
        let dictionary = pdf
            .get_object(id)
            .and_then(Object::as_dict)
            .map_err(|error| FolioError::Other(error.to_string()))?;
        if resources.is_none() {
            resources = dictionary
                .get(b"Resources")
                .ok()
                .and_then(|value| resolve(pdf, value));
        }
        match dictionary.get(b"Parent").and_then(Object::as_reference) {
            Ok(parent) => id = parent,
            Err(_) => break,
        }
    }
    let Some(resources) = resources.and_then(|object| object.as_dict().ok()) else {
        return Ok(Default::default());
    };
    let Some(fonts) = resources
        .get(b"Font")
        .ok()
        .and_then(|value| resolve(pdf, value))
        .and_then(|object| object.as_dict().ok())
    else {
        return Ok(Default::default());
    };
    let mut output = std::collections::HashMap::new();
    for (resource, reference) in fonts.iter() {
        let Some(font) = resolve(pdf, reference).and_then(|object| object.as_dict().ok()) else {
            continue;
        };
        let base_font = font
            .get(b"BaseFont")
            .ok()
            .and_then(|object| object.as_name().ok())
            .map(|name| String::from_utf8_lossy(name).into_owned())
            .unwrap_or_default();
        let base_lower = base_font.to_ascii_lowercase();
        let subtype = font
            .get(b"Subtype")
            .ok()
            .and_then(|object| object.as_name().ok())
            .unwrap_or_default();
        let kind = match subtype {
            b"Type0" => FontKind::Type0Cid,
            b"TrueType" => FontKind::TrueType,
            b"Type3" => FontKind::Type3,
            _ if is_standard14(&base_lower) => FontKind::Std14,
            _ => FontKind::Type1,
        };
        let is_type0 = subtype == b"Type0";
        let descendants = if is_type0 {
            font.get(b"DescendantFonts")
                .ok()
                .and_then(|value| resolve(pdf, value))
                .and_then(|object| object.as_array().ok())
                .and_then(|array| array.first())
                .and_then(|value| resolve(pdf, value))
                .and_then(|object| object.as_dict().ok())
        } else {
            None
        };
        let descendant_subtype = descendants
            .and_then(|dict| dict.get(b"Subtype").ok())
            .and_then(|object| object.as_name().ok())
            .unwrap_or_default();
        let actual_kind = if is_type0 { FontKind::Type0Cid } else { kind };
        let descriptor = descendants
            .and_then(|dict| dict.get(b"FontDescriptor").ok())
            .or_else(|| font.get(b"FontDescriptor").ok())
            .and_then(|value| resolve(pdf, value))
            .and_then(|object| object.as_dict().ok());
        let embedded = descriptor.is_some_and(|descriptor| {
            [b"FontFile".as_slice(), b"FontFile2", b"FontFile3"]
                .iter()
                .any(|key| descriptor.get(key).is_ok())
        });
        let subset = base_font
            .split('+')
            .next()
            .is_some_and(|prefix| prefix.len() == 6);
        let family = family_name(&base_font);
        let _ = descendant_subtype;
        output.insert(
            String::from_utf8_lossy(resource).into_owned(),
            (base_font, family, actual_kind, embedded, subset),
        );
    }
    Ok(output)
}

fn embedded_font_bytes(bytes: &[u8], page: usize, resource: &str) -> Option<Vec<u8>> {
    use lopdf::Object;

    let pdf = lopdf::Document::load_mem(bytes).ok()?;
    let page_id = *pdf.get_pages().values().nth(page)?;
    let mut id = page_id;
    let mut resources = None;
    for _ in 0..32 {
        let dictionary = pdf.get_object(id).ok()?.as_dict().ok()?;
        if resources.is_none() {
            resources = dictionary
                .get(b"Resources")
                .ok()
                .and_then(|object| resolve(&pdf, object));
        }
        match dictionary.get(b"Parent").and_then(Object::as_reference) {
            Ok(parent) => id = parent,
            Err(_) => break,
        }
    }
    let resources = resources?.as_dict().ok()?;
    let fonts = resources
        .get(b"Font")
        .ok()
        .and_then(|object| resolve(&pdf, object))?
        .as_dict()
        .ok()?;
    let font = fonts
        .get(resource.as_bytes())
        .ok()
        .and_then(|object| resolve(&pdf, object))?
        .as_dict()
        .ok()?;
    let subtype = font.get(b"Subtype").ok()?.as_name().ok()?;
    let descendant = if subtype == b"Type0" {
        font.get(b"DescendantFonts")
            .ok()
            .and_then(|object| resolve(&pdf, object))?
            .as_array()
            .ok()?
            .first()
            .and_then(|object| resolve(&pdf, object))?
            .as_dict()
            .ok()?
    } else {
        font
    };
    let descriptor_object = descendant
        .get(b"FontDescriptor")
        .ok()
        .or_else(|| font.get(b"FontDescriptor").ok())?;
    let descriptor = resolve(&pdf, descriptor_object)?.as_dict().ok()?;
    for key in [b"FontFile2".as_slice(), b"FontFile", b"FontFile3"] {
        let Some(stream) = descriptor
            .get(key)
            .ok()
            .and_then(|object| resolve(&pdf, object))
            .and_then(|object| object.as_stream().ok())
        else {
            continue;
        };
        if let Ok(data) = stream.decompressed_content() {
            return Some(data);
        }
        return Some(stream.content.clone());
    }
    None
}

fn expand_simple_true_type_font(
    bytes: &[u8],
    page: usize,
    resource: &str,
    full_font: &[u8],
    old_text: &str,
    new_text: &str,
) -> Result<Vec<u8>> {
    use lopdf::Object;

    let mut pdf = lopdf::Document::load_mem(bytes)
        .map_err(|error| FolioError::Other(format!("could not parse TrueType PDF: {error}")))?;
    let page_id = *pdf
        .get_pages()
        .values()
        .nth(page)
        .ok_or(FolioError::PageOutOfRange(page))?;
    let mut id = page_id;
    let mut resources = None;
    for _ in 0..32 {
        let dictionary = pdf
            .get_object(id)
            .and_then(Object::as_dict)
            .map_err(|error| FolioError::Other(error.to_string()))?;
        if resources.is_none() {
            resources = dictionary
                .get(b"Resources")
                .ok()
                .and_then(|object| resolve(&pdf, object));
        }
        match dictionary.get(b"Parent").and_then(Object::as_reference) {
            Ok(parent) => id = parent,
            Err(_) => break,
        }
    }
    let font_object = resources
        .and_then(|object| object.as_dict().ok())
        .and_then(|dict| dict.get(b"Font").ok())
        .and_then(|object| resolve(&pdf, object))
        .and_then(|object| object.as_dict().ok())
        .and_then(|fonts| fonts.get(resource.as_bytes()).ok())
        .cloned()
        .ok_or_else(|| FolioError::Other("could not find the selected TrueType font".into()))?;
    let font_id = font_object
        .as_reference()
        .map_err(|error| FolioError::Other(error.to_string()))?;
    let font = pdf
        .get_object(font_id)
        .and_then(Object::as_dict)
        .map_err(|error| FolioError::Other(error.to_string()))?;
    let descriptor_id = font
        .get(b"FontDescriptor")
        .ok()
        .and_then(|object| object.as_reference().ok())
        .ok_or_else(|| FolioError::Other("TrueType font has no descriptor".into()))?;
    let stream_id = pdf
        .get_object(descriptor_id)
        .and_then(Object::as_dict)
        .map_err(|error| FolioError::Other(error.to_string()))?
        .get(b"FontFile2")
        .ok()
        .and_then(|object| object.as_reference().ok())
        .ok_or_else(|| FolioError::Other("TrueType font has no FontFile2".into()))?;
    let stream = pdf
        .get_object_mut(stream_id)
        .and_then(Object::as_stream_mut)
        .map_err(|error| FolioError::Other(error.to_string()))?;
    stream.content = full_font.to_vec();
    stream.dict.remove(b"Filter");
    stream.dict.remove(b"DecodeParms");
    stream
        .dict
        .set("Length1", Object::Integer(full_font.len() as i64));

    let font = pdf
        .get_object_mut(font_id)
        .and_then(Object::as_dict_mut)
        .map_err(|error| FolioError::Other(error.to_string()))?;
    let old_first = font
        .get(b"FirstChar")
        .ok()
        .and_then(|object| object.as_i64().ok())
        .unwrap_or(0)
        .clamp(0, 255) as u8;
    let old_last = font
        .get(b"LastChar")
        .ok()
        .and_then(|object| object.as_i64().ok())
        .unwrap_or(255)
        .clamp(0, 255) as u8;
    let old_widths = font
        .get(b"Widths")
        .ok()
        .and_then(|object| object.as_array().ok())
        .cloned()
        .unwrap_or_default();
    let mut first = old_first;
    let mut last = old_last;
    let mut additions = Vec::new();
    for character in new_text
        .chars()
        .filter(|character| !old_text.contains(*character))
    {
        let code = u8::try_from(character as u32)
            .ok()
            .filter(|code| (32..=126).contains(code));
        if let Some(code) = code {
            additions.push((code, character));
            first = first.min(code);
            last = last.max(code);
        }
    }
    let mut widths = Vec::with_capacity(usize::from(last - first) + 1);
    for code in first..=last {
        if code >= old_first && code <= old_last {
            if let Some(width) = old_widths.get(usize::from(code - old_first)) {
                let is_missing_code = additions.iter().any(|(added_code, _)| *added_code == code);
                if !is_missing_code {
                    widths.push(width.clone());
                    continue;
                }
            }
        }
        let character = additions
            .iter()
            .find_map(|(added_code, character)| (*added_code == code).then_some(*character));
        if let Some(character) = character {
            let width = harumi::calculate_text_width(&character.to_string(), full_font, 1000.0)
                .ok_or_else(|| {
                    FolioError::Other(format!("installed font has no width for {character:?}"))
                })?;
            widths.push(Object::Integer(width.round() as i64));
        } else {
            widths.push(Object::Integer(0));
        }
    }
    font.set("FirstChar", Object::Integer(i64::from(first)));
    font.set("LastChar", Object::Integer(i64::from(last)));
    font.set("Widths", Object::Array(widths));

    let mut output = Vec::new();
    pdf.save_to(&mut output).map_err(|error| {
        FolioError::Other(format!("could not save expanded TrueType font: {error}"))
    })?;
    Ok(output)
}

fn materialize_identity_cid_maps(bytes: &[u8]) -> Result<Vec<u8>> {
    use lopdf::Object;

    let mut pdf = lopdf::Document::load_mem(bytes)
        .map_err(|error| FolioError::Other(format!("could not parse PDF fonts: {error}")))?;
    let type0_ids = pdf
        .objects
        .iter()
        .filter_map(|(id, object)| {
            let dict = object.as_dict().ok()?;
            (dict.get(b"Subtype").ok()?.as_name().ok()? == b"Type0").then_some(*id)
        })
        .collect::<Vec<_>>();
    let mut changed = false;
    for id in type0_ids {
        let descendants = pdf
            .get_object(id)
            .ok()
            .and_then(|object| object.as_dict().ok())
            .and_then(|dict| dict.get(b"DescendantFonts").ok())
            .and_then(|object| resolve(&pdf, object))
            .and_then(|object| object.as_array().ok())
            .and_then(|array| array.first())
            .cloned();
        let Some(Object::Reference(descendant_id)) = descendants else {
            continue;
        };
        let descendant = pdf
            .get_object_mut(descendant_id)
            .map_err(|error| FolioError::Other(error.to_string()))?
            .as_dict_mut()
            .map_err(|error| FolioError::Other(error.to_string()))?;
        if descendant.get(b"CIDToGIDMap").is_err() {
            descendant.set("CIDToGIDMap", Object::Name(b"Identity".to_vec()));
            changed = true;
        }
    }
    if !changed {
        return Ok(bytes.to_vec());
    }
    let mut output = Vec::new();
    pdf.save_to(&mut output)
        .map_err(|error| FolioError::Other(format!("could not prepare CID font maps: {error}")))?;
    Ok(output)
}

fn repair_stream_lengths(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut pdf = lopdf::Document::load_mem(bytes)
        .map_err(|error| FolioError::Other(format!("could not reopen edited PDF: {error}")))?;
    repair_to_unicode_cmaps(&mut pdf);
    let pages = pdf.page_iter().collect::<Vec<_>>();
    for page_id in pages {
        if pdf.get_page_contents(page_id).len() > 1 {
            let content = pdf.get_page_content(page_id);
            let stream_id = pdf.add_object(lopdf::Stream::new(lopdf::Dictionary::new(), content));
            pdf.get_object_mut(page_id)
                .and_then(lopdf::Object::as_dict_mut)
                .map_err(|error| FolioError::Other(error.to_string()))?
                .set("Contents", lopdf::Object::Reference(stream_id));
        }
    }
    for object in pdf.objects.values_mut() {
        if let lopdf::Object::Stream(stream) = object {
            stream.dict.set(
                "Length",
                lopdf::Object::Integer(stream.content.len() as i64),
            );
        }
    }
    let mut output = Vec::new();
    pdf.save_to(&mut output)
        .map_err(|error| FolioError::Other(format!("could not finalize edited PDF: {error}")))?;
    Ok(output)
}

fn repair_to_unicode_cmaps(pdf: &mut lopdf::Document) {
    use lopdf::Object;

    let cmap_ids = pdf
        .objects
        .values()
        .filter_map(|object| {
            let font = object.as_dict().ok()?;
            if font.get(b"Subtype").ok()?.as_name().ok()? != b"Type0" {
                return None;
            }
            font.get(b"ToUnicode").ok()?.as_reference().ok()
        })
        .collect::<Vec<_>>();
    for cmap_id in cmap_ids {
        let Some(Ok(stream)) = pdf.get_object_mut(cmap_id).map(Object::as_stream_mut).ok() else {
            continue;
        };
        let Ok(mut data) = stream.decompressed_content() else {
            continue;
        };
        if data
            .windows(b"begincodespacerange".len())
            .any(|w| w == b"begincodespacerange")
        {
            continue;
        }
        let Some(insert_at) = data
            .windows(b"beginbfchar".len())
            .position(|w| w == b"beginbfchar")
        else {
            continue;
        };
        let line_start = data[..insert_at]
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(0, |index| index + 1);
        let codespace = b"1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n";
        data.splice(line_start..line_start, codespace.iter().copied());
        stream.content = data;
        stream.dict.remove(b"Filter");
        stream.dict.remove(b"DecodeParms");
    }
}

fn resolve<'a>(pdf: &'a lopdf::Document, object: &'a lopdf::Object) -> Option<&'a lopdf::Object> {
    match object {
        lopdf::Object::Reference(id) => pdf.get_object(*id).ok(),
        other => Some(other),
    }
}

fn number(object: &lopdf::Object) -> f32 {
    object
        .as_float()
        .or_else(|_| object.as_i64().map(|value| value as f32))
        .unwrap_or(0.0)
}

fn is_standard14(name: &str) -> bool {
    [
        "times-roman",
        "times-bold",
        "times-italic",
        "times-bolditalic",
        "helvetica",
        "helvetica-bold",
        "helvetica-oblique",
        "helvetica-boldoblique",
        "courier",
        "courier-bold",
        "courier-oblique",
        "courier-boldoblique",
        "symbol",
        "zapfdingbats",
    ]
    .iter()
    .any(|standard| name == *standard)
}
