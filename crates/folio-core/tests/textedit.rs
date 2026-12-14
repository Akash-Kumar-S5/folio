use folio_core::{PdfDocument, textedit::FontKind};
use std::path::PathBuf;

fn sample() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample.pdf")
}

fn scratch(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/tmp/textedit")
        .join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    path
}

fn changed_pixels_outside_rect(
    before: &folio_core::RenderedPage,
    after: &folio_core::RenderedPage,
    rect: folio_core::PdfRect,
    pad_points: f32,
) -> usize {
    assert_eq!((before.width, before.height), (after.width, after.height));
    let left = ((rect.x - pad_points).max(0.0)) as u32;
    let top = ((rect.y - pad_points).max(0.0)) as u32;
    let right = ((rect.x + rect.w + pad_points).ceil() as u32).min(before.width);
    let bottom = ((rect.y + rect.h + pad_points).ceil() as u32).min(before.height);
    (0..before.height)
        .flat_map(|y| (0..before.width).map(move |x| (x, y)))
        .filter(|(x, y)| *x < left || *x >= right || *y < top || *y >= bottom)
        .filter(|(x, y)| {
            let offset = ((*y * before.width + *x) * 4) as usize;
            before.rgba[offset..offset + 4] != after.rgba[offset..offset + 4]
        })
        .count()
}

#[test]
fn spans_decode_sample_text_with_font_and_display_bounds() {
    let document = PdfDocument::open(&sample()).unwrap();
    let spans = document.text_spans(0).unwrap();
    assert!(!spans.is_empty());
    assert!(
        spans
            .iter()
            .any(|span| span.text.contains("Folio sample document"))
    );
    let target = spans
        .iter()
        .find(|span| span.text.contains("Folio sample document"))
        .unwrap();
    let hit = document
        .span_at(
            0,
            target.rect.x + target.rect.w / 2.0,
            target.rect.y + target.rect.h / 2.0,
        )
        .unwrap()
        .unwrap();
    assert_eq!(hit.id, target.id);
    let size = document.page_size(0).unwrap();
    for span in &spans {
        assert!(span.rect.x >= 0.0 && span.rect.y >= 0.0, "{span:?}");
        assert!(span.rect.x + span.rect.w <= size.width + 1.0, "{span:?}");
        assert!(span.rect.y + span.rect.h <= size.height + 1.0, "{span:?}");
        assert!(span.baseline >= 0.0 && span.baseline <= size.height + 1.0);
        assert!(!span.font.resource.is_empty());
    }
}

#[test]
fn preview_is_read_only_and_edit_preserves_the_original_font() {
    let mut document = PdfDocument::open(&sample()).unwrap();
    let before = document.page_text(0).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text.contains("Folio sample document"))
        .unwrap();
    let replacement = "Folio sample docum";
    let preview = document.preview_edit(&span.id, replacement).unwrap();
    assert!(preview.font_preserved);
    assert!(!preview.resubset);
    assert!(preview.substituted_chars.is_empty());
    assert_eq!(document.page_text(0).unwrap(), before);

    let outcome = document.edit_span(&span.id, replacement).unwrap();
    assert!(outcome.font_preserved);
    let expected_page_text = before.replacen("Folio sample document", replacement, 1);
    assert_eq!(document.page_text(0).unwrap(), expected_page_text);
    assert!(
        document
            .text_spans(0)
            .unwrap()
            .iter()
            .any(|span| span.text == replacement)
    );

    let output = scratch("edited.pdf");
    document.save(&output).unwrap();
    let reopened = PdfDocument::open(&output).unwrap();
    assert!(reopened.page_text(0).unwrap().contains(replacement));
    assert_eq!(
        reopened.page_text(1).unwrap(),
        PdfDocument::open(&sample()).unwrap().page_text(1).unwrap()
    );
}

#[test]
fn font_kind_is_exported_for_editor_metadata() {
    assert!(matches!(FontKind::Std14, FontKind::Std14));
}

#[test]
fn corpus_spans_are_individual_visual_lines() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts");
    for (file, expected) in [
        (
            "quartz-mixed.pdf",
            vec![
                "Folio Font Specimen",
                "Regular Georgia serif line for editing.",
                "Italic Georgia note with subtle emphasis.",
                "Helvetica Neue clean sans-serif body text.",
                "Helvetica Neue Bold section label.",
                "Courier New monospace code sample: let x = 42;",
                "Coloured crimson notice in Georgia Bold.",
                "Coloured teal caption in Helvetica Neue.",
            ],
        ),
        (
            "type0-identity.pdf",
            vec![
                "Type0 CIDFontType2 Identity-H Specimen",
                "Subset Georgia with 2-byte glyph IDs and ToUnicode.",
                "Budget €420.00 — Approved ∑ (Phase α–β)",
                "Coloured Identity-H line in deep teal.",
            ],
        ),
        (
            "std14-helvetica.pdf",
            vec![
                "Standard-14 Helvetica Heading",
                "Plain Helvetica body line without embedded font data.",
                "Helvetica Bold non-embedded line for style testing.",
                "Coloured Helvetica Oblique line in WinAnsi encoding.",
            ],
        ),
        (
            "rotated-90.pdf",
            vec![
                "Rotated Page Heading (90 deg)",
                "First line on rotated page in Helvetica Neue.",
                "Second line on rotated page in Courier New.",
            ],
        ),
        (
            "multiline-paragraph.pdf",
            vec![
                "Multi-Line Paragraph Sample",
                "Folio edits existing PDF lines directly inside the page content stream while",
                "keeping the original font, point size, colour, and baseline intact. Each wrapped",
                "line below sits at its own vertical coordinate so click-to-edit targets one line",
                "cleanly without disturbing neighbouring lines in the paragraph.",
            ],
        ),
    ] {
        let document = PdfDocument::open(&root.join(file)).unwrap();
        let spans = document.text_spans(0).unwrap();
        let text = spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<Vec<_>>();
        assert_eq!(text.len(), expected.len(), "{file}: unexpected span count");
        for line in expected {
            assert!(
                text.contains(&line),
                "{file}: missing {line:?}; got {text:?}"
            );
        }
        let size = document.page_size(0).unwrap();
        for span in spans {
            assert!(span.rect.w > 0.0 && span.rect.h > 0.0, "{file}: {span:?}");
            assert!(span.rect.x >= 0.0 && span.rect.y >= 0.0, "{file}: {span:?}");
            assert!(
                span.rect.x + span.rect.w <= size.width + 2.0,
                "{file}: {span:?}"
            );
            assert!(
                span.rect.y + span.rect.h <= size.height + 2.0,
                "{file}: {span:?}"
            );
        }
    }
}

fn font_fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/fonts")
        .join(name)
}

fn wide_font_fixture(source: &PathBuf, name: &str) -> PathBuf {
    let mut pdf = lopdf::Document::load(source).unwrap();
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
    // Producers clip to the original page (`0 0 612 792 re W n`); widen that
    // clip too, or long replacements are drawn but clipped away.
    for content_id in pdf.get_page_contents(page_id) {
        if let Ok(stream) = pdf
            .get_object_mut(content_id)
            .and_then(lopdf::Object::as_stream_mut)
        {
            let data = stream
                .decompressed_content()
                .unwrap_or_else(|_| stream.content.clone());
            let (from, to) = (b"0 0 612 792 re".as_slice(), b"0 0 2400 792 re".as_slice());
            if let Some(at) = data.windows(from.len()).position(|w| w == from) {
                let mut widened = data[..at].to_vec();
                widened.extend_from_slice(to);
                widened.extend_from_slice(&data[at + from.len()..]);
                stream.set_plain_content(widened);
            }
        }
    }
    let path = scratch(name);
    pdf.save(&path).unwrap();
    path
}

fn all_ascii_and_mac_roman_symbols() -> String {
    let mut ascii = (0x21u8..=0x7e).map(char::from).collect::<Vec<_>>();
    ascii.insert(ascii.len() / 2, ' ');
    ascii.extend(['‘', '’', '“', '”', '–', '—', '€']);
    ascii.into_iter().collect()
}

#[test]
fn standard_14_winansi_edit_keeps_font_resource_and_other_lines() {
    let mut document = PdfDocument::open(&font_fixture("std14-helvetica.pdf")).unwrap();
    let before = document.page_text(0).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text.starts_with("Plain Helvetica body"))
        .unwrap();
    assert_eq!(span.font.kind, FontKind::Std14, "{span:?}");
    let replacement = "Plain Helvetica € line.";
    let outcome = document.edit_span(&span.id, replacement).unwrap();
    assert!(outcome.font_preserved);
    assert_eq!(
        document.page_text(0).unwrap(),
        before.replacen(&span.text, replacement, 1)
    );
    let after = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == replacement)
        .unwrap();
    assert_eq!(after.font.resource, span.font.resource);
}

#[test]
fn embedded_subset_edit_with_existing_glyphs_keeps_same_resource() {
    let mut document = PdfDocument::open(&font_fixture("quartz-mixed.pdf")).unwrap();
    let before = document.page_text(0).unwrap();
    let before_render = document.render_page(0, 1.0).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text.starts_with("Regular Georgia serif"))
        .unwrap();
    assert!(span.font.embedded && span.font.subset);
    let replacement = "Regular Georgia serif line for edits.";
    let outcome = document.edit_span(&span.id, replacement).unwrap();
    assert!(outcome.font_preserved && !outcome.resubset);
    assert_eq!(
        document.page_text(0).unwrap(),
        before.replacen(&span.text, replacement, 1)
    );
    let edited = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == replacement)
        .unwrap();
    assert_eq!(edited.font.resource, span.font.resource);
    let after_render = document.render_page(0, 1.0).unwrap();
    assert_eq!(
        changed_pixels_outside_rect(&before_render, &after_render, span.rect, 2.0),
        0
    );
    let output = scratch("quartz-existing-glyphs.pdf");
    document.save(&output).unwrap();
    let reopened = PdfDocument::open(&output).unwrap();
    assert_eq!(
        reopened.page_text(0).unwrap(),
        before.replacen(&span.text, replacement, 1)
    );
}

#[test]
fn simple_truetype_subset_expands_from_the_installed_collection_face() {
    let mut document = PdfDocument::open(&font_fixture("quartz-mixed.pdf")).unwrap();
    let before_text = document.page_text(0).unwrap();
    let before_render = document.render_page(0, 1.0).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text.starts_with("Helvetica Neue clean"))
        .unwrap();
    let original_resource = span.font.resource.clone();
    let replacement = "Invoice ZQ-9876 paid in full!";
    let outcome = document.edit_span(&span.id, replacement).unwrap();
    assert!(outcome.font_preserved, "{outcome:?}");
    assert!(outcome.resubset, "{outcome:?}");
    assert!(outcome.substituted_chars.is_empty());
    let edited = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == replacement)
        .unwrap();
    assert_eq!(edited.font.resource, original_resource);
    let after_text = document.page_text(0).unwrap();
    assert_eq!(after_text, before_text.replacen(&span.text, replacement, 1));
    let after_render = document.render_page(0, 1.0).unwrap();
    assert_eq!(
        changed_pixels_outside_rect(&before_render, &after_render, span.rect, 2.0),
        0
    );
    let output = scratch("simple-tt-resubset.pdf");
    document.save(&output).unwrap();
    let reopened = PdfDocument::open(&output).unwrap();
    assert_eq!(reopened.page_text(0).unwrap(), after_text);
    let reopened_span = reopened
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == replacement)
        .unwrap();
    assert_eq!(reopened_span.font.resource, original_resource);
}

#[test]
fn type0_missing_glyph_is_resubset_and_drawn_in_original_font() {
    let mut document = PdfDocument::open(&font_fixture("type0-identity.pdf")).unwrap();
    let before = document.page_text(0).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text.starts_with("Budget €420"))
        .unwrap();
    assert_eq!(span.font.kind, FontKind::Type0Cid);
    let replacement = span.text.replace('β', "γ");
    let outcome = document.edit_span(&span.id, &replacement).unwrap();
    document.save(&scratch("type0-resubset.pdf")).unwrap();
    assert!(outcome.font_preserved, "{outcome:?}");
    assert!(outcome.resubset, "{outcome:?}");
    assert!(outcome.substituted_chars.is_empty());
    assert_eq!(
        document.page_text(0).unwrap(),
        before.replacen(&span.text, &replacement, 1)
    );
    let edited = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == replacement)
        .unwrap();
    assert_eq!(edited.font.resource, span.font.resource);
    assert_eq!(edited.font.base_font, span.font.base_font);
    let output = scratch("type0-resubset.pdf");
    document.save(&output).unwrap();
    let reopened = PdfDocument::open(&output).unwrap();
    assert!(reopened.page_text(0).unwrap().contains(&replacement));
}

#[test]
fn font_metadata_covers_weight_slant_color_and_standard14() {
    let quartz = PdfDocument::open(&font_fixture("quartz-mixed.pdf")).unwrap();
    let spans = quartz.text_spans(0).unwrap();
    let bold = spans
        .iter()
        .find(|span| span.text == "Helvetica Neue Bold section label.")
        .unwrap();
    assert!(bold.font.bold);
    let italic = spans
        .iter()
        .find(|span| span.text == "Italic Georgia note with subtle emphasis.")
        .unwrap();
    assert!(italic.font.italic && italic.font.serif);
    let crimson = spans
        .iter()
        .find(|span| span.text.starts_with("Coloured crimson"))
        .unwrap();
    assert!(
        crimson.color.r > crimson.color.g && crimson.color.r > crimson.color.b,
        "{crimson:?}"
    );
    assert_eq!(crimson.font.resource, "TT1");
    let std14 = PdfDocument::open(&font_fixture("std14-helvetica.pdf")).unwrap();
    assert!(
        std14
            .text_spans(0)
            .unwrap()
            .iter()
            .all(|span| span.font.kind == FontKind::Std14 && !span.font.embedded)
    );
}

#[test]
fn printable_ascii_and_mac_roman_symbols_render_in_every_corpus_font() {
    let corpus = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts");
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let checker = workspace.join("scripts/editcheck.swift");
    let replacement = all_ascii_and_mac_roman_symbols();
    let mut edit_index = 0;

    for file in [
        "quartz-mixed.pdf",
        "type0-identity.pdf",
        "std14-helvetica.pdf",
        "rotated-90.pdf",
        "multiline-paragraph.pdf",
    ] {
        let wide_input = wide_font_fixture(&corpus.join(file), &format!("wide-{file}"));
        let document = PdfDocument::open(&wide_input).unwrap();
        let spans = document.text_spans(0).unwrap();
        let mut resources = std::collections::HashSet::new();
        let selected = spans
            .into_iter()
            .filter(|span| resources.insert(span.font.resource.clone()))
            .collect::<Vec<_>>();

        for span in selected {
            let mut edited = PdfDocument::open(&wide_input).unwrap();
            let before = edited.page_text(0).unwrap();
            let outcome = edited.edit_span(&span.id, &replacement).unwrap();
            assert!(
                outcome.font_preserved,
                "{file} {}: {outcome:?}",
                span.font.resource
            );
            assert_eq!(
                edited.page_text(0).unwrap(),
                before.replacen(&span.text, &replacement, 1),
                "{file} {}",
                span.font.resource
            );

            let output = scratch(&format!("ascii-font-{edit_index}.pdf"));
            edited.save(&output).unwrap();
            let check = std::process::Command::new("swift")
                .arg(&checker)
                .arg(&wide_input)
                .arg(&output)
                .arg("0")
                .arg(&span.text)
                .arg(&replacement)
                .current_dir(&workspace)
                .output()
                .unwrap_or_else(|error| panic!("could not run PDF glyph checker: {error}"));
            assert!(
                check.status.success(),
                "{file} {} checker failed:\n{}{}",
                span.font.resource,
                String::from_utf8_lossy(&check.stdout),
                String::from_utf8_lossy(&check.stderr)
            );
            edit_index += 1;
        }
    }
}
