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

pub(super) fn repair_stream_lengths(bytes: &[u8]) -> Result<Vec<u8>> {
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
    let source_records = page_text
        .records
        .iter()
        .filter(|record| {
            record.source == ShowSource::Page(stream_index)
                && record.font_resource == span.font.resource
        })
        .collect::<Vec<_>>();
    let squash = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let wanted = squash(&span.text);
    let start_record_index = source_records
        .iter()
        .position(|record| record.offset == span.id.first_op_index)
        .or_else(|| {
            source_records
                .iter()
                .position(|record| !record.text.trim().is_empty() && wanted.starts_with(&squash(&record.text)))
        })
        .ok_or_else(|| FolioError::Other("could not locate selected show operation".into()))?;
    let first_record = source_records[start_record_index];
    let mut selected = Vec::new();
    let mut selected_text = String::new();
    for record in source_records.iter().skip(start_record_index) {
        if (record.start.1 - first_record.start.1).abs() > (span.size * 0.25).max(1.5) {
            break;
        }
        if !selected.is_empty() && record.start.0 < first_record.start.0 - 1.0 {
            break;
        }
        let next = format!("{selected_text}{}", record.text);
        if !wanted.starts_with(&squash(&next)) && !squash(&record.text).is_empty() {
            break;
        }
        selected.push(*record);
        selected_text = next;
        if squash(&selected_text) == wanted {
            break;
        }
    }
    if squash(&selected_text) != wanted {
        return Err(FolioError::Other(format!(
            "could not map selected text {:?} to its show operations (mapped {:?})",
            span.text, selected_text
        )));
    }
    // Trailing whitespace-only ops of the same line belong to the span too.
    let selected_offsets: std::collections::HashSet<usize> =
        selected.iter().map(|record| record.offset).collect();
    let selected_indices = original_lex
        .iter()
        .enumerate()
        .filter_map(|(index, operation)| selected_offsets.contains(&operation.offset).then_some(index))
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
        Replacement::Codes(codes) => Operation::new("Tj", vec![Object::String(codes, StringFormat::Hexadecimal)]),
        Replacement::Harumi { bytes, new_text, measured_width: width } => {
            measured_width = (width > 0.0).then_some(width);
            harumi_replacement_op(bytes, page_index, span, new_text, first_record)?
        }
    };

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
        && text_to_user > 0.0 && horizontal_text_scale > 0.0 {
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

    let mut output = Vec::<Operation>::with_capacity(original_ops.operations.len() + 2);
    for (index, operation) in original_ops.operations.into_iter().enumerate() {
        if index == first_selected {
            if let Some(scale) = fit_scale {
                output.push(Operation::new("Tz", vec![Object::Real(f64::from(scale))]));
            }
            output.push(replacement_op.clone());
            if fit_scale.is_some() {
                output.push(Operation::new("Tz", vec![Object::Real(f64::from(prior_scale))]));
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
            .map_err(|error| FolioError::Other(format!("could not encode edited text stream: {error}")))?,
    );
    let mut bytes = Vec::new();
    original
        .save_to(&mut bytes)
        .map_err(|error| FolioError::Other(format!("could not save edited text stream: {error}")))?;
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
            FolioError::Other(format!("could not locate replacement show operation for {new_text:?}"))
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
    let ops = lopdf::content::Content::decode(&data)
        .map_err(|error| FolioError::Other(format!("could not decode replacement text stream: {error}")))?;
    let lex = lex_content(&data);
    if lex.len() != ops.operations.len() {
        return Err(FolioError::Other("replacement lexer and operator decoder disagreed".into()));
    }
    let index = lex
        .iter()
        .position(|operation| operation.offset == target.offset)
        .ok_or_else(|| FolioError::Other("replacement operator offset was not found".into()))?;
    Ok(ops.operations[index].clone())
}

/// Advance of a Tj/TJ operation in text space (before Tm × CTM).
fn show_op_width(decoder: &FontDecoder<'_>, operation: &lopdf::content::Operation, record: &ShowRecord) -> f32 {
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
fn with_leading_adjustment(operation: lopdf::content::Operation, adjust: f32) -> lopdf::content::Operation {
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
