use super::*;

pub(super) fn simple_font_code(character: char) -> Option<u8> {
    if character.is_ascii() {
        return Some(character as u8);
    }
    Some(match character {
        '‘' => 0xD4,
        '’' => 0xD5,
        '“' => 0xD2,
        '”' => 0xD3,
        '–' => 0xD0,
        '—' => 0xD1,
        _ => return None,
    })
}

pub(super) fn append_encoding_differences(
    font: &mut lopdf::Dictionary,
    custom_codes: &std::collections::HashMap<char, u8>,
) -> Result<()> {
    use lopdf::Object;

    let encoding = font.get(b"Encoding").ok().cloned();
    let mut dictionary = match encoding {
        Some(Object::Dictionary(dictionary)) => dictionary,
        Some(Object::Name(base_encoding)) => {
            let mut dictionary = lopdf::Dictionary::new();
            dictionary.set("BaseEncoding", Object::Name(base_encoding));
            dictionary
        }
        _ => {
            let mut dictionary = lopdf::Dictionary::new();
            dictionary.set("BaseEncoding", Object::Name(b"MacRomanEncoding".to_vec()));
            dictionary
        }
    };
    let mut differences = dictionary
        .get(b"Differences")
        .ok()
        .and_then(|object| object.as_array().ok())
        .cloned()
        .unwrap_or_default();
    let mut entries = custom_codes.iter().collect::<Vec<_>>();
    entries.sort_by_key(|(character, _)| **character);
    for (character, code) in entries {
        let glyph_name = glyph_name_for_character(*character)
            .ok_or_else(|| FolioError::Other(format!("no PDF glyph name for {character:?}")))?;
        differences.push(Object::Integer(i64::from(*code)));
        differences.push(Object::Name(glyph_name.as_bytes().to_vec()));
    }
    dictionary.set("Differences", Object::Array(differences));
    font.set("Encoding", Object::Dictionary(dictionary));
    Ok(())
}

pub(super) fn glyph_name_for_character(character: char) -> Option<&'static str> {
    match character {
        '€' => Some("Euro"),
        _ => None,
    }
}

pub(super) fn simple_font_code_for_pdf(
    pdf: &lopdf::Document,
    page_id: lopdf::ObjectId,
    resource: &str,
    character: char,
) -> Result<u8> {
    use lopdf::Object;

    if let Some(code) = simple_font_code(character) {
        return Ok(code);
    }
    let glyph_name = glyph_name_for_character(character).ok_or_else(|| {
        FolioError::Other(format!("unsupported simple-font character {character:?}"))
    })?;
    let page = pdf
        .get_object(page_id)
        .and_then(lopdf::Object::as_dict)
        .map_err(|error| FolioError::Other(error.to_string()))?;
    let font = page
        .get(b"Resources")
        .ok()
        .and_then(|object| resolve(pdf, object))
        .and_then(|object| object.as_dict().ok())
        .and_then(|resources| resources.get(b"Font").ok())
        .and_then(|object| resolve(pdf, object))
        .and_then(|object| object.as_dict().ok())
        .and_then(|fonts| fonts.get(resource.as_bytes()).ok())
        .and_then(|object| resolve(pdf, object))
        .and_then(|object| object.as_dict().ok())
        .ok_or_else(|| FolioError::Other("simple font resource was not found".into()))?;
    let differences = font
        .get(b"Encoding")
        .ok()
        .and_then(|object| resolve(pdf, object))
        .and_then(|object| object.as_dict().ok())
        .and_then(|encoding| encoding.get(b"Differences").ok())
        .and_then(|object| resolve(pdf, object))
        .and_then(|object| object.as_array().ok())
        .ok_or_else(|| {
            FolioError::Other(format!("font has no Differences entry for {character:?}"))
        })?;
    let mut code = None::<i64>;
    for object in differences {
        match object {
            Object::Integer(value) => code = Some(*value),
            Object::Name(name) => {
                if name.as_slice() == glyph_name.as_bytes() {
                    if let Some(code) = code.filter(|code| (0..=255).contains(code)) {
                        return Ok(code as u8);
                    }
                }
                code = code.map(|value| value + 1);
            }
            _ => {}
        }
    }
    Err(FolioError::Other(format!(
        "custom glyph code for {character:?} was not found"
    )))
}
