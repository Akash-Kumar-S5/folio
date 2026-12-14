use folio_core::PdfDocument;
use std::path::PathBuf;
use std::process::Command;

fn workspace() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scratch(name: &str) -> PathBuf {
    let path = workspace().join("target/tmp/textedit-glyphs").join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    path
}

fn wide_quartz_fixture() -> PathBuf {
    let source = workspace().join("fixtures/fonts/quartz-mixed.pdf");
    let mut pdf = lopdf::Document::load(&source).unwrap();
    let page_id = *pdf.get_pages().values().next().unwrap();
    pdf.get_object_mut(page_id)
        .unwrap()
        .as_dict_mut()
        .unwrap()
        .set(
            "MediaBox",
            lopdf::Object::Array(vec![
                lopdf::Object::Integer(0),
                lopdf::Object::Integer(0),
                lopdf::Object::Integer(2400),
                lopdf::Object::Integer(792),
            ]),
        );
    let output = scratch("wide-quartz.pdf");
    pdf.save(&output).unwrap();
    output
}

fn all_ascii_and_mac_roman_symbols() -> String {
    let mut chars = (0x21u8..=0x7e).map(char::from).collect::<Vec<_>>();
    chars.insert(chars.len() / 2, ' ');
    chars.extend(['‘', '’', '“', '”', '–', '—', '€']);
    chars.into_iter().collect()
}

fn fixture_without_installed_face() -> PathBuf {
    let source = workspace().join("fixtures/fonts/quartz-mixed.pdf");
    let mut pdf = lopdf::Document::load(&source).unwrap();
    for object in pdf.objects.values_mut() {
        let Ok(font) = object.as_dict_mut() else {
            continue;
        };
        if font
            .get(b"Subtype")
            .ok()
            .and_then(|value| value.as_name().ok())
            != Some(b"TrueType")
        {
            continue;
        }
        if font
            .get(b"BaseFont")
            .ok()
            .and_then(|value| value.as_name().ok())
            != Some(b"AAAAAE+HelveticaNeue")
        {
            continue;
        }
        font.set(
            "BaseFont",
            lopdf::Object::Name(b"ZZZZZZ+FolioMissingInstalledFace".to_vec()),
        );
    }
    let output = scratch("missing-installed-face.pdf");
    pdf.save(&output).unwrap();
    output
}

#[test]
fn courier_font_renders_printable_ascii_and_mac_roman_symbols() {
    let input = wide_quartz_fixture();
    let mut document = PdfDocument::open(&input).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.font.base_font.contains("CourierNewPSMT"))
        .unwrap();
    let replacement = all_ascii_and_mac_roman_symbols();
    let before = document.page_text(0).unwrap();

    let outcome = document.edit_span(&span.id, &replacement).unwrap();
    assert!(outcome.font_preserved, "{outcome:?}");
    assert_eq!(
        document.page_text(0).unwrap(),
        before.replacen(&span.text, &replacement, 1)
    );

    let output = scratch("courier-all-glyphs.pdf");
    document.save(&output).unwrap();
    let reopened = PdfDocument::open(&output).unwrap();
    assert!(reopened.page_text(0).unwrap().contains(&replacement));

    let checker = workspace().join("scripts/editcheck.swift");
    let check = Command::new("swift")
        .arg(checker)
        .arg(input)
        .arg(output)
        .arg("0")
        .arg(&span.text)
        .arg(&replacement)
        .current_dir(workspace())
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "editcheck failed:\n{}{}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );
}

#[test]
fn courier_ascii_quote_round_trip_preserves_the_straight_quote_glyph() {
    let input = workspace().join("fixtures/fonts/quartz-mixed.pdf");
    let mut document = PdfDocument::open(&input).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.font.base_font.contains("CourierNewPSMT"))
        .unwrap();
    let replacement = "fn main() { println!(\"ok\"); }";
    let before = document.page_text(0).unwrap();

    let outcome = document.edit_span(&span.id, replacement).unwrap();
    assert!(outcome.font_preserved, "{outcome:?}");
    assert_eq!(
        document.page_text(0).unwrap(),
        before.replacen(&span.text, replacement, 1)
    );

    let output = scratch("courier-quotes.pdf");
    document.save(&output).unwrap();
    let checker = workspace().join("scripts/editcheck.swift");
    let check = Command::new("swift")
        .arg(checker)
        .arg(input)
        .arg(output)
        .arg("0")
        .arg(&span.text)
        .arg(replacement)
        .current_dir(workspace())
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "quote editcheck failed:\n{}{}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );
}

#[test]
fn missing_installed_face_reports_fallback_glyphs() {
    let input = fixture_without_installed_face();
    let mut document = PdfDocument::open(&input).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.font.base_font.contains("FolioMissingInstalledFace"))
        .unwrap();
    let outcome = document.edit_span(&span.id, "Helvetica €").unwrap();
    assert!(!outcome.font_preserved, "{outcome:?}");
    assert!(!outcome.resubset, "{outcome:?}");
    assert_eq!(outcome.substituted_chars, vec!['€']);
    assert!(outcome.substitute_font.is_some(), "{outcome:?}");
    assert!(document.page_text(0).unwrap().contains("Helvetica €"));

    let image = document.render_page(0, 1.0).unwrap();
    let x0 = span.rect.x.floor().max(0.0) as u32;
    let y0 = span.rect.y.floor().max(0.0) as u32;
    let x1 = (span.rect.x + span.rect.w).ceil().max(0.0) as u32;
    let y1 = (span.rect.y + span.rect.h).ceil().max(0.0) as u32;
    let has_ink = (y0..y1.min(image.height)).any(|y| {
        (x0..x1.min(image.width)).any(|x| {
            let index = ((y * image.width + x) * 4) as usize;
            image.rgba[index..index + 3]
                .iter()
                .any(|channel| *channel < 245)
        })
    });
    assert!(has_ink, "fallback edit has no visible glyph ink");
}
