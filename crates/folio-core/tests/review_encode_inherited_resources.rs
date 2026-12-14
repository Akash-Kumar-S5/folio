use folio_core::PdfDocument;
use lopdf::Document;
use std::path::PathBuf;

fn inherited_resources_fixture() -> Vec<u8> {
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/quartz-mixed.pdf");
    let mut pdf = Document::load(source).unwrap();
    let page_id = *pdf.get_pages().values().next().unwrap();
    let (parent_id, resources) = {
        let page = pdf.get_object_mut(page_id).unwrap().as_dict_mut().unwrap();
        let parent_id = page.get(b"Parent").unwrap().as_reference().unwrap();
        let resources = page.remove(b"Resources").expect("page resources");
        (parent_id, resources)
    };
    pdf.get_object_mut(parent_id)
        .unwrap()
        .as_dict_mut()
        .unwrap()
        .set("Resources", resources);
    let mut bytes = Vec::new();
    pdf.save_to(&mut bytes).unwrap();
    let check = Document::load_mem(&bytes).unwrap();
    assert!(
        check
            .get_object(page_id)
            .unwrap()
            .as_dict()
            .unwrap()
            .get(b"Resources")
            .is_err()
    );
    bytes
}

#[test]
fn simple_font_resubset_uses_inherited_page_resources() {
    let bytes = inherited_resources_fixture();
    let mut document = PdfDocument::open_bytes(&bytes).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text.starts_with("Helvetica Neue clean"))
        .expect("simple TrueType span from inherited resources");
    assert_eq!(span.font.kind, folio_core::textedit::FontKind::TrueType);
    let outcome = document
        .edit_span(&span.id, "Invoice ZQ-9876 € paid in full!")
        .unwrap_or_else(|error| panic!("resubset with inherited resources failed: {error}"));
    assert!(outcome.font_preserved && outcome.resubset, "{outcome:?}");
    assert!(
        document
            .page_text(0)
            .unwrap()
            .contains("Invoice ZQ-9876 € paid in full!")
    );
}
