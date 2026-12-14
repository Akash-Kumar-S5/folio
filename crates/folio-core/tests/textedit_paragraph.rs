//! P8 — multi-line paragraph editing on fixtures/fonts/multiline-paragraph.pdf
//! (Quartz, Georgia TrueType subset, 4 left-aligned body lines at 19pt leading).

use folio_core::PdfDocument;
use folio_core::textedit::{Paragraph, ParagraphAlign};
use std::path::PathBuf;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/multiline-paragraph.pdf")
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn body(doc: &PdfDocument) -> Paragraph {
    doc.paragraphs(0)
        .unwrap()
        .into_iter()
        .find(|p| p.text.starts_with("Folio edits"))
        .unwrap_or_else(|| {
            panic!(
                "body paragraph not found: {:?}",
                doc.paragraphs(0)
                    .unwrap()
                    .iter()
                    .map(|p| &p.text)
                    .collect::<Vec<_>>()
            )
        })
}

fn save_copy(doc: &PdfDocument, name: &str) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/textedit_paragraph");
    std::fs::create_dir_all(&dir).unwrap();
    doc.save(&dir.join(name)).unwrap();
}

const ORIGINAL: &str = "Folio edits existing PDF lines directly inside the page content stream while \
keeping the original font, point size, colour, and baseline intact. Each wrapped \
line below sits at its own vertical coordinate so click-to-edit targets one line \
cleanly without disturbing neighbouring lines in the paragraph.";

/// Words only from the original paragraph, so every glyph is already in the subset.
const SHORTER: &str =
    "Folio edits the original font, point size, and colour of each line in the paragraph.";
const LONGER: &str = "Folio edits existing PDF lines directly inside the page content stream while \
keeping the original font, point size, colour, and baseline intact. Each wrapped \
line below sits at its own vertical coordinate so click-to-edit targets one line \
cleanly without disturbing neighbouring lines in the paragraph. Folio edits each \
line in the original font while keeping the point size and colour intact, so the \
paragraph stays one paragraph.";

fn assert_geometry_kept(before: &Paragraph, after: &Paragraph) {
    assert_eq!(after.align, ParagraphAlign::Left);
    assert!(
        (after.lines[0].rect.x - before.lines[0].rect.x).abs() < 1.0,
        "left edge moved"
    );
    assert!(
        (after.lines[0].baseline - before.lines[0].baseline).abs() < 0.5,
        "first baseline moved"
    );
    for pair in after.lines.windows(2) {
        let gap = pair[1].baseline - pair[0].baseline;
        assert!(
            (gap - before.leading).abs() < 0.5,
            "leading changed: {gap} vs {}",
            before.leading
        );
    }
    for line in &after.lines {
        assert_eq!(
            line.font.resource, before.lines[0].font.resource,
            "font resource changed"
        );
        assert!(
            (line.size - before.lines[0].size).abs() < 0.1,
            "size changed"
        );
    }
}

#[test]
fn groups_body_lines_into_one_left_aligned_paragraph() {
    let doc = PdfDocument::open(&fixture()).unwrap();
    let paragraphs = doc.paragraphs(0).unwrap();
    assert_eq!(
        paragraphs.len(),
        2,
        "heading + body: {:?}",
        paragraphs.iter().map(|p| &p.text).collect::<Vec<_>>()
    );
    assert_eq!(paragraphs[0].text, "Multi-Line Paragraph Sample");
    let body = &paragraphs[1];
    assert_eq!(body.lines.len(), 4);
    assert_eq!(body.text, normalize(ORIGINAL));
    assert_eq!(body.align, ParagraphAlign::Left);
    assert!(
        (body.leading - 19.0).abs() < 0.5,
        "leading {}",
        body.leading
    );
    assert_eq!(body.lines[0].font.resource, "TT2");
}

#[test]
fn wrap_reproduces_original_line_breaks() {
    let doc = PdfDocument::open(&fixture()).unwrap();
    let body = body(&doc);
    let wrapped = doc.wrap_paragraph_text(&body.id, &body.text).unwrap();
    let original: Vec<String> = body.lines.iter().map(|l| normalize(&l.text)).collect();
    assert_eq!(wrapped, original, "column width {}", body.column_width);
}

#[test]
fn same_line_count_edit_rewrites_in_place() {
    let mut doc = PdfDocument::open(&fixture()).unwrap();
    let before = body(&doc);
    let new_text = ORIGINAL.replace("intact.", "kept.");
    let outcome = doc.edit_paragraph(&before.id, &new_text).unwrap();
    save_copy(&doc, "same_count.pdf");
    assert!(outcome.font_preserved(), "{outcome:?}");
    assert_eq!(outcome.added_lines + outcome.removed_lines, 0);
    let after = body(&doc);
    assert_eq!(normalize(&after.text), normalize(&new_text));
    assert_eq!(after.lines.len(), outcome.lines.len());
    assert_geometry_kept(&before, &after);
    let page = normalize(&doc.page_text(0).unwrap());
    assert!(
        page.contains("Multi-Line Paragraph Sample"),
        "heading changed: {page}"
    );
    assert!(page.contains("baseline kept."), "{page}");
}

#[test]
fn longer_text_adds_lines_at_the_same_leading() {
    let mut doc = PdfDocument::open(&fixture()).unwrap();
    let before = body(&doc);
    let outcome = doc.edit_paragraph(&before.id, LONGER).unwrap();
    save_copy(&doc, "longer.pdf");
    assert!(outcome.added_lines >= 1, "{outcome:?}");
    assert!(outcome.font_preserved(), "{outcome:?}");
    let after = body(&doc);
    assert_eq!(after.lines.len(), before.lines.len() + outcome.added_lines);
    assert_eq!(normalize(&after.text), normalize(LONGER));
    assert_geometry_kept(&before, &after);
    assert!(
        after.column_width <= before.column_width + 1.0,
        "re-wrapped lines overflow the column: {} > {}",
        after.column_width,
        before.column_width
    );
    let page = normalize(&doc.page_text(0).unwrap());
    for line in &outcome.lines {
        assert!(
            page.contains(&normalize(line)),
            "PDFKit misses line {line:?} in {page:?}"
        );
    }
}

#[test]
fn shorter_text_removes_lines() {
    let mut doc = PdfDocument::open(&fixture()).unwrap();
    let before = body(&doc);
    let outcome = doc.edit_paragraph(&before.id, SHORTER).unwrap();
    save_copy(&doc, "shorter.pdf");
    assert!(outcome.removed_lines >= 1, "{outcome:?}");
    let after = body(&doc);
    assert_eq!(normalize(&after.text), normalize(SHORTER));
    assert_geometry_kept(&before, &after);
    let page = normalize(&doc.page_text(0).unwrap());
    assert!(
        !page.contains("neighbouring"),
        "removed line still drawn: {page}"
    );
    assert_eq!(
        page,
        normalize(&format!("Multi-Line Paragraph Sample {SHORTER}"))
    );
}

#[test]
fn reopened_file_keeps_the_edit() {
    let mut doc = PdfDocument::open(&fixture()).unwrap();
    let before = body(&doc);
    doc.edit_paragraph(&before.id, LONGER).unwrap();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/textedit_paragraph");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("reopen.pdf");
    doc.save(&path).unwrap();
    let reopened = PdfDocument::open(&path).unwrap();
    assert_eq!(normalize(&body(&reopened).text), normalize(LONGER));
}

#[test]
fn rewrapped_short_lines_are_not_stretched() {
    // A re-wrapped line must keep its natural width; fit-to-width (Tz) would
    // stretch "paragraph." across the whole old line.
    let mut doc = PdfDocument::open(&fixture()).unwrap();
    let before = body(&doc);
    doc.edit_paragraph(&before.id, SHORTER).unwrap();
    let after = body(&doc);
    let last = after.lines.last().unwrap();
    assert_eq!(normalize(&last.text), "paragraph.");
    // "paragraph." in 13pt Georgia is about 65pt wide.
    assert!(
        last.rect.w < 90.0,
        "short line stretched to {}pt",
        last.rect.w
    );
    let mut longer = PdfDocument::open(&fixture()).unwrap();
    let id = body(&longer).id;
    longer.edit_paragraph(&id, LONGER).unwrap();
    let last = body(&longer).lines.last().unwrap().clone();
    assert!(
        last.rect.w < before.column_width * 0.8,
        "added short line stretched to {}pt (column {})",
        last.rect.w,
        before.column_width
    );
}

#[test]
fn explicit_newlines_are_hard_line_breaks() {
    let mut doc = PdfDocument::open(&fixture()).unwrap();
    let before = body(&doc);
    // Two short hard lines, then a long hard line that must wrap on its own.
    let text = "Folio edits each line.\r\nThe original font.\n".to_owned() + ORIGINAL;
    let wrapped = doc.wrap_paragraph_text(&before.id, &text).unwrap();
    assert_eq!(wrapped[0], "Folio edits each line.");
    assert_eq!(wrapped[1], "The original font.");
    assert_eq!(
        &wrapped[2..],
        &before
            .lines
            .iter()
            .map(|l| normalize(&l.text))
            .collect::<Vec<_>>()[..]
    );

    let outcome = doc.edit_paragraph(&before.id, &text).unwrap();
    assert_eq!(outcome.added_lines, 2);
    let spans = doc.text_spans(0).unwrap();
    let mut lines = spans
        .iter()
        .filter(|s| {
            s.font.resource == before.lines[0].font.resource
                && s.baseline > before.lines[0].baseline - 1.0
        })
        .collect::<Vec<_>>();
    lines.sort_by(|a, b| a.baseline.total_cmp(&b.baseline));
    let texts = lines.iter().map(|s| normalize(&s.text)).collect::<Vec<_>>();
    assert_eq!(texts, wrapped, "page lines differ from hard-wrapped text");
    // Short hard lines are not stretched to the column.
    assert!(
        lines[0].rect.w < before.column_width * 0.5,
        "hard line stretched: {}",
        lines[0].rect.w
    );
    for pair in lines.windows(2) {
        let step = pair[1].baseline - pair[0].baseline;
        assert!(
            (step - before.leading).abs() < 1.0,
            "leading changed: {step}"
        );
    }
    save_copy(&doc, "hard-breaks.pdf");
}

#[test]
fn empty_hard_line_leaves_a_blank_line_at_the_leading() {
    let mut doc = PdfDocument::open(&fixture()).unwrap();
    let before = body(&doc);
    doc.edit_paragraph(
        &before.id,
        "Folio edits each line.\n\nThe original font.\n\n",
    )
    .unwrap();
    let spans = doc.text_spans(0).unwrap();
    let first = spans
        .iter()
        .find(|s| normalize(&s.text) == "Folio edits each line.")
        .expect("first line");
    let third = spans
        .iter()
        .find(|s| normalize(&s.text) == "The original font.")
        .expect("third line");
    assert!(
        (third.baseline - first.baseline - 2.0 * before.leading).abs() < 1.0,
        "blank line did not keep one leading step: {} → {}",
        first.baseline,
        third.baseline
    );
    let body_lines = spans
        .iter()
        .filter(|s| s.font.resource == before.lines[0].font.resource && !s.text.trim().is_empty())
        .filter(|s| s.baseline > before.lines[0].baseline - 1.0)
        .count();
    assert_eq!(body_lines, 2, "other original lines should be gone");
    let mut fresh = PdfDocument::open(&fixture()).unwrap();
    let id = body(&fresh).id;
    let error = fresh.edit_paragraph(&id, "\n \r\n").unwrap_err();
    assert!(error.to_string().contains("cannot be empty"), "{error}");
}
