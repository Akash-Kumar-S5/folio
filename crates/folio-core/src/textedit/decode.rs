use super::*;

pub(super) fn family_name(base_font: &str) -> String {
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

pub(super) fn is_monospace(family: &str) -> bool {
    let family = family.to_ascii_lowercase();
    ["mono", "courier", "menlo", "consolas", "typewriter"]
        .iter()
        .any(|s| family.contains(s))
}

pub(super) fn is_serif(family: &str) -> bool {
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

pub(super) fn page_font_map(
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

pub(super) fn resolve<'a>(
    pdf: &'a lopdf::Document,
    object: &'a lopdf::Object,
) -> Option<&'a lopdf::Object> {
    match object {
        lopdf::Object::Reference(id) => pdf.get_object(*id).ok(),
        other => Some(other),
    }
}

pub(super) fn number(object: &lopdf::Object) -> f32 {
    object
        .as_float()
        .or_else(|_| object.as_i64().map(|value| value as f32))
        .unwrap_or(0.0)
}

pub(super) fn is_standard14(name: &str) -> bool {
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

// ---------------------------------------------------------------------------
// P3: per-font decoding used by the content-stream interpreter in parse.rs.

/// Identity facts for one font dictionary: (base_font, family, kind, embedded, subset).
pub(super) fn font_identity(
    pdf: &lopdf::Document,
    font: &lopdf::Dictionary,
) -> (String, String, FontKind, bool, bool) {
    let base_font = font
        .get(b"BaseFont")
        .ok()
        .and_then(|object| object.as_name().ok())
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .unwrap_or_default();
    let subtype = font
        .get(b"Subtype")
        .ok()
        .and_then(|object| object.as_name().ok())
        .unwrap_or_default();
    let kind = match subtype {
        b"Type0" => FontKind::Type0Cid,
        b"TrueType" => FontKind::TrueType,
        b"Type3" => FontKind::Type3,
        _ if is_standard14(&base_font.to_ascii_lowercase()) => FontKind::Std14,
        _ => FontKind::Type1,
    };
    let descriptor = descendant_font(pdf, font)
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
        .is_some_and(|prefix| prefix.len() == 6 && base_font.contains('+'));
    let family = family_name(&base_font);
    (base_font, family, kind, embedded, subset)
}

/// (bold, italic) from the font name, falling back to descriptor flags.
pub(super) fn font_style(pdf: &lopdf::Document, font: &lopdf::Dictionary) -> (bool, bool) {
    let name = font
        .get(b"BaseFont")
        .ok()
        .and_then(|object| object.as_name().ok())
        .map(|name| String::from_utf8_lossy(name).to_ascii_lowercase())
        .unwrap_or_default();
    let flags = descendant_font(pdf, font)
        .and_then(|dict| dict.get(b"FontDescriptor").ok())
        .or_else(|| font.get(b"FontDescriptor").ok())
        .and_then(|value| resolve(pdf, value))
        .and_then(|object| object.as_dict().ok())
        .and_then(|descriptor| descriptor.get(b"Flags").ok())
        .and_then(|value| value.as_i64().ok())
        .unwrap_or(0);
    let bold = ["bold", "black", "heavy", "semibold", "demi"]
        .iter()
        .any(|s| name.contains(s))
        || flags & (1 << 18) != 0;
    let italic = name.contains("italic") || name.contains("oblique") || flags & (1 << 6) != 0;
    (bold, italic)
}

fn descendant_font<'a>(
    pdf: &'a lopdf::Document,
    font: &'a lopdf::Dictionary,
) -> Option<&'a lopdf::Dictionary> {
    font.get(b"DescendantFonts")
        .ok()
        .and_then(|value| resolve(pdf, value))
        .and_then(|object| object.as_array().ok())
        .and_then(|array| array.first())
        .and_then(|value| resolve(pdf, value))
        .and_then(|object| object.as_dict().ok())
}

/// Everything needed to turn show-string bytes into Unicode and advances.
pub(super) struct FontDecoder<'a> {
    encoding: Option<lopdf::Encoding<'a>>,
    two_byte: bool,
    widths: std::collections::HashMap<u32, f32>,
    default_width: f32,
    /// Glyph-space → text-space scale (0.001, or FontMatrix[0] for Type3).
    scale: f32,
}

impl<'a> FontDecoder<'a> {
    pub(super) fn new(pdf: &'a lopdf::Document, font: &'a lopdf::Dictionary) -> Self {
        let (_, _, kind, _, _) = font_identity(pdf, font);
        let encoding = if font.has_type(b"Font") {
            font.get_font_encoding(pdf).ok()
        } else {
            None
        };
        let two_byte = kind == FontKind::Type0Cid;
        let mut widths = std::collections::HashMap::new();
        let mut default_width = 0.0;
        if two_byte {
            if let Some(cid) = descendant_font(pdf, font) {
                default_width = cid.get(b"DW").ok().map(number).unwrap_or(1000.0);
                if let Some(array) = cid
                    .get(b"W")
                    .ok()
                    .and_then(|value| resolve(pdf, value))
                    .and_then(|object| object.as_array().ok())
                {
                    parse_cid_widths(pdf, array, &mut widths);
                }
            }
        } else {
            let first = font
                .get(b"FirstChar")
                .ok()
                .and_then(|value| value.as_i64().ok())
                .unwrap_or(0);
            if let Some(array) = font
                .get(b"Widths")
                .ok()
                .and_then(|value| resolve(pdf, value))
                .and_then(|object| object.as_array().ok())
            {
                for (index, width) in array.iter().enumerate() {
                    let width = resolve(pdf, width).map(number).unwrap_or(0.0);
                    widths.insert((first + index as i64).max(0) as u32, width);
                }
            }
            default_width = font
                .get(b"FontDescriptor")
                .ok()
                .and_then(|value| resolve(pdf, value))
                .and_then(|object| object.as_dict().ok())
                .and_then(|descriptor| descriptor.get(b"MissingWidth").ok())
                .map(number)
                .unwrap_or(if widths.is_empty() { 556.0 } else { 0.0 });
        }
        let scale = if kind == FontKind::Type3 {
            font.get(b"FontMatrix")
                .ok()
                .and_then(|value| resolve(pdf, value))
                .and_then(|object| object.as_array().ok())
                .and_then(|array| array.first())
                .map(number)
                .filter(|value| *value != 0.0)
                .unwrap_or(0.001)
        } else {
            0.001
        };
        Self {
            encoding,
            two_byte,
            widths,
            default_width,
            scale,
        }
    }

    /// Split a show string into character codes.
    pub(super) fn codes(&self, bytes: &[u8]) -> Vec<(u32, bool)> {
        if self.two_byte {
            bytes
                .chunks(2)
                .map(|pair| {
                    let code = pair
                        .iter()
                        .fold(0u32, |acc, byte| acc << 8 | u32::from(*byte));
                    (code, false)
                })
                .collect()
        } else {
            bytes
                .iter()
                .map(|byte| (u32::from(*byte), *byte == 32))
                .collect()
        }
    }

    /// Horizontal advance of one code in text space, per unit font size.
    pub(super) fn advance(&self, code: u32) -> f32 {
        self.widths
            .get(&code)
            .copied()
            .unwrap_or(self.default_width)
            * self.scale
    }

    /// Advance (per unit font size) for every character the font has a known
    /// width for, found by decoding each code in its width table.
    pub(super) fn char_widths(&self) -> std::collections::HashMap<char, f32> {
        let mut out = std::collections::HashMap::new();
        for (code, _) in &self.widths {
            let bytes = if self.two_byte {
                vec![(code >> 8) as u8, *code as u8]
            } else if *code <= 0xFF {
                vec![*code as u8]
            } else {
                continue;
            };
            let text = self.decode(&bytes);
            let mut chars = text.chars();
            if let (Some(character), None) = (chars.next(), chars.next()) {
                out.entry(character).or_insert_with(|| self.advance(*code));
            }
        }
        out
    }

    /// Advance used for characters with no known width.
    /// True when the font dictionary carries real glyph widths (not std14).
    pub(super) fn has_widths(&self) -> bool {
        !self.widths.is_empty()
    }

    pub(super) fn fallback_advance(&self) -> f32 {
        let known: Vec<f32> = self.widths.values().copied().filter(|w| *w > 0.0).collect();
        if known.is_empty() {
            self.default_width.max(500.0) * self.scale
        } else {
            known.iter().sum::<f32>() / known.len() as f32 * self.scale
        }
    }

    /// Bytes per character code (2 for composite fonts).
    pub(super) fn code_len(&self) -> usize {
        if self.two_byte { 2 } else { 1 }
    }

    pub(super) fn decode(&self, bytes: &[u8]) -> String {
        if let Some(encoding) = &self.encoding
            && let Ok(text) = lopdf::Document::decode_text(encoding, bytes)
        {
            return text;
        }
        bytes.iter().map(|byte| char::from(*byte)).collect()
    }

    /// Character → code bytes for every glyph this font can already draw.
    /// Embedded fonts only offer codes with a real width (the glyph is in
    /// the subset); non-embedded simple fonts offer their whole encoding.
    pub(super) fn reverse_map(&self, embedded: bool) -> std::collections::HashMap<char, Vec<u8>> {
        let mut map = std::collections::HashMap::new();
        let present = |code: u32| {
            if !embedded && !self.two_byte {
                return true;
            }
            self.widths.get(&code).is_some_and(|width| *width > 0.0)
        };
        let mut add = |code: u32, bytes: Vec<u8>| {
            let text = self.decode(&bytes);
            let mut chars = text.chars();
            if let (Some(character), None) = (chars.next(), chars.next())
                && character != '\u{fffd}'
                && present(code)
            {
                map.entry(character).or_insert(bytes);
            }
        };
        if self.two_byte {
            let mut codes: Vec<u32> = self.widths.keys().copied().collect();
            codes.sort_unstable();
            for code in codes {
                add(code, vec![(code >> 8) as u8, code as u8]);
            }
        } else {
            for code in 0u32..=255 {
                add(code, vec![code as u8]);
            }
        }
        map
    }

    /// Code for one character not found by `reverse_map`: for composite
    /// fonts, the ToUnicode reverse lookup (glyphs whose width is /DW are
    /// not listed in /W), accepted only if it decodes back to the character.
    pub(super) fn encode_extra(&self, character: char) -> Option<Vec<u8>> {
        if !self.two_byte {
            return None;
        }
        let encoding = self.encoding.as_ref()?;
        let mut buffer = [0u8; 4];
        let bytes = encoding.string_to_bytes(character.encode_utf8(&mut buffer));
        (bytes.len() == 2 && self.decode(&bytes).chars().eq(std::iter::once(character)))
            .then_some(bytes)
    }

    /// Default space advance in thousandths of an em, for kerning in a
    /// space the font has no glyph for.
    pub(super) fn space_advance(&self) -> f32 {
        250.0
    }
}

fn parse_cid_widths(
    pdf: &lopdf::Document,
    array: &[lopdf::Object],
    widths: &mut std::collections::HashMap<u32, f32>,
) {
    let mut index = 0;
    while index < array.len() {
        let first = resolve(pdf, &array[index]).map(number).unwrap_or(0.0) as u32;
        match array.get(index + 1).and_then(|value| resolve(pdf, value)) {
            Some(lopdf::Object::Array(list)) => {
                for (offset, width) in list.iter().enumerate() {
                    widths.insert(first + offset as u32, number(width));
                }
                index += 2;
            }
            Some(last) => {
                let last = number(last) as u32;
                let width = array.get(index + 2).map(number).unwrap_or(0.0);
                for code in first..=last.min(first.saturating_add(0xFFFF)) {
                    widths.insert(code, width);
                }
                index += 3;
            }
            None => break,
        }
    }
}
