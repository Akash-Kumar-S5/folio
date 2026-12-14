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
        let glyph_name = glyph_name(&character.to_string());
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

/// The font dictionary named `resource` on a page, following inherited
/// `/Resources` up the page tree.
pub(super) fn page_font_dict<'a>(
    pdf: &'a lopdf::Document,
    page_id: lopdf::ObjectId,
    resource: &str,
) -> Option<&'a lopdf::Dictionary> {
    let mut id = page_id;
    for _ in 0..32 {
        let dictionary = pdf.get_object(id).ok()?.as_dict().ok()?;
        if let Some(resources) = dictionary
            .get(b"Resources")
            .ok()
            .and_then(|object| resolve(pdf, object))
            .and_then(|object| object.as_dict().ok())
        {
            return resources
                .get(b"Font")
                .ok()
                .and_then(|object| resolve(pdf, object))
                .and_then(|object| object.as_dict().ok())
                .and_then(|fonts| fonts.get(resource.as_bytes()).ok())
                .and_then(|object| resolve(pdf, object))
                .and_then(|object| object.as_dict().ok());
        }
        id = dictionary.get(b"Parent").ok()?.as_reference().ok()?;
    }
    None
}

/// Character → one-byte code under a simple font's own `/Encoding`
/// (WinAnsi, MacRoman, Standard, Differences), whatever glyphs it embeds.
pub(super) fn encoding_codes(
    pdf: &lopdf::Document,
    font: &lopdf::Dictionary,
) -> std::collections::HashMap<char, u8> {
    FontDecoder::new(pdf, font)
        .reverse_map(false)
        .into_iter()
        .filter_map(|(character, code)| (code.len() == 1).then(|| (character, code[0])))
        .collect()
}

pub(super) fn simple_font_code_for_pdf(
    pdf: &lopdf::Document,
    page_id: lopdf::ObjectId,
    resource: &str,
    character: char,
) -> Result<u8> {
    use lopdf::Object;

    let font = page_font_dict(pdf, page_id, resource)
        .ok_or_else(|| FolioError::Other("simple font resource was not found".into()))?;
    if let Some(code) = encoding_codes(pdf, font).get(&character) {
        return Ok(*code);
    }
    let glyph_name = glyph_name(&character.to_string());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printable_ascii_and_mac_roman_punctuation_codes_do_not_collide() {
        let mut seen = std::collections::HashMap::new();
        for character in (0x20u8..=0x7e)
            .map(char::from)
            .chain(['‘', '’', '“', '”', '–', '—'])
        {
            let code = simple_font_code(character).unwrap();
            assert_eq!(seen.insert(code, character), None, "code {code:#04x}");
        }
        assert_eq!(simple_font_code('€'), None);
        assert_eq!(glyph_name_for_character('€'), Some("Euro"));
    }

    #[test]
    fn euro_difference_is_assigned_to_its_allocated_code() {
        use lopdf::{Dictionary, Object};

        let mut font = Dictionary::new();
        font.set("Encoding", Object::Name(b"MacRomanEncoding".to_vec()));
        append_encoding_differences(&mut font, &std::collections::HashMap::from([('€', 0x80)]))
            .unwrap();

        let encoding = font.get(b"Encoding").unwrap().as_dict().unwrap();
        assert_eq!(
            encoding.get(b"BaseEncoding").unwrap().as_name().unwrap(),
            b"MacRomanEncoding"
        );
        let differences = encoding.get(b"Differences").unwrap().as_array().unwrap();
        assert!(
            matches!(differences.as_slice(), [Object::Integer(128), Object::Name(name)] if name == b"Euro")
        );
    }
}

/// Encode `text` into one-byte codes of a simple font, using the base
/// encoding for ASCII/MacRoman symbols and the font's /Differences for the
/// codes `expand_simple_true_type_font` allocated.
pub(super) fn encode_simple_font_text(
    bytes: &[u8],
    page_index: usize,
    resource: &str,
    text: &str,
) -> Result<Vec<u8>> {
    let pdf = lopdf::Document::load_mem(bytes).map_err(|error| {
        FolioError::Other(format!("could not reopen expanded font PDF: {error}"))
    })?;
    let page_id = *pdf
        .get_pages()
        .values()
        .nth(page_index)
        .ok_or(FolioError::PageOutOfRange(page_index))?;
    text.chars()
        .map(|character| simple_font_code_for_pdf(&pdf, page_id, resource, character))
        .collect()
}

/// A PDF glyph name for `text` (one character, or a ligature's characters)
/// following the Adobe Glyph List conventions: common names for ASCII and
/// the standard ligatures, `uniXXXX` (concatenated for ligatures) otherwise.
pub(super) fn glyph_name(text: &str) -> String {
    const ASCII: [&str; 95] = [
        "space",
        "exclam",
        "quotedbl",
        "numbersign",
        "dollar",
        "percent",
        "ampersand",
        "quotesingle",
        "parenleft",
        "parenright",
        "asterisk",
        "plus",
        "comma",
        "hyphen",
        "period",
        "slash",
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "colon",
        "semicolon",
        "less",
        "equal",
        "greater",
        "question",
        "at",
        "A",
        "B",
        "C",
        "D",
        "E",
        "F",
        "G",
        "H",
        "I",
        "J",
        "K",
        "L",
        "M",
        "N",
        "O",
        "P",
        "Q",
        "R",
        "S",
        "T",
        "U",
        "V",
        "W",
        "X",
        "Y",
        "Z",
        "bracketleft",
        "backslash",
        "bracketright",
        "asciicircum",
        "underscore",
        "grave",
        "a",
        "b",
        "c",
        "d",
        "e",
        "f",
        "g",
        "h",
        "i",
        "j",
        "k",
        "l",
        "m",
        "n",
        "o",
        "p",
        "q",
        "r",
        "s",
        "t",
        "u",
        "v",
        "w",
        "x",
        "y",
        "z",
        "braceleft",
        "bar",
        "braceright",
        "asciitilde",
    ];
    match text {
        "ff" | "\u{FB00}" => return "ff".into(),
        "fi" | "\u{FB01}" => return "fi".into(),
        "fl" | "\u{FB02}" => return "fl".into(),
        "ffi" | "\u{FB03}" => return "ffi".into(),
        "ffl" | "\u{FB04}" => return "ffl".into(),
        _ => {}
    }
    let mut chars = text.chars();
    if let (Some(character), None) = (chars.next(), chars.clone().next()) {
        if (' '..='~').contains(&character) {
            return ASCII[(character as u32 - 0x20) as usize].into();
        }
        if let Some(name) = glyph_name_for_character(character) {
            return name.into();
        }
        if (character as u32) > 0xFFFF {
            return format!("u{:05X}", character as u32);
        }
    }
    let mut name = String::from("uni");
    for unit in text.encode_utf16() {
        name.push_str(&format!("{unit:04X}"));
    }
    name
}
