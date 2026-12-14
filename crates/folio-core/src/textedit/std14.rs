//! Post-edit fixes for simple fonts using WinAnsiEncoding (standard-14 and
//! other non-embedded Type1/TrueType fonts).
//!
//! harumi's re-encoder maps U+002D '-' to 0xAD. In WinAnsiEncoding 0xAD is
//! also named `hyphen`, so it renders the same, but text extractors (PDFKit,
//! editcheck.swift, copy/paste) read it as U+00AD SOFT HYPHEN. Rewrite those
//! bytes back to 0x2D in the edited show strings.

use super::*;
use lopdf::Object;

/// Rewrite 0xAD → 0x2D in show strings of `span`'s font on its page, when the
/// font is a simple WinAnsi font and the user did not type a soft hyphen.
pub(super) fn fix_winansi_hyphens(
    bytes: &[u8],
    span: &TextSpan,
    new_text: &str,
) -> Result<Vec<u8>> {
    if !new_text.contains('-') || new_text.contains('\u{00AD}') {
        return Ok(bytes.to_vec());
    }
    let mut pdf = lopdf::Document::load_mem(bytes)
        .map_err(|error| FolioError::Other(format!("could not reopen edited PDF: {error}")))?;
    let Some(page_id) = pdf.get_pages().values().nth(span.page).copied() else {
        return Ok(bytes.to_vec());
    };
    if !font_is_winansi_simple(&pdf, page_id, &span.font.resource) {
        return Ok(bytes.to_vec());
    }
    let mut changed = false;
    for stream_id in pdf.get_page_contents(page_id) {
        let Ok(stream) = pdf.get_object(stream_id).and_then(Object::as_stream) else {
            continue;
        };
        let Ok(data) = stream
            .decompressed_content()
            .or_else(|_| Ok::<_, lopdf::Error>(stream.content.clone()))
        else {
            continue;
        };
        let Ok(mut content) = lopdf::content::Content::decode(&data) else {
            continue;
        };
        let mut font = None::<Vec<u8>>;
        let mut stream_changed = false;
        for operation in &mut content.operations {
            match operation.operator.as_str() {
                "Tf" => {
                    font = match operation.operands.first() {
                        Some(Object::Name(name)) => Some(name.clone()),
                        _ => None,
                    };
                }
                "Tj" | "'" | "\"" | "TJ"
                    if font.as_deref() == Some(span.font.resource.as_bytes()) =>
                {
                    for operand in &mut operation.operands {
                        stream_changed |= fix_operand(operand);
                    }
                }
                _ => {}
            }
        }
        if stream_changed {
            let encoded = content.encode().map_err(|error| {
                FolioError::Other(format!("could not encode text operators: {error}"))
            })?;
            let stream = pdf
                .get_object_mut(stream_id)
                .and_then(Object::as_stream_mut)
                .map_err(|error| FolioError::Other(error.to_string()))?;
            stream.set_plain_content(encoded);
            changed = true;
        }
    }
    if !changed {
        return Ok(bytes.to_vec());
    }
    let mut output = Vec::new();
    pdf.save_to(&mut output)
        .map_err(|error| FolioError::Other(format!("could not save hyphen fix: {error}")))?;
    Ok(output)
}

fn fix_operand(operand: &mut Object) -> bool {
    match operand {
        Object::String(bytes, _) => {
            let mut changed = false;
            for byte in bytes.iter_mut() {
                if *byte == 0xAD {
                    *byte = b'-';
                    changed = true;
                }
            }
            changed
        }
        Object::Array(items) => items
            .iter_mut()
            .fold(false, |acc, item| fix_operand(item) | acc),
        _ => false,
    }
}

/// True for a simple font whose encoding is WinAnsi and whose Differences (if
/// any) do not remap 0x2D or 0xAD.
fn font_is_winansi_simple(pdf: &lopdf::Document, page_id: lopdf::ObjectId, resource: &str) -> bool {
    let Some(font) = page_font_dict(pdf, page_id, resource) else {
        return false;
    };
    let subtype = font
        .get(b"Subtype")
        .and_then(Object::as_name)
        .unwrap_or_default();
    if !matches!(subtype, b"Type1" | b"TrueType" | b"MMType1") {
        return false;
    }
    match font
        .get(b"Encoding")
        .ok()
        .and_then(|value| resolve(pdf, value))
    {
        Some(Object::Name(name)) => name.as_slice() == b"WinAnsiEncoding",
        Some(Object::Dictionary(encoding)) => {
            let base_ok = encoding
                .get(b"BaseEncoding")
                .and_then(Object::as_name)
                .is_ok_and(|name| name == b"WinAnsiEncoding");
            let remaps_hyphen = encoding
                .get(b"Differences")
                .ok()
                .and_then(|value| resolve(pdf, value))
                .and_then(|value| value.as_array().ok())
                .is_some_and(|differences| {
                    let mut code = 0i64;
                    differences.iter().any(|item| match item {
                        Object::Integer(value) => {
                            code = *value;
                            false
                        }
                        Object::Name(_) => {
                            let hit = code == 0x2D || code == 0xAD;
                            code += 1;
                            hit
                        }
                        _ => false,
                    })
                });
            base_ok && !remaps_hyphen
        }
        _ => false,
    }
}

fn page_font_dict<'a>(
    pdf: &'a lopdf::Document,
    page_id: lopdf::ObjectId,
    resource: &str,
) -> Option<&'a lopdf::Dictionary> {
    let mut id = page_id;
    for _ in 0..32 {
        let dictionary = pdf.get_object(id).ok()?.as_dict().ok()?;
        if let Some(fonts) = dictionary
            .get(b"Resources")
            .ok()
            .and_then(|value| resolve(pdf, value))
            .and_then(|value| value.as_dict().ok())
            .and_then(|resources| resources.get(b"Font").ok())
            .and_then(|value| resolve(pdf, value))
            .and_then(|value| value.as_dict().ok())
        {
            return fonts
                .get(resource.as_bytes())
                .ok()
                .and_then(|value| resolve(pdf, value))
                .and_then(|value| value.as_dict().ok());
        }
        id = dictionary.get(b"Parent").ok()?.as_reference().ok()?;
    }
    None
}
