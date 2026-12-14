use folio_core::PdfDocument;
use lopdf::{Document, Object, Stream, dictionary};

fn page_with_rotations(parent_rotation: Option<i64>, page_rotation: Option<i64>) -> Vec<u8> {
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
        b"BT /F1 12 Tf 72 700 Td (Rotation override) Tj ET".to_vec(),
    ));
    let mut page = dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => resources_id,
        "Contents" => content_id,
    };
    if let Some(rotation) = page_rotation {
        page.set("Rotate", rotation);
    }
    let page_id = pdf.add_object(page);
    let mut pages = dictionary! {
        "Type" => "Pages",
        "Kids" => vec![Object::Reference(page_id)],
        "Count" => 1,
    };
    if let Some(rotation) = parent_rotation {
        pages.set("Rotate", rotation);
    }
    pdf.objects.insert(pages_id, Object::Dictionary(pages));
    let catalog_id = pdf.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    pdf.trailer.set("Root", catalog_id);
    let mut bytes = Vec::new();
    pdf.save_to(&mut bytes).unwrap();
    bytes
}

#[test]
fn explicit_page_rotate_zero_overrides_parent_rotation() {
    let ordinary = PdfDocument::open_bytes(&page_with_rotations(None, None)).unwrap();
    let overridden = PdfDocument::open_bytes(&page_with_rotations(Some(90), Some(0))).unwrap();
    let ordinary_span = ordinary
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "Rotation override")
        .unwrap();
    let overridden_span = overridden
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "Rotation override")
        .unwrap();
    assert!(
        (ordinary_span.baseline - overridden_span.baseline).abs() < 1.0,
        "explicit /Rotate 0 must override inherited /Rotate 90: baseline changed from {:.2} to {:.2}",
        ordinary_span.baseline,
        overridden_span.baseline
    );
}
