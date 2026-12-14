use folio_core::PdfDocument;
use lopdf::{Document, Object, Stream, dictionary};

#[test]
fn duplicate_text_spans_keep_their_own_rectangles() {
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
        b"BT /F1 12 Tf 72 720 Td (Repeated label) Tj ET\nBT /F1 12 Tf 320 500 Td (Repeated label) Tj ET".to_vec(),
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

    let document = PdfDocument::open_bytes(&bytes).unwrap();
    let spans = document.text_spans(0).unwrap();
    let repeated = spans
        .iter()
        .filter(|span| span.text.trim() == "Repeated label")
        .collect::<Vec<_>>();
    assert_eq!(repeated.len(), 2, "the fixture has two separate text spans");
    assert!(
        (repeated[0].rect.x - repeated[1].rect.x).abs() > 100.0,
        "each occurrence must keep its own x coordinate; got {:?} and {:?}",
        repeated[0].rect,
        repeated[1].rect
    );
}
