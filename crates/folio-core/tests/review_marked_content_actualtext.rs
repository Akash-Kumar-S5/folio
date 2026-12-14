use folio_core::PdfDocument;
use lopdf::{Document, Object, Stream, dictionary};

fn fixture() -> Vec<u8> {
    let mut pdf = Document::with_version("1.5");
    let pages_id = pdf.new_object_id();
    let font_id = pdf.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let resources_id = pdf.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
    });
    let content_id = pdf.add_object(Stream::new(
        lopdf::Dictionary::new(),
        b"/Span << /ActualText (Original label) >> BDC BT /F1 12 Tf 72 700 Td (Original label) Tj ET EMC".to_vec(),
    ));
    let page_id = pdf.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => resources_id,
        "Contents" => content_id,
    });
    pdf.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![Object::Reference(page_id)],
            "Count" => 1,
        }),
    );
    let catalog_id = pdf.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    pdf.trailer.set("Root", catalog_id);
    let mut bytes = Vec::new();
    pdf.save_to(&mut bytes).unwrap();
    bytes
}

#[test]
fn edit_updates_actualtext_alongside_the_visible_show_operator() {
    let mut document = PdfDocument::open_bytes(&fixture()).unwrap();
    let before = document.page_text(0).unwrap();
    assert!(
        before.contains("Original label"),
        "fixture extraction: {before:?}"
    );
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text.contains("Original label"))
        .expect("editable marked-content span");
    document.edit_span(&span.id, "Revised label").unwrap();
    let after = document.page_text(0).unwrap();
    assert!(
        after.contains("Revised label"),
        "edited extraction: {after:?}"
    );
    assert!(
        !after.contains("Original label"),
        "stale ActualText remains: {after:?}"
    );

    let path = std::env::temp_dir().join(format!(
        "folio-review-actualtext-{}.pdf",
        std::process::id()
    ));
    document.save(&path).unwrap();
    let saved = Document::load(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let page_id = *saved.get_pages().values().next().unwrap();
    let content = saved.get_page_content(page_id);
    assert!(
        !content
            .windows(b"Original label".len())
            .any(|window| window == b"Original label"),
        "ActualText metadata still contains the pre-edit label"
    );
}
