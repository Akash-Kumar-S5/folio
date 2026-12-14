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
