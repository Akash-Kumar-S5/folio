//! Layout and width regression coverage for in-place text edits.
//!
//! These tests intentionally use the committed font corpus so the same PDF
//! content operators that exercise layout in production are covered.

use folio_core::PdfDocument;
use folio_core::textedit::EditOptions;
use lopdf::{Document, Object, Stream, dictionary};
use std::{fs, path::PathBuf};

fn font_pdfs() -> Vec<PathBuf> {
    fn visit(directory: &std::path::Path, files: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(directory) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                visit(&path, files);
            } else if path.extension().is_some_and(|ext| ext == "pdf") {
                files.push(path);
            }
        }
    }

    let mut files = Vec::new();
    visit(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts"),
        &mut files,
    );
    files.sort();
    files
}

fn first_editable_span(path: &std::path::Path) -> (PdfDocument, folio_core::textedit::TextSpan) {
    let document = PdfDocument::open(path).expect("open font corpus PDF");
    for page in 0..document.page_count() {
        if let Some(span) = document
            .text_spans(page)
            .expect("extract text spans")
            .into_iter()
            .find(|span| !span.text.trim().is_empty())
        {
            return (document, span);
        }
    }
    panic!("{} contains no editable text", path.display());
}

fn fixture(content: &str, bold: bool) -> (PdfDocument, PathBuf) {
    let mut pdf = Document::with_version("1.5");
    let pages_id = pdf.new_object_id();
    let regular = pdf.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica"
    });
    let bold_id = pdf.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica-Bold"
    });
    let mut fonts = dictionary! { "F1" => regular };
    if bold {
        fonts.set("F2", bold_id);
    }
    let content_id = pdf.add_object(Stream::new(dictionary! {}, content.as_bytes().to_vec()));
    let page_id = pdf.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 300.into(), 300.into()],
        "Resources" => dictionary! { "Font" => fonts },
        "Contents" => content_id,
    });
    pdf.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages", "Kids" => vec![page_id.into()], "Count" => 1
        }),
    );
    let catalog_id = pdf.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    pdf.trailer.set("Root", catalog_id);
    let serial = NEXT_FIXTURE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path =
        std::env::temp_dir().join(format!("folio-layout-{}-{serial}.pdf", std::process::id()));
    pdf.save(&path).expect("write lopdf layout fixture");
    let document = PdfDocument::open(&path).expect("open lopdf layout fixture");
    (document, path)
}

static NEXT_FIXTURE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn find_span(document: &PdfDocument, text: &str) -> folio_core::textedit::TextSpan {
    document
        .text_spans(0)
        .expect("extract fixture spans")
        .into_iter()
        .find(|span| span.text.trim() == text)
        .unwrap_or_else(|| panic!("fixture has no span {text:?}"))
}

fn show_text(text: &str) -> String {
    format!("({text})")
}

#[test]
fn corpus_exercises_longer_and_shorter_replacements_with_stable_origin() {
    let paths = font_pdfs();
    assert!(
        !paths.is_empty(),
        "fixtures/fonts must contain PDF fixtures"
    );
    for path in paths {
        let (mut document, span) = first_editable_span(&path);
        let original_x = span.rect.x;
        let longer = format!("{} wide", span.text.trim());
        document
            .edit_span(&span.id, &longer)
            .unwrap_or_else(|error| panic!("long edit failed in {}: {error}", path.display()));
        let edited = document
            .text_spans(span.page)
            .expect("re-extract longer text")
            .into_iter()
            .find(|candidate| candidate.text == longer)
            .expect("long replacement should remain one span");
        assert!(
            (edited.rect.x - original_x).abs() <= 1.5,
            "longer replacement moved its left origin in {}: {} -> {}",
            path.display(),
            original_x,
            edited.rect.x
        );
    }
}

#[test]
fn shorter_replacement_keeps_the_original_left_origin() {
    let source = "BT /F1 12 Tf 1 0 0 1 30 220 Tm (MMMMMMMM) Tj ET";
    let (mut document, path) = fixture(source, false);
    let original = find_span(&document, "MMMMMMMM");
    let original_x = original.rect.x;
    document
        .edit_span(&original.id, "M")
        .expect("shorten fixture line");
    let edited = find_span(&document, "M");
    assert!((edited.rect.x - original_x).abs() <= 1.5);
    let _ = fs::remove_file(path);
}

#[test]
fn edit_spans_crossing_show_operations_remain_one_span_and_keep_its_origin() {
    for path in font_pdfs() {
        let (mut document, span) = first_editable_span(&path);
        let original_x = span.rect.x;
        let replacement = format!("{}!", span.text.trim());
        if document.edit_span(&span.id, &replacement).is_err() {
            continue;
        }
        let extracted = document
            .text_spans(span.page)
            .expect("extract edited spans");
        let matching: Vec<_> = extracted
            .iter()
            .filter(|candidate| candidate.text == replacement)
            .collect();
        assert_eq!(
            matching.len(),
            1,
            "edited run split or duplicated in {}",
            path.display()
        );
        assert!((matching[0].rect.x - original_x).abs() <= 1.5);
    }
}

#[test]
fn width_change_does_not_reposition_unedited_text_on_the_same_page() {
    for path in font_pdfs() {
        let (mut document, span) = first_editable_span(&path);
        let before = document
            .text_spans(span.page)
            .expect("extract original spans");
        let replacement = format!("{} extra words", span.text.trim());
        if document.edit_span(&span.id, &replacement).is_err() {
            continue;
        }
        let after = document
            .text_spans(span.page)
            .expect("extract edited spans");
        for original in before.iter().filter(|candidate| candidate.id != span.id) {
            let Some(unchanged) = after
                .iter()
                .find(|candidate| candidate.text == original.text)
            else {
                continue;
            };
            assert!(
                (unchanged.rect.x - original.rect.x).abs() <= 1.0
                    && (unchanged.rect.y - original.rect.y).abs() <= 1.0,
                "width change moved unrelated text in {}",
                path.display()
            );
        }
    }
}

#[test]
fn centred_and_right_aligned_lines_keep_their_alignment_anchor() {
    // Helvetica's width for four capital I glyphs is 4 * 278/1000 * 12pt.
    let original_width = 4.0 * 278.0 / 1000.0 * 12.0;
    for (x, alignment) in [
        (150.0 - original_width / 2.0, "centre"),
        (260.0 - original_width, "right"),
    ] {
        let source = format!("BT /F1 12 Tf 1 0 0 1 {x} 220 Tm (IIII) Tj ET");
        let (mut document, path) = fixture(&source, false);
        let original = find_span(&document, "IIII");
        let old_center = original.rect.x + original.rect.w / 2.0;
        let old_right = original.rect.x + original.rect.w;
        document
            .edit_span(&original.id, "MMMMMMMM")
            .expect("edit aligned line");
        let edited = find_span(&document, "MMMMMMMM");
        let moved = if alignment == "centre" {
            (edited.rect.x + edited.rect.w / 2.0 - old_center).abs()
        } else {
            (edited.rect.x + edited.rect.w - old_right).abs()
        };
        assert!(
            moved <= 1.5,
            "{alignment} anchor moved by {moved:.2}pt (old x/w={}, {}; new x/w={}, {})",
            original.rect.x,
            original.rect.w,
            edited.rect.x,
            edited.rect.w
        );
        let _ = fs::remove_file(path);
    }
}

#[test]
fn unchanged_tj_text_and_its_layout_survive_an_edit() {
    let source = format!(
        "BT /F1 12 Tf 1 0 0 1 30 220 Tm {} Tj ET\nBT /F1 12 Tf 1 0 0 1 30 180 Tm [(KEEP) -80 ( ME)] TJ ET",
        show_text("replace")
    );
    let (mut document, path) = fixture(&source, false);
    let keep = find_span(&document, "KEEP ME");
    let before = (keep.rect.x, keep.rect.y, keep.rect.w, keep.rect.h);
    let target = find_span(&document, "replace");
    document
        .edit_span(&target.id, "updated")
        .expect("edit first line");
    let unchanged = find_span(&document, "KEEP ME");
    assert_eq!(
        (
            unchanged.rect.x,
            unchanged.rect.y,
            unchanged.rect.w,
            unchanged.rect.h
        ),
        before,
        "untouched TJ text changed its placement or extent"
    );
    let edited_path = path.with_extension("edited.pdf");
    document.save(&edited_path).expect("save edited fixture");
    let saved = Document::load(&edited_path).expect("reload edited fixture");
    let page_id = *saved.get_pages().values().next().expect("fixture page");
    let content = lopdf::content::Content::decode(&saved.get_page_content(page_id))
        .expect("decode edited content");
    let untouched_array = content.operations.iter().find_map(|operation| {
        if operation.operator != "TJ" {
            return None;
        }
        operation
            .operands
            .first()
            .and_then(|operand| operand.as_array().ok())
    });
    let items = untouched_array.expect("untouched TJ array should remain");
    assert_eq!(items.len(), 3, "untouched TJ array elements were changed");
    assert_eq!(items[0].as_str().expect("first TJ string"), b"KEEP");
    assert_eq!(items[1].as_i64().expect("kerning adjustment"), -80);
    assert_eq!(items[2].as_str().expect("last TJ string"), b" ME");
    let _ = fs::remove_file(path);
    let _ = fs::remove_file(edited_path);
}

#[test]
fn span_across_multiple_tj_and_tj_array_shows_edits_as_one_run() {
    let source = "BT /F1 12 Tf 1 0 0 1 30 220 Tm (split) Tj [( span) -20 ( here)] TJ ET";
    let (mut document, path) = fixture(source, false);
    let span = find_span(&document, "split span here");
    document
        .edit_span(&span.id, "joined text")
        .expect("edit multi-op span");
    let edited = document
        .text_spans(0)
        .expect("extract edited spans")
        .into_iter()
        .filter(|candidate| candidate.text.trim() == "joined text")
        .count();
    assert_eq!(edited, 1, "multi-op replacement should remain one span");
    let _ = fs::remove_file(path);
}

#[test]
fn editing_regular_text_leaves_bold_word_inside_the_line_intact() {
    let source =
        "BT /F1 12 Tf 1 0 0 1 30 220 Tm (left ) Tj /F2 12 Tf (BOLD) Tj /F1 12 Tf ( right) Tj ET";
    let (mut document, path) = fixture(source, true);
    let regular = find_span(&document, "left");
    document
        .edit_span(&regular.id, "beginning")
        .expect("edit regular run");
    let spans = document.text_spans(0).expect("extract mixed-font line");
    assert!(spans.iter().any(|span| span.text.trim() == "beginning"));
    assert!(
        spans
            .iter()
            .any(|span| span.text.trim() == "BOLD" && span.font.bold)
    );
    assert!(spans.iter().any(|span| span.text.trim() == "right"));
    let _ = fs::remove_file(path);
}

#[test]
fn width_change_fits_to_original_width_with_tz() {
    let scaled = "BT /F1 12 Tf 50 Tz 1 0 0 1 30 220 Tm (IIII) Tj ET";
    let unscaled = "BT /F1 12 Tf 100 Tz 1 0 0 1 30 220 Tm (MMMMMMMM) Tj ET";
    let (mut document, scaled_path) = fixture(scaled, false);
    let initial = find_span(&document, "IIII");
    let initial_width = initial.rect.w;
    document
        .edit_span_with(&initial.id, "MMMMMMMM", EditOptions { fit_width: true })
        .expect("edit scaled text");
    let scaled_width = find_span(&document, "MMMMMMMM").rect.w;
    let (reference, reference_path) = fixture(unscaled, false);
    let unscaled_width = find_span(&reference, "MMMMMMMM").rect.w;
    assert!(
        (scaled_width - initial_width).abs() <= 1.5,
        "fit-to-width did not retain initial width: old={initial_width}, new={scaled_width}, unscaled={unscaled_width}"
    );
    let edited_path = scaled_path.with_extension("fit.pdf");
    document.save(&edited_path).expect("save fitted fixture");
    let edited_pdf = Document::load(&edited_path).expect("reload fitted fixture");
    let page_id = *edited_pdf
        .get_pages()
        .values()
        .next()
        .expect("fixture page");
    let fitted_content = lopdf::content::Content::decode(&edited_pdf.get_page_content(page_id))
        .expect("decode fitted content");
    assert!(
        fitted_content.operations.iter().any(|operation| {
            operation.operator == "Tz"
                && operation
                    .operands
                    .first()
                    .and_then(|value| value.as_float().ok())
                    .is_some_and(|scale| scale < 50.0)
        }),
        "fit-to-width should write a narrower Tz value"
    );
    let _ = fs::remove_file(scaled_path);
    let _ = fs::remove_file(reference_path);
    let _ = fs::remove_file(edited_path);
}

#[test]
fn default_edit_keeps_natural_width_and_existing_tz() {
    // Fit-to-width is opt-in: a plain edit_span keeps the 50% Tz and lets the
    // line grow to the new text's natural width.
    let (mut document, path) = fixture("BT /F1 12 Tf 50 Tz 1 0 0 1 30 220 Tm (IIII) Tj ET", false);
    let initial = find_span(&document, "IIII");
    document
        .edit_span(&initial.id, "MMMMMMMM")
        .expect("edit scaled text");
    let edited = find_span(&document, "MMMMMMMM");
    // 8 × M (833/1000) × 12pt × 50%.
    let natural = 8.0 * 0.833 * 12.0 * 0.5;
    assert!(
        (edited.rect.w - natural).abs() <= 1.5,
        "default edit should keep natural width {natural:.2}, got {:.2}",
        edited.rect.w
    );
    assert!(
        (edited.rect.x - initial.rect.x).abs() <= 0.5,
        "left origin moved"
    );
    let _ = fs::remove_file(path);
}
