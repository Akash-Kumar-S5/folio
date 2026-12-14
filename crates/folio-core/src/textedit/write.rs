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

pub(super) fn replace_simple_font_codes(
    bytes: &[u8],
    page_index: usize,
    resource: &str,
    text: &str,
) -> Result<Vec<u8>> {
    use lopdf::{Object, StringFormat};

    let mut pdf = lopdf::Document::load_mem(bytes)
        .map_err(|error| FolioError::Other(format!("could not reopen edited PDF: {error}")))?;
    let page_id = *pdf
        .get_pages()
        .values()
        .nth(page_index)
        .ok_or(FolioError::PageOutOfRange(page_index))?;
    let encoded = text
        .chars()
        .map(|character| simple_font_code_for_pdf(&pdf, page_id, resource, character))
        .collect::<Result<Vec<_>>>()?;
    let stream_ids = pdf
        .objects
        .iter()
        .filter_map(|(id, object)| object.as_stream().ok().map(|_| *id))
        .collect::<Vec<_>>();
    let mut contents = Vec::new();
    let mut content_ids = Vec::new();
    let mut flat = Vec::<u8>::new();
    let mut locations = Vec::<(usize, usize, usize, usize)>::new();
    for stream_id in stream_ids {
        let stream = pdf
            .get_object(stream_id)
            .and_then(Object::as_stream)
            .map_err(|error| FolioError::Other(error.to_string()))?;
        let Ok(stream_bytes) = stream.decompressed_content() else {
            continue;
        };
        let Ok(content) = lopdf::content::Content::decode(&stream_bytes) else {
            continue;
        };
        let content_index = contents.len();
        for (operation_index, operation) in content.operations.iter().enumerate() {
            match operation.operator.as_str() {
                "Tj" => {
                    if let Some(Object::String(bytes, _)) = operation.operands.first() {
                        for (byte_index, byte) in bytes.iter().enumerate() {
                            flat.push(*byte);
                            locations.push((content_index, operation_index, 0, byte_index));
                        }
                    }
                }
                "TJ" => {
                    if let Some(Object::Array(items)) = operation.operands.first() {
                        for (item_index, item) in items.iter().enumerate() {
                            if let Object::String(bytes, _) = item {
                                for (byte_index, byte) in bytes.iter().enumerate() {
                                    flat.push(*byte);
                                    locations.push((
                                        content_index,
                                        operation_index,
                                        item_index,
                                        byte_index,
                                    ));
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        contents.push(content);
        content_ids.push(stream_id);
    }
    let placeholders = flat
        .windows(encoded.len())
        .enumerate()
        .filter_map(|(offset, bytes)| {
            bytes.first().and_then(|first| {
                bytes
                    .iter()
                    .all(|byte| byte == first)
                    .then_some((offset, *first))
            })
        })
        .collect::<Vec<_>>();
    if placeholders.len() != 1 {
        return Err(FolioError::Other(format!(
            "placeholder text was not unique for font {resource} ({} matches for {} characters)",
            placeholders.len(),
            encoded.len()
        )));
    }
    let start = placeholders[0].0;
    let mut changed_contents = std::collections::HashSet::new();
    for (replacement, (content_index, operation_index, item_index, byte_index)) in encoded
        .iter()
        .copied()
        .zip(locations[start..start + encoded.len()].iter().copied())
    {
        let operation = &mut contents[content_index].operations[operation_index];
        let Object::Array(items) = operation.operands.first_mut().unwrap() else {
            let Object::String(bytes, format) = operation.operands.first_mut().unwrap() else {
                unreachable!()
            };
            bytes[byte_index] = replacement;
            *format = StringFormat::Hexadecimal;
            changed_contents.insert(content_index);
            continue;
        };
        let Object::String(bytes, format) = &mut items[item_index] else {
            unreachable!()
        };
        bytes[byte_index] = replacement;
        *format = StringFormat::Hexadecimal;
        changed_contents.insert(content_index);
    }
    for content_index in changed_contents {
        let stream = pdf
            .get_object_mut(content_ids[content_index])
            .and_then(Object::as_stream_mut)
            .map_err(|error| FolioError::Other(error.to_string()))?;
        stream.content = contents[content_index].encode().map_err(|error| {
            FolioError::Other(format!("could not encode text operators: {error}"))
        })?;
        stream.dict.remove(b"Filter");
        stream.dict.remove(b"DecodeParms");
    }
    let mut output = Vec::new();
    pdf.save_to(&mut output).map_err(|error| {
        FolioError::Other(format!("could not save corrected text codes: {error}"))
    })?;
    Ok(output)
}

/// Copy only the replacement show operation(s) produced by harumi back into
/// the original content stream. harumi is still useful for choosing the font
/// codes, but saving its whole rewritten stream can coalesce unrelated TJ
/// arrays and changes operators outside the selected span.
pub(super) fn rewrite_span_in_place(
    original_bytes: &[u8],
    harumi_bytes: &[u8],
    page_index: usize,
    span: &TextSpan,
    new_text: &str,
    fit_width: bool,
    measured_replacement_width: f32,
) -> Result<Vec<u8>> {
    use lopdf::{Object, content::Operation};

    let mut original = lopdf::Document::load_mem(original_bytes).map_err(|error| {
        FolioError::Other(format!("could not parse source text stream: {error}"))
    })?;
    let replacement = lopdf::Document::load_mem(harumi_bytes).map_err(|error| {
        FolioError::Other(format!("could not parse replacement text stream: {error}"))
    })?;
    let original_page = *original
        .get_pages()
        .values()
        .nth(page_index)
        .ok_or(FolioError::PageOutOfRange(page_index))?;
    let replacement_page = *replacement
        .get_pages()
        .values()
        .nth(page_index)
        .ok_or(FolioError::PageOutOfRange(page_index))?;
    let original_streams = original.get_page_contents(original_page);
    let replacement_streams = replacement.get_page_contents(replacement_page);
    let stream_index = span.id.stream_index;
    let original_stream_id = *original_streams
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

    let original_page_text = interpret_page(&original, original_page);
    let replacement_page_text = interpret_page(&replacement, replacement_page);
    let source_records = original_page_text
        .records
        .iter()
        .filter(|record| {
            record.source == ShowSource::Page(stream_index)
                && record.font_resource == span.font.resource
        })
        .collect::<Vec<_>>();
    let start_record_index = source_records
        .iter()
        .position(|record| record.offset == span.id.first_op_index)
        .or_else(|| {
            source_records
                .iter()
                .position(|record| record.text.trim_end() == span.text.trim())
        })
        .ok_or_else(|| FolioError::Other("could not locate selected show operation".into()))?;
    let first_record = source_records[start_record_index];
    let mut selected_offsets = Vec::new();
    let mut selected_text = String::new();
    for record in source_records.iter().skip(start_record_index) {
        if (record.start.1 - first_record.start.1).abs() > (span.size * 0.25).max(1.5) {
            break;
        }
        if !selected_text.is_empty() && record.start.0 < first_record.start.0 - 1.0 {
            break;
        }
        selected_offsets.push(record.offset);
        selected_text.push_str(&record.text);
        if selected_text.trim_end() == span.text.trim() {
            break;
        }
        if selected_text.len() >= span.text.len() + 4 {
            break;
        }
    }
    if selected_text.trim_end() != span.text.trim() {
        return Err(FolioError::Other(format!(
            "could not map selected text {:?} to its show operations (mapped {:?})",
            span.text, selected_text
        )));
    }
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

    let replacement_records = replacement_page_text
        .records
        .iter()
        .filter(|record| {
            matches!(record.source, ShowSource::Page(_))
                && record.font_resource == span.font.resource
                && record.text.trim_end() == new_text.trim()
        })
        .collect::<Vec<_>>();
    let target_record = replacement_records
        .into_iter()
        .min_by(|a, b| {
            let distance = |record: &ShowRecord| {
                (record.start.0 - first_record.start.0).powi(2)
                    + (record.start.1 - first_record.start.1).powi(2)
            };
            distance(a).total_cmp(&distance(b))
        })
        .ok_or_else(|| {
            let candidates = replacement_page_text
                .records
                .iter()
                .map(|record| {
                    format!(
                        "{:?}@{:?}/{}",
                        record.text, record.source, record.font_resource
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            FolioError::Other(format!(
                "could not locate replacement show operation for {new_text:?} ({candidates})"
            ))
        })?;
    let replacement_stream_index = match target_record.source {
        ShowSource::Page(index) => index,
        ShowSource::Form(_) => unreachable!("Form spans are read-only"),
    };
    let replacement_stream_id = *replacement_streams
        .get(replacement_stream_index)
        .ok_or_else(|| FolioError::Other("replacement content stream no longer exists".into()))?;
    let replacement_data = replacement
        .get_object(replacement_stream_id)
        .and_then(Object::as_stream)
        .map_err(|error| FolioError::Other(error.to_string()))?
        .decompressed_content()
        .map_err(|error| FolioError::Other(error.to_string()))?;
    let replacement_ops = lopdf::content::Content::decode(&replacement_data).map_err(|error| {
        FolioError::Other(format!("could not decode replacement text stream: {error}"))
    })?;
    let replacement_lex = lex_content(&replacement_data);
    if replacement_lex.len() != replacement_ops.operations.len() {
        return Err(FolioError::Other(
            "replacement lexer and operator decoder disagreed".into(),
        ));
    }
    let replacement_index = replacement_lex
        .iter()
        .position(|operation| operation.offset == target_record.offset)
        .ok_or_else(|| FolioError::Other("replacement operator offset was not found".into()))?;
    let replacement_op = replacement_ops.operations[replacement_index].clone();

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
    let horizontal = (target_record.end.1 - target_record.start.1).abs() < 1.0;
    let adjusted_scale =
        if fit_width && horizontal && span.rect.w > 0.0 && measured_replacement_width > 0.0 {
            prior_scale * span.rect.w / measured_replacement_width
        } else {
            prior_scale
        };
    let should_fit = (adjusted_scale - prior_scale).abs() > 0.01;

    let mut output = Vec::<Operation>::with_capacity(original_ops.operations.len() + 2);
    for (index, operation) in original_ops.operations.into_iter().enumerate() {
        if index == first_selected {
            if should_fit {
                output.push(Operation::new(
                    "Tz",
                    vec![Object::Real(f64::from(adjusted_scale))],
                ));
            }
            output.push(replacement_op.clone());
            if should_fit {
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
    stream.content = lopdf::content::Content { operations: output }
        .encode()
        .map_err(|error| {
            FolioError::Other(format!("could not encode edited text stream: {error}"))
        })?;
    stream.dict.remove(b"Filter");
    stream.dict.remove(b"DecodeParms");
    let mut bytes = Vec::new();
    original.save_to(&mut bytes).map_err(|error| {
        FolioError::Other(format!("could not save edited text stream: {error}"))
    })?;
    Ok(bytes)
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
