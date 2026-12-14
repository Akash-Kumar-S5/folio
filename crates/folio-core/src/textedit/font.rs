use super::*;

pub(super) fn missing_characters_in_subset(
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
pub(super) fn installed_font(font: &SpanFont, exact_only: bool) -> Option<(String, Vec<u8>)> {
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
            &["Helvetica Neue", "Arial", "Helvetica"]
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
        let Some(url_value) = (unsafe { descriptor.attribute(kCTFontURLAttribute) }) else {
            continue;
        };
        let Some(url) = url_value.downcast_ref::<CFURL>() else {
            continue;
        };
        let Some(path) = url.file_system_path(CFURLPathStyle::CFURLPOSIXPathStyle) else {
            continue;
        };
        let path = path.to_string();
        let extension = std::path::Path::new(&path)
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let ps_name = unsafe { descriptor.attribute(kCTFontNameAttribute) }
            .and_then(|value| value.downcast_ref::<CFString>().map(ToString::to_string))
            .unwrap_or(name);
        let bytes = if extension == "ttf" || extension == "otf" {
            std::fs::read(&path).ok()
        } else {
            // CoreText fonts may be installed as dfont, TTC, or an opaque
            // collection resource. Ask CoreText for the selected face's SFNT
            // tables instead of rejecting the face by its container suffix.
            coretext_font_data(&ps_name)
        };
        if let Some(bytes) = bytes {
            return Some((ps_name, bytes));
        }
    }
    None
}

#[cfg(target_os = "macos")]
pub(super) fn coretext_font_data(postscript_name: &str) -> Option<Vec<u8>> {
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
pub(super) fn build_sfnt(mut tables: std::collections::BTreeMap<u32, Vec<u8>>) -> Option<Vec<u8>> {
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
pub(super) fn installed_font(_font: &SpanFont, _exact_only: bool) -> Option<(String, Vec<u8>)> {
    None
}

pub(super) fn embedded_font_bytes(bytes: &[u8], page: usize, resource: &str) -> Option<Vec<u8>> {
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

pub(super) fn expand_simple_true_type_font(
    bytes: &[u8],
    page: usize,
    resource: &str,
    full_font: &[u8],
    old_text: &str,
    new_text: &str,
) -> Result<Option<Vec<u8>>> {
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
    let used_codes = used_simple_font_codes(&pdf, page_id, resource)?;
    // Codes come from the font's own /Encoding (WinAnsi, MacRoman, ...),
    // never an assumed one.
    let font = pdf
        .get_object(font_id)
        .and_then(Object::as_dict)
        .map_err(|error| FolioError::Other(error.to_string()))?;
    let descriptor_flags = font
        .get(b"FontDescriptor")
        .ok()
        .and_then(|object| resolve(&pdf, object))
        .and_then(|object| object.as_dict().ok())
        .and_then(|descriptor| descriptor.get(b"Flags").ok())
        .and_then(|object| object.as_i64().ok())
        .unwrap_or(0);
    // A symbolic font without /Encoding reaches its glyphs through the
    // subset's own cmap, which the full font does not share: its codes
    // cannot be kept, so it is not expanded (the caller substitutes).
    if font.get(b"Encoding").is_err() && descriptor_flags & 4 != 0 {
        return Ok(None);
    }
    let base_codes = encoding_codes(&pdf, font);
    let mut custom_codes = std::collections::HashMap::<char, u8>::new();
    let mut reserved_codes = used_codes;
    for character in new_text.chars() {
        if base_codes.contains_key(&character) || custom_codes.contains_key(&character) {
            continue;
        }
        let code = (0x80u8..=0xff)
            .chain(0x00u8..=0x7f)
            .find(|code| !reserved_codes.contains(code))
            .ok_or_else(|| FolioError::Other("simple TrueType font has no unused code".into()))?;
        custom_codes.insert(character, code);
        reserved_codes.insert(code);
    }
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
    for character in new_text.chars() {
        // New codes always need a width; existing codes only when the old
        // text did not draw that character (its glyph may be missing).
        let code = custom_codes.get(&character).copied().or_else(|| {
            (!old_text.contains(character))
                .then(|| base_codes.get(&character).copied())
                .flatten()
        });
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
    if !custom_codes.is_empty() {
        append_encoding_differences(font, &custom_codes)?;
    }
    let to_unicode = font
        .get(b"ToUnicode")
        .ok()
        .and_then(|object| object.as_reference().ok());
    // New codes must extract as their characters.
    if let Some(cmap_id) = to_unicode
        && !custom_codes.is_empty()
        && let Ok(stream) = pdf.get_object_mut(cmap_id).and_then(Object::as_stream_mut)
        && let Ok(data) = stream.decompressed_content()
    {
        let text = String::from_utf8_lossy(&data).into_owned();
        if let Some(at) = text.rfind("endcmap") {
            let mut entries = custom_codes.iter().collect::<Vec<_>>();
            entries.sort_by_key(|(_, code)| **code);
            let mut block = format!("{} beginbfchar\n", entries.len());
            for (character, code) in entries {
                let unicode: String = character
                    .encode_utf16(&mut [0; 2])
                    .iter()
                    .map(|unit| format!("{unit:04X}"))
                    .collect();
                block.push_str(&format!("<{code:02X}> <{unicode}>\n"));
            }
            block.push_str("endbfchar\n");
            let mut updated = text;
            updated.insert_str(at, &block);
            stream.set_plain_content(updated.into_bytes());
            stream.dict.remove(b"Filter");
        }
    }

    let mut output = Vec::new();
    pdf.save_to(&mut output).map_err(|error| {
        FolioError::Other(format!("could not save expanded TrueType font: {error}"))
    })?;
    Ok(Some(output))
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn coretext_resolves_helvetica_neue_style_faces_and_replacement_glyphs() {
        let mut replacement = (0x20u8..=0x7e).map(char::from).collect::<String>();
        replacement.push_str("‘’“”–—€");
        for (base_font, family, bold, italic) in [
            ("AAAAAF+HelveticaNeue-Bold", "Helvetica Neue", true, false),
            ("AAAAAH+HelveticaNeue-Italic", "Helvetica Neue", false, true),
        ] {
            let span_font = SpanFont {
                resource: String::new(),
                base_font: base_font.to_owned(),
                family: family.to_owned(),
                bold,
                italic,
                monospace: false,
                serif: false,
                kind: FontKind::TrueType,
                embedded: true,
                subset: true,
            };
            let (postscript_name, full_font) = installed_font(&span_font, true)
                .unwrap_or_else(|| panic!("CoreText did not resolve {base_font}"));
            assert!(
                replacement
                    .chars()
                    .all(|character| harumi::font_covers_char(&full_font, character)),
                "{postscript_name} is missing a replacement glyph"
            );
        }
    }
}

/// Whether `bytes` is a TrueType (glyf-outline) face, the only kind harumi
/// can subset and embed.
pub(super) fn is_glyf_font(bytes: &[u8]) -> bool {
    let read_u16 = |at: usize| {
        bytes
            .get(at..at + 2)
            .map(|b| u16::from_be_bytes([b[0], b[1]]) as usize)
    };
    let Some(tables) = read_u16(4) else {
        return false;
    };
    (0..tables).any(|index| bytes.get(12 + index * 16..16 + index * 16) == Some(b"glyf"))
}

/// An installed glyf-based face, as close to `font` as the fallbacks allow,
/// that has a glyph for every character of `text`.
pub(super) fn truetype_substitute(font: &SpanFont, text: &str) -> Option<(String, Vec<u8>)> {
    let style = match (font.bold, font.italic) {
        (true, true) => "-BoldItalic",
        (true, false) => "-Bold",
        (false, true) => "-Italic",
        (false, false) => "",
    };
    let families: &[&str] = if font.monospace {
        &["CourierNewPSMT", "Courier New", "Courier"]
    } else if font.serif {
        &["TimesNewRomanPSMT", "Times New Roman", "Georgia", "Times"]
    } else {
        &[
            "Helvetica",
            "ArialMT",
            "Arial",
            "Arial Unicode MS",
            "Verdana",
        ]
    };
    let mut names = Vec::new();
    for family in families {
        if !style.is_empty() {
            names.push(format!("{family}{style}"));
        }
        names.push((*family).to_owned());
    }
    names.push("ArialUnicodeMS".to_owned());
    names.into_iter().find_map(|name| {
        let candidate = SpanFont {
            base_font: name.clone(),
            family: name,
            ..font.clone()
        };
        installed_font(&candidate, true).filter(|(_, bytes)| {
            is_glyf_font(bytes)
                && text
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .all(|c| harumi::font_covers_char(bytes, c))
        })
    })
}
