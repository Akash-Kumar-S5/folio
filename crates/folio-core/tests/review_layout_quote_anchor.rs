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
        b"BT /F1 12 Tf 14 TL 1 0 0 1 143.328 220 Tm (IIII) ' ET".to_vec(),
    ));
    let page_id = pdf.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 300.into(), 400.into()],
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
fn centred_quote_operator_keeps_its_implicit_next_line_move() {
    let mut document = PdfDocument::open_bytes(&fixture()).unwrap();
    let original = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "IIII")
        .unwrap();
    let old_center = original.rect.x + original.rect.w / 2.0;
    let old_baseline = original.baseline;
    document.edit_span(&original.id, "MMMMMMMM").unwrap();
    let edited = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "MMMMMMMM")
        .unwrap();
    assert!(
        (edited.baseline - old_baseline).abs() < 1.0,
        "quote edit moved from baseline {old_baseline} to {}",
        edited.baseline
    );
    assert!(
        ((edited.rect.x + edited.rect.w / 2.0) - old_center).abs() < 1.5,
        "center anchor moved"
    );
}
