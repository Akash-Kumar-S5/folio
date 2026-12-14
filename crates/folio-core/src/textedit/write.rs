use super::*;

pub(super) fn materialize_identity_cid_maps(bytes: &[u8]) -> Result<Vec<u8>> {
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

pub(super) fn repair_stream_lengths(bytes: &[u8], edited_page: usize) -> Result<Vec<u8>> {
    let mut pdf = lopdf::Document::load_mem(bytes)
        .map_err(|error| FolioError::Other(format!("could not reopen edited PDF: {error}")))?;
    repair_to_unicode_cmaps(&mut pdf);
    // Coalesce only the edited page: other pages keep their stream indices
    // (and with them their SpanIds).
    let pages = pdf
        .page_iter()
        .nth(edited_page)
        .into_iter()
        .collect::<Vec<_>>();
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

/// Where the replacement show operation comes from.
pub(super) enum Replacement<'a> {
    /// harumi already re-encoded the text; copy its show operation back.
    /// `measured_width` is harumi's own advance for the new run (user
    /// space); it knows the standard-14 metrics our decoder lacks.
    Harumi {
        bytes: &'a [u8],
        new_text: &'a str,
        measured_width: f32,
    },
    /// Font codes encoded directly (simple fonts whose glyphs were added).
    Codes(Vec<u8>),
    /// Text encoded with the font's existing glyphs (see `encode_for_span`).
    Pieces(Vec<ShowPiece>),
}

/// One element of a direct-encoded replacement.
#[derive(Clone, Debug)]
pub(super) enum ShowPiece {
    Codes(Vec<u8>),
    /// A TJ adjustment in thousandths of an em (negative moves right).
    Kern(f32),
}

/// Encode `text` with the glyphs the span's font already has, so the edit
/// needs no font change and no text search. `Err(missing)` lists characters
/// with no glyph; `Err([])` means this path does not apply (no record found,
/// or the line needs widths a std14 font cannot provide here).
pub(super) fn encode_for_span(
    pdf: &lopdf::Document,
    page_index: usize,
    span: &TextSpan,
    text: &str,
    layout: RewriteLayout,
) -> std::result::Result<Vec<ShowPiece>, Vec<char>> {
    let page_id = *pdf
        .get_pages()
        .values()
        .nth(page_index)
        .ok_or_else(Vec::new)?;
    let page_text = interpret_page(pdf, page_id);
    let record = page_text
        .records
        .iter()
        .find(|record| {
            record.source == ShowSource::Page(span.id.stream_index)
                && record.offset == span.id.first_op_index
        })
        .ok_or_else(Vec::new)?;
    let decoder = &page_text.decoders[record.font_id];
    if !decoder.has_widths() && (layout.align != LineAlign::Left || layout.fit_width) {
        return Err(Vec::new());
    }
    let mut map = decoder.reverse_map(span.font.embedded);
    // Codes the span itself draws are ground truth (and the only source for
    // CID fonts without a ToUnicode map).
    for (character, code) in learned_codes(&page_text, span) {
        map.insert(character, code);
    }
    let mut pieces: Vec<ShowPiece> = Vec::new();
    let mut missing = Vec::new();
    for character in text.chars() {
        match map
            .get(&character)
            .cloned()
            .or_else(|| decoder.encode_extra(character))
        {
            Some(code) => match pieces.last_mut() {
                Some(ShowPiece::Codes(codes)) => codes.extend_from_slice(&code),
                _ => pieces.push(ShowPiece::Codes(code)),
            },
            None if character == ' ' => pieces.push(ShowPiece::Kern(-decoder.space_advance())),
            None => missing.push(character),
        }
    }
    if !missing.is_empty() {
        missing.dedup();
        return Err(missing);
    }
    if pieces
        .iter()
        .any(|piece| matches!(piece, ShowPiece::Codes(_)))
    {
        Ok(pieces)
    } else {
        Err(Vec::new())
    }
}

/// How the rewritten line is laid out relative to the original.
#[derive(Clone, Copy, Debug)]
pub(super) struct RewriteLayout {
    pub align: LineAlign,
    pub fit_width: bool,
}

/// Rewrite exactly the span's show operations in the original content
/// stream: the first selected operation becomes the replacement, the rest
/// are dropped; everything else (marked content, untouched TJ arrays and
/// kerning, other lines) is kept byte-for-byte at the operator level.
pub(super) fn rewrite_span_in_place(
    original_bytes: &[u8],
    replacement: Replacement<'_>,
    page_index: usize,
    span: &TextSpan,
    new_text: &str,
    layout: RewriteLayout,
) -> Result<Vec<u8>> {
    use lopdf::{Object, StringFormat, content::Operation};

    let mut original = lopdf::Document::load_mem(original_bytes).map_err(|error| {
        FolioError::Other(format!("could not parse source text stream: {error}"))
    })?;
    let original_page = *original
        .get_pages()
        .values()
        .nth(page_index)
        .ok_or(FolioError::PageOutOfRange(page_index))?;
    let stream_index = span.id.stream_index;
    let original_stream_id = *original
        .get_page_contents(original_page)
        .get(stream_index)
        .ok_or_else(|| FolioError::Other("selected content stream no longer exists".into()))?;
    let original_data = original
        .get_object(original_stream_id)
        .and_then(Object::as_stream)
        .map_err(|error| FolioError::Other(error.to_string()))?
        .decompressed_content()
        .map_err(|error| FolioError::Other(error.to_string()))?;
    let original_ops = lopdf::content::Content::decode(&original_data).map_err(|error| {
        FolioError::Other(format!("could not decode source text stream: {error}"))
    })?;
    let original_lex = lex_content(&original_data);
    if original_lex.len() != original_ops.operations.len() {
        return Err(FolioError::Other(
            "content stream lexer and operator decoder disagreed".into(),
        ));
    }

    // --- select the span's show operations (records of its font, same line).
    let page_text = interpret_page(&original, original_page);
    let selected = select_span_records(&page_text, span)?;
    let first_record = selected[0];
    // Trailing whitespace-only ops of the same line belong to the span too.
    let selected_offsets: std::collections::HashSet<usize> =
        selected.iter().map(|record| record.offset).collect();
    let selected_indices = original_lex
        .iter()
        .enumerate()
        .filter_map(|(index, operation)| {
            selected_offsets
                .contains(&operation.offset)
                .then_some(index)
        })
        .collect::<Vec<_>>();
    let first_selected = *selected_indices
        .first()
        .ok_or_else(|| FolioError::Other("selected show operations were not found".into()))?;
    let selected_set = selected_indices
        .iter()
        .copied()
        .collect::<std::collections::HashSet<_>>();
    let last_record = selected[selected.len() - 1];

    // --- the replacement operation.
    let mut measured_width = None;
    let replacement_op = match replacement {
        Replacement::Codes(codes) => {
            Operation::new("Tj", vec![Object::String(codes, StringFormat::Hexadecimal)])
        }
        Replacement::Pieces(pieces) => match pieces.as_slice() {
            [ShowPiece::Codes(codes)] => Operation::new(
                "Tj",
                vec![Object::String(codes.clone(), StringFormat::Hexadecimal)],
            ),
            _ => Operation::new(
                "TJ",
                vec![Object::Array(
                    pieces
                        .iter()
                        .map(|piece| match piece {
                            ShowPiece::Codes(codes) => {
                                Object::String(codes.clone(), StringFormat::Hexadecimal)
                            }
                            ShowPiece::Kern(adjust) => Object::Real(f64::from(*adjust)),
                        })
                        .collect(),
                )],
            ),
        },
        Replacement::Harumi {
            bytes,
            new_text,
            measured_width: width,
        } => {
            measured_width = (width > 0.0).then_some(width);
            harumi_replacement_op(bytes, page_index, span, new_text, first_record)?
        }
    };
    // A quote operator also moves to the next line (`'` = T* Tj) and, for
    // `"`, sets Tw and Tc first. Keep those effects as explicit operators
    // and write the new text as a plain Tj/TJ after them.
    let quote_prefix = quote_side_effects(&original_ops.operations[first_selected]);
    let replacement_op = plain_show(replacement_op);

    // --- widths in default user space, measured with the font's own widths.
    let decoder = &page_text.decoders[first_record.font_id];
    let (_, _, rotation) = page_geometry(&original, original_page)?;
    let user_matrix = multiply(&first_record.tm_start, &first_record.ctm);
    let horizontal = user_matrix[0] > 0.0 && user_matrix[1].abs() <= user_matrix[0] * 0.01;
    let old_width = if decoder.has_widths() || !horizontal {
        distance(first_record.start, last_record.end)
    } else {
        span.rect.w
    };
    let text_to_user = {
        let m = multiply(&first_record.tm_start, &first_record.ctm);
        (m[0] * m[0] + m[1] * m[1]).sqrt()
    };
    let new_width = match measured_width {
        Some(width) if !decoder.has_widths() => width,
        _ => show_op_width(decoder, &replacement_op, first_record) * text_to_user,
    };
    let horizontal_text_scale = first_record.font_size * first_record.horizontal_scale;

    let prior_scale = original_ops.operations[..first_selected]
        .iter()
        .filter(|operation| operation.operator == "Tz")
        .filter_map(|operation| operation.operands.first())
        .filter_map(|value| {
            value
                .as_float()
                .ok()
                .or_else(|| value.as_i64().ok().map(|number| number as f32))
        })
        .last()
        .unwrap_or(100.0);
    let mut replacement_op = replacement_op;
    let mut fit_scale = None;
    if layout.fit_width && old_width > 0.0 && new_width > 0.0 {
        let scale = prior_scale * old_width / new_width;
        if (scale - prior_scale).abs() > 0.01 {
            fit_scale = Some(scale);
        }
    } else if layout.align != LineAlign::Left
        && rotation % 360 == 0
        && horizontal
        && text_to_user > 0.0
        && horizontal_text_scale > 0.0
    {
        // Keep the centre or right anchor: shift the start along the line
        // with a leading TJ adjustment (also advances any text after it).
        let shift = match layout.align {
            LineAlign::Center => (old_width - new_width) / 2.0,
            LineAlign::Right => old_width - new_width,
            LineAlign::Left => 0.0,
        };
        if shift.abs() > 0.01 {
            let adjust = -shift / text_to_user * 1000.0 / horizontal_text_scale;
            replacement_op = with_leading_adjustment(replacement_op, adjust);
        }
    }

    let mut original_ops = original_ops;
    refresh_actual_text(
        &mut original_ops.operations,
        &selected_set,
        first_selected,
        new_text,
    );
    let mut output = Vec::<Operation>::with_capacity(original_ops.operations.len() + 2);
    for (index, operation) in original_ops.operations.into_iter().enumerate() {
        if index == first_selected {
            if let Some(scale) = fit_scale {
                output.push(Operation::new("Tz", vec![Object::Real(f64::from(scale))]));
            }
            output.extend(quote_prefix.iter().cloned());
            output.push(replacement_op.clone());
            if fit_scale.is_some() {
                output.push(Operation::new(
                    "Tz",
                    vec![Object::Real(f64::from(prior_scale))],
                ));
            }
        }
        if selected_set.contains(&index) {
            continue;
        }
        output.push(operation);
    }
    let stream = original
        .get_object_mut(original_stream_id)
        .and_then(Object::as_stream_mut)
        .map_err(|error| FolioError::Other(error.to_string()))?;
    stream.set_plain_content(
        lopdf::content::Content { operations: output }
            .encode()
            .map_err(|error| {
                FolioError::Other(format!("could not encode edited text stream: {error}"))
            })?,
    );
    let mut bytes = Vec::new();
    original.save_to(&mut bytes).map_err(|error| {
        FolioError::Other(format!("could not save edited text stream: {error}"))
    })?;
    Ok(bytes)
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt()
}

/// The show operation harumi wrote for `new_text`, nearest the span's start.
fn harumi_replacement_op(
    harumi_bytes: &[u8],
    page_index: usize,
    span: &TextSpan,
    new_text: &str,
    first_record: &ShowRecord,
) -> Result<lopdf::content::Operation> {
    use lopdf::Object;
    let replacement = lopdf::Document::load_mem(harumi_bytes).map_err(|error| {
        FolioError::Other(format!("could not parse replacement text stream: {error}"))
    })?;
    let page = *replacement
        .get_pages()
        .values()
        .nth(page_index)
        .ok_or(FolioError::PageOutOfRange(page_index))?;
    let page_text = interpret_page(&replacement, page);
    let target = page_text
        .records
        .iter()
        .filter(|record| {
            matches!(record.source, ShowSource::Page(_))
                && record.font_resource == span.font.resource
                && record.text.trim_end() == new_text.trim()
        })
        .min_by(|a, b| {
            distance(a.start, first_record.start).total_cmp(&distance(b.start, first_record.start))
        })
        .ok_or_else(|| {
            FolioError::Other(format!(
                "could not locate replacement show operation for {new_text:?}"
            ))
        })?;
    let ShowSource::Page(stream_index) = target.source else {
        unreachable!("filtered to page streams")
    };
    let stream_id = *replacement
        .get_page_contents(page)
        .get(stream_index)
        .ok_or_else(|| FolioError::Other("replacement content stream no longer exists".into()))?;
    let data = replacement
        .get_object(stream_id)
        .and_then(Object::as_stream)
        .map_err(|error| FolioError::Other(error.to_string()))?
        .decompressed_content()
        .map_err(|error| FolioError::Other(error.to_string()))?;
    let ops = lopdf::content::Content::decode(&data).map_err(|error| {
        FolioError::Other(format!("could not decode replacement text stream: {error}"))
    })?;
    let lex = lex_content(&data);
    if lex.len() != ops.operations.len() {
        return Err(FolioError::Other(
            "replacement lexer and operator decoder disagreed".into(),
        ));
    }
    let index = lex
        .iter()
        .position(|operation| operation.offset == target.offset)
        .ok_or_else(|| FolioError::Other("replacement operator offset was not found".into()))?;
    Ok(ops.operations[index].clone())
}

/// Advance of a Tj/TJ operation in text space (before Tm × CTM).
fn show_op_width(
    decoder: &FontDecoder<'_>,
    operation: &lopdf::content::Operation,
    record: &ShowRecord,
) -> f32 {
    use lopdf::Object;
    let font_size = record.font_size;
    let th = record.horizontal_scale;
    let string_width = |bytes: &[u8]| -> f32 {
        decoder
            .codes(bytes)
            .into_iter()
            .map(|(code, is_space)| {
                let mut width = decoder.advance(code) * font_size + record.char_spacing;
                if is_space {
                    width += record.word_spacing;
                }
                width * th
            })
            .sum()
    };
    let mut total = 0.0;
    for operand in &operation.operands {
        match operand {
            Object::String(bytes, _) => total += string_width(bytes),
            Object::Array(items) => {
                for item in items {
                    match item {
                        Object::String(bytes, _) => total += string_width(bytes),
                        other => {
                            if let Some(value) = other
                                .as_float()
                                .ok()
                                .or_else(|| other.as_i64().ok().map(|v| v as f32))
                            {
                                total -= value / 1000.0 * font_size * th;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    total
}

/// Turn `Tj (s)` / `TJ [..]` into `TJ [adjust ..]`.
fn with_leading_adjustment(
    operation: lopdf::content::Operation,
    adjust: f32,
) -> lopdf::content::Operation {
    use lopdf::Object;
    let mut items = vec![Object::Real(f64::from(adjust))];
    match operation.operator.as_str() {
        "TJ" => {
            if let Some(Object::Array(existing)) = operation.operands.into_iter().next() {
                items.extend(existing);
            }
        }
        _ => {
            if let Some(string) = operation.operands.into_iter().last() {
                items.push(string);
            }
        }
    }
    lopdf::content::Operation::new("TJ", vec![Object::Array(items)])
}

pub(super) fn repair_to_unicode_cmaps(pdf: &mut lopdf::Document) {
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

/// Text for matching show operators against a span: whitespace removed and
/// Latin ligature characters expanded (a ToUnicode map may give "\u{fb01}"
/// where PDFKit gives "fi").
pub(super) fn comparable_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars().filter(|c| !c.is_whitespace()) {
        match character {
            '\u{fb00}' => out.push_str("ff"),
            '\u{fb01}' => out.push_str("fi"),
            '\u{fb02}' => out.push_str("fl"),
            '\u{fb03}' => out.push_str("ffi"),
            '\u{fb04}' => out.push_str("ffl"),
            '\u{fb05}' | '\u{fb06}' => out.push_str("st"),
            other => out.push(other),
        }
    }
    out
}

/// The show records that draw `span`: from its first operator, records of
/// the same font on the same line whose text spells the span (whitespace
/// and ligatures ignored). Fonts our decoder cannot read (no ToUnicode, a
/// predefined CID collection) are matched by glyph count instead.
pub(super) fn select_span_records<'r>(
    page_text: &'r PageText<'_>,
    span: &TextSpan,
) -> Result<Vec<&'r ShowRecord>> {
    let source_records = page_text
        .records
        .iter()
        .filter(|record| {
            record.source == ShowSource::Page(span.id.stream_index)
                && record.font_resource == span.font.resource
        })
        .collect::<Vec<_>>();
    let wanted = comparable_text(&span.text);
    let start = source_records
        .iter()
        .position(|record| record.offset == span.id.first_op_index)
        .or_else(|| {
            source_records.iter().position(|record| {
                !record.text.trim().is_empty() && wanted.starts_with(&comparable_text(&record.text))
            })
        })
        .ok_or_else(|| FolioError::Other("could not locate selected show operation".into()))?;
    let first = source_records[start];
    let same_line = |record: &ShowRecord, any_selected: bool| {
        (record.start.1 - first.start.1).abs() <= (span.size * 0.25).max(1.5)
            && (!any_selected || record.start.0 >= first.start.0 - 1.0)
    };

    // 1. By decoded text.
    let mut selected = Vec::new();
    let mut text = String::new();
    for record in source_records.iter().skip(start) {
        if !same_line(record, !selected.is_empty()) {
            break;
        }
        let next = format!("{text}{}", record.text);
        if !wanted.starts_with(&comparable_text(&next)) && !comparable_text(&record.text).is_empty()
        {
            break;
        }
        selected.push(*record);
        text = next;
        if comparable_text(&text) == wanted {
            return Ok(selected);
        }
    }

    // 2. By glyph count, for fonts whose codes we cannot decode.
    let code_len = page_text.decoders[first.font_id].code_len().max(1);
    let all_chars = span.text.chars().count();
    let visible_chars = span.text.chars().filter(|c| !c.is_whitespace()).count();
    let mut selected = Vec::new();
    let mut codes = 0usize;
    for record in source_records.iter().skip(start) {
        if !same_line(record, !selected.is_empty()) || record.font_id != first.font_id {
            break;
        }
        selected.push(*record);
        codes += record.codes.len() / code_len;
        if codes == all_chars || codes == visible_chars {
            return Ok(selected);
        }
        if codes > all_chars {
            break;
        }
    }
    Err(FolioError::Other(format!(
        "could not map selected text {:?} to its show operations (mapped {:?}; first operator decodes as {:?})",
        span.text, text, first.text
    )))
}

/// Character → code pairs taught by the span itself: when its glyph count
/// matches its text, the n-th code draws the n-th character.
fn learned_codes(page_text: &PageText<'_>, span: &TextSpan) -> Vec<(char, Vec<u8>)> {
    let Ok(records) = select_span_records(page_text, span) else {
        return Vec::new();
    };
    let code_len = page_text.decoders[records[0].font_id].code_len().max(1);
    let codes: Vec<Vec<u8>> = records
        .iter()
        .flat_map(|record| {
            record
                .codes
                .chunks(code_len)
                .map(<[u8]>::to_vec)
                .collect::<Vec<_>>()
        })
        .collect();
    let all: Vec<char> = span.text.chars().collect();
    let visible: Vec<char> = span.text.chars().filter(|c| !c.is_whitespace()).collect();
    let chars = if codes.len() == all.len() {
        all
    } else if codes.len() == visible.len() {
        visible
    } else {
        return Vec::new();
    };
    chars.into_iter().zip(codes).collect()
}

/// The state changes a quote show operator makes before drawing: `'` is
/// `T*`; `aw ac (s) "` is `aw Tw ac Tc T*`. Empty for Tj/TJ.
fn quote_side_effects(operation: &lopdf::content::Operation) -> Vec<lopdf::content::Operation> {
    use lopdf::content::Operation;
    match operation.operator.as_str() {
        "'" => vec![Operation::new("T*", vec![])],
        "\"" if operation.operands.len() >= 3 => vec![
            Operation::new("Tw", vec![operation.operands[0].clone()]),
            Operation::new("Tc", vec![operation.operands[1].clone()]),
            Operation::new("T*", vec![]),
        ],
        _ => Vec::new(),
    }
}

/// A quote operator turned into the Tj that draws the same string.
fn plain_show(operation: lopdf::content::Operation) -> lopdf::content::Operation {
    match operation.operator.as_str() {
        "'" | "\"" => lopdf::content::Operation::new(
            "Tj",
            operation.operands.into_iter().last().into_iter().collect(),
        ),
        _ => operation,
    }
}

/// Keep `/ActualText` truthful after an edit. A marked-content section
/// (`BDC` with an inline property dict) that covers only the span's show
/// operators, including the first, now says `new_text`; one that also
/// covers other text, or only operators the edit removed, loses its
/// ActualText so readers fall back to the visible glyphs.
fn refresh_actual_text(
    operations: &mut [lopdf::content::Operation],
    selected: &std::collections::HashSet<usize>,
    first_selected: usize,
    new_text: &str,
) {
    use lopdf::Object;
    let is_show = |operator: &str| matches!(operator, "Tj" | "TJ" | "'" | "\"");
    let mut stack: Vec<usize> = Vec::new();
    let mut sections: Vec<(usize, usize)> = Vec::new();
    for (index, operation) in operations.iter().enumerate() {
        match operation.operator.as_str() {
            "BDC" | "BMC" => stack.push(index),
            "EMC" => {
                if let Some(start) = stack.pop() {
                    sections.push((start, index));
                }
            }
            _ => {}
        }
    }
    for (start, end) in sections {
        let shows: Vec<usize> = (start + 1..end)
            .filter(|index| is_show(&operations[*index].operator))
            .collect();
        if !shows.iter().any(|index| selected.contains(index)) {
            continue;
        }
        let only_span = shows.iter().all(|index| selected.contains(index));
        let covers_first = shows.contains(&first_selected);
        let operation = &mut operations[start];
        if operation.operator != "BDC" {
            continue;
        }
        let Some(Object::Dictionary(properties)) = operation.operands.get_mut(1) else {
            continue;
        };
        if !properties.has(b"ActualText") {
            continue;
        }
        if only_span && covers_first {
            properties.set("ActualText", pdf_text_string(new_text));
        } else {
            properties.remove(b"ActualText");
        }
    }
}

/// A PDF text string: plain bytes for ASCII, UTF-16BE with a BOM otherwise.
fn pdf_text_string(text: &str) -> lopdf::Object {
    if text.is_ascii() {
        lopdf::Object::string_literal(text.as_bytes().to_vec())
    } else {
        let mut bytes = vec![0xfe, 0xff];
        for unit in text.encode_utf16() {
            bytes.extend_from_slice(&unit.to_be_bytes());
        }
        lopdf::Object::String(bytes, lopdf::StringFormat::Hexadecimal)
    }
}

/// After harumi re-subset the span's font, it may not have rewritten the
/// span itself (it matches by text, which fails for runs split into one
/// operator per glyph). Find the same span in harumi's output by font and
/// first-glyph position, and write the new codes there directly. `None`
/// when harumi already drew the new text or the codes cannot be found.
pub(super) fn rewrite_relocated_span(
    original: &lopdf::Document,
    edited_bytes: &[u8],
    page_index: usize,
    span: &TextSpan,
    new_text: &str,
    layout: RewriteLayout,
) -> Result<Option<Vec<u8>>> {
    let Some(original_page) = original.get_pages().values().nth(page_index).copied() else {
        return Ok(None);
    };
    let original_text = interpret_page(original, original_page);
    let Ok(original_records) = select_span_records(&original_text, span) else {
        return Ok(None);
    };
    let anchor = original_records[0].start;
    let edited = lopdf::Document::load_mem(edited_bytes)
        .map_err(|error| FolioError::Other(format!("could not reopen re-subset PDF: {error}")))?;
    let Some(edited_page) = edited.get_pages().values().nth(page_index).copied() else {
        return Ok(None);
    };
    let edited_text = interpret_page(&edited, edited_page);
    let Some(candidate) = edited_text
        .records
        .iter()
        .filter(|record| {
            matches!(record.source, ShowSource::Page(_))
                && record.font_resource == span.font.resource
                && distance(record.start, anchor) < 0.5
        })
        .min_by(|a, b| distance(a.start, anchor).total_cmp(&distance(b.start, anchor)))
    else {
        return Ok(None);
    };
    let ShowSource::Page(stream_index) = candidate.source else {
        return Ok(None);
    };
    let mut relocated = span.clone();
    relocated.id.stream_index = stream_index;
    relocated.id.first_op_index = candidate.offset;
    // harumi may already draw the new text at the span's place.
    let mut drawn = relocated.clone();
    drawn.text = new_text.to_owned();
    if let Ok(records) = select_span_records(&edited_text, &drawn)
        && comparable_text(&records.iter().map(|r| r.text.as_str()).collect::<String>())
            == comparable_text(new_text)
    {
        return Ok(None);
    }
    let pieces =
        encode_for_span(&edited, page_index, &relocated, new_text, layout).map_err(|missing| {
            let missing: String = missing.into_iter().collect();
            FolioError::Other(if missing.is_empty() {
                format!("could not add the new text to font {}", span.font.base_font)
            } else {
                format!(
                    "could not add the missing glyphs \"{missing}\" to font {}",
                    span.font.base_font
                )
            })
        })?;
    rewrite_span_in_place(
        edited_bytes,
        Replacement::Pieces(pieces),
        page_index,
        &relocated,
        new_text,
        layout,
    )
    .map(Some)
}

/// After a re-subset that renumbered a font's glyph codes, give every glyph
/// that already existed its original ToUnicode text again. harumi rebuilds
/// the CMap from the font's own cmap table, which can disagree with what
/// the producer wrote (Chrome maps its space glyph to U+000A), so without
/// this, untouched lines in the same font would read differently.
pub(super) fn restore_resubset_unicode(
    original: &lopdf::Document,
    edited_bytes: &[u8],
    span: &TextSpan,
) -> Result<Vec<u8>> {
    use lopdf::Object;
    use std::collections::{HashMap, HashSet};

    let mut edited = lopdf::Document::load_mem(edited_bytes)
        .map_err(|error| FolioError::Other(format!("could not reopen re-subset PDF: {error}")))?;
    // ToUnicode stream id → (new code → original text); None marks a conflict.
    let mut fixes: HashMap<lopdf::ObjectId, HashMap<u32, Option<String>>> = HashMap::new();
    let original_pages = original.get_pages().values().copied().collect::<Vec<_>>();
    let edited_pages = edited.get_pages().values().copied().collect::<Vec<_>>();
    for (page_index, (old_page, new_page)) in original_pages.iter().zip(&edited_pages).enumerate() {
        let old_text = interpret_page(original, *old_page);
        let new_text = interpret_page(&edited, *new_page);
        let skip: HashSet<usize> = if page_index == span.id.page {
            select_span_records(&old_text, span)
                .map(|records| records.iter().map(|record| record.offset).collect())
                .unwrap_or_default()
        } else {
            HashSet::new()
        };
        for old in old_text.records.iter().filter(|record| {
            record.font_resource == span.font.resource
                && matches!(record.source, ShowSource::Page(_))
                && !skip.contains(&record.offset)
        }) {
            let old_decoder = &old_text.decoders[old.font_id];
            if old_decoder.code_len() != 2 {
                continue;
            }
            let Some(new) = new_text.records.iter().find(|record| {
                record.font_resource == old.font_resource
                    && record.source == old.source
                    && record.codes.len() == old.codes.len()
                    && distance(record.start, old.start) < 0.1
            }) else {
                continue;
            };
            let Some(cmap_id) = new_text.fonts[new.font_id]
                .get(b"ToUnicode")
                .ok()
                .and_then(|object| object.as_reference().ok())
            else {
                continue;
            };
            let new_decoder = &new_text.decoders[new.font_id];
            let entry = fixes.entry(cmap_id).or_default();
            for (old_code, new_code) in old.codes.chunks(2).zip(new.codes.chunks(2)) {
                let old_unicode = old_decoder.decode(old_code);
                if old_unicode.is_empty() || new_decoder.decode(new_code) == old_unicode {
                    continue;
                }
                let key = u32::from(new_code[0]) << 8 | u32::from(new_code[1]);
                match entry.get(&key) {
                    Some(Some(existing)) if *existing != old_unicode => {
                        entry.insert(key, None);
                    }
                    Some(_) => {}
                    None => {
                        entry.insert(key, Some(old_unicode));
                    }
                }
            }
        }
    }
    let mut changed = false;
    for (cmap_id, codes) in fixes {
        let Some(Ok(stream)) = edited
            .get_object_mut(cmap_id)
            .map(Object::as_stream_mut)
            .ok()
        else {
            continue;
        };
        let Ok(data) = stream.decompressed_content() else {
            continue;
        };
        let mut text = String::from_utf8_lossy(&data).into_owned();
        let mut stream_changed = false;
        for (code, unicode) in codes {
            let Some(unicode) = unicode else { continue };
            let destination: String = unicode
                .encode_utf16()
                .map(|unit| format!("{unit:04X}"))
                .collect();
            let source = format!("<{code:04X}> <");
            let mut replaced = String::with_capacity(text.len());
            let mut found = false;
            for line in text.split_inclusive('\n') {
                if !found && line.to_ascii_uppercase().starts_with(&source) {
                    let ending = if line.ends_with('\n') { "\n" } else { "" };
                    replaced.push_str(&format!("{source}{destination}>{ending}"));
                    found = true;
                } else {
                    replaced.push_str(line);
                }
            }
            if found {
                text = replaced;
                stream_changed = true;
            }
        }
        if stream_changed {
            stream.set_plain_content(text.into_bytes());
            stream.dict.remove(b"Filter");
            changed = true;
        }
    }
    if !changed {
        return Ok(edited_bytes.to_vec());
    }
    let mut output = Vec::new();
    edited.save_to(&mut output).map_err(|error| {
        FolioError::Other(format!("could not save restored ToUnicode: {error}"))
    })?;
    Ok(output)
}

/// A copy of the PDF in which the ToUnicode entries of `resource`'s font
/// (on `page_index`) that map a code to a control character map it to a
/// space instead, or None when there are none.
pub(super) fn spaced_control_mappings(
    bytes: &[u8],
    page_index: usize,
    resource: &str,
) -> Result<Option<Vec<u8>>> {
    use lopdf::Object;

    let mut pdf = lopdf::Document::load_mem(bytes)
        .map_err(|error| FolioError::Other(format!("could not reopen PDF: {error}")))?;
    let Some(page_id) = pdf.get_pages().values().nth(page_index).copied() else {
        return Ok(None);
    };
    let Some(cmap_id) = page_font_dict(&pdf, page_id, resource)
        .and_then(|font| font.get(b"ToUnicode").ok())
        .and_then(|object| object.as_reference().ok())
    else {
        return Ok(None);
    };
    let Some(Ok(stream)) = pdf.get_object_mut(cmap_id).map(Object::as_stream_mut).ok() else {
        return Ok(None);
    };
    let Ok(data) = stream.decompressed_content() else {
        return Ok(None);
    };
    let text = String::from_utf8_lossy(&data).into_owned();
    let mut changed = false;
    let mut output = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_end();
        // bfchar line: <src> <dst>, with a single UTF-16 control unit.
        let parts = trimmed.split_whitespace().collect::<Vec<_>>();
        if parts.len() == 2
            && parts[0].starts_with('<')
            && parts[1].len() == 6
            && parts[1].starts_with('<')
            && parts[1].ends_with('>')
            && u32::from_str_radix(&parts[1][1..5], 16).is_ok_and(|unit| unit < 0x20)
        {
            output.push_str(&format!("{} <0020>", parts[0]));
            output.push_str(&line[trimmed.len()..]);
            changed = true;
        } else {
            output.push_str(line);
        }
    }
    if !changed {
        return Ok(None);
    }
    stream.set_plain_content(output.into_bytes());
    stream.dict.remove(b"Filter");
    let mut saved = Vec::new();
    pdf.save_to(&mut saved).map_err(|error| {
        FolioError::Other(format!("could not prepare font for re-subsetting: {error}"))
    })?;
    Ok(Some(saved))
}

/// Redraw `span` as a run of one glyph the font already has, repeated so
/// that harumi's text search finds it exactly once on the page. Returns the
/// new bytes and the span pointing at that run, or None when no candidate
/// works.
pub(super) fn make_span_unique(
    bytes: &[u8],
    page_index: usize,
    span: &TextSpan,
) -> Result<Option<(Vec<u8>, TextSpan)>> {
    let pdf = lopdf::Document::load_mem(bytes)
        .map_err(|error| FolioError::Other(format!("could not reopen PDF: {error}")))?;
    let Some(page_id) = pdf.get_pages().values().nth(page_index).copied() else {
        return Ok(None);
    };
    let page_text = interpret_page(&pdf, page_id);
    let Ok(records) = select_span_records(&page_text, span) else {
        return Ok(None);
    };
    let anchor = records[0].start;
    let decoder = &page_text.decoders[records[0].font_id];
    let mut glyphs = decoder
        .reverse_map(span.font.embedded)
        .into_keys()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .collect::<Vec<_>>();
    // Rare-looking text first: capitals, lower case, digits, punctuation.
    glyphs.sort_unstable_by_key(|c| (!c.is_uppercase(), !c.is_lowercase(), !c.is_numeric(), *c));
    let page_number = u32::try_from(page_index + 1)
        .map_err(|_| FolioError::Other("page index is too large".into()))?;
    let left = RewriteLayout {
        align: LineAlign::Left,
        fit_width: false,
    };
    let length = span
        .text
        .chars()
        .filter(|c| !c.is_whitespace())
        .count()
        .max(3);
    for placeholder in glyphs
        .iter()
        .flat_map(|c| [length, length + 3].map(|n| c.to_string().repeat(n)))
        .take(24)
    {
        let Ok(pieces) = encode_for_span(&pdf, page_index, span, &placeholder, left) else {
            continue;
        };
        let unique = rewrite_span_in_place(
            bytes,
            Replacement::Pieces(pieces),
            page_index,
            span,
            &placeholder,
            left,
        )?;
        // harumi's own search (which also matches across adjacent runs)
        // must find the placeholder exactly once.
        let Ok(mut probe) = harumi::Document::from_bytes(&unique) else {
            continue;
        };
        if !matches!(
            probe
                .page(page_number)
                .and_then(|mut page| page.replace_text_preserve_font(&placeholder, &placeholder)),
            Ok(1)
        ) {
            continue;
        }
        let edited = lopdf::Document::load_mem(&unique)
            .map_err(|error| FolioError::Other(format!("could not reopen PDF: {error}")))?;
        let Some(edited_page) = edited.get_pages().values().nth(page_index).copied() else {
            return Ok(None);
        };
        let edited_text = interpret_page(&edited, edited_page);
        let Some(record) = edited_text.records.iter().find(|record| {
            record.font_resource == span.font.resource
                && record.text == placeholder
                && distance(record.start, anchor) < 0.5
        }) else {
            continue;
        };
        let ShowSource::Page(stream_index) = record.source else {
            continue;
        };
        let mut unique_span = span.clone();
        unique_span.text = placeholder;
        unique_span.id.stream_index = stream_index;
        unique_span.id.first_op_index = record.offset;
        return Ok(Some((unique, unique_span)));
    }
    Ok(None)
}
