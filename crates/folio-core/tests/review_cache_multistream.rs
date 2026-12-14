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
    let page0_stream = pdf.add_object(Stream::new(
        lopdf::Dictionary::new(),
        b"BT /F1 12 Tf 72 700 Td (First page target) Tj ET".to_vec(),
    ));
    let page0 = pdf.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => resources_id,
        "Contents" => page0_stream,
    });
    let page1_first = pdf.add_object(Stream::new(
        lopdf::Dictionary::new(),
        b"BT /F1 12 Tf 72 700 Td (Other stream) Tj ET".to_vec(),
    ));
    let page1_target = pdf.add_object(Stream::new(
        lopdf::Dictionary::new(),
        b"BT /F1 12 Tf 72 650 Td (Second page target) Tj ET".to_vec(),
    ));
    let page1 = pdf.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => resources_id,
        "Contents" => vec![Object::Reference(page1_first), Object::Reference(page1_target)],
    });
    pdf.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![Object::Reference(page0), Object::Reference(page1)],
            "Count" => 2,
        }),
    );
    let catalog_id = pdf.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    pdf.trailer.set("Root", catalog_id);
    let mut bytes = Vec::new();
    pdf.save_to(&mut bytes).unwrap();
    bytes
}

#[test]
fn page_edit_invalidates_other_pages_whose_stream_indices_are_rewritten() {
    let bytes = fixture();
    let mut document = PdfDocument::open_bytes(&bytes).unwrap();
    let first = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "First page target")
        .unwrap();
    let cached_second = document
        .text_spans(1)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "Second page target")
        .unwrap();
    assert_eq!(cached_second.id.stream_index, 1);

    document.edit_span(&first.id, "Edited first page").unwrap();

    // repair_stream_lengths coalesces page 1's two streams while saving page 0.
    // A fresh lookup must report the new stream index; the cached one is stale.
    let fresh = PdfDocument::open_bytes(&document_bytes(&document)).unwrap();
    let fresh_second = fresh
        .text_spans(1)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "Second page target")
        .unwrap();
    let after_cached_lookup = document
        .text_spans(1)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "Second page target")
        .unwrap();
    assert_eq!(
        after_cached_lookup.id, fresh_second.id,
        "untouched page cache retained a SpanId for a removed content stream"
    );
}

fn document_bytes(document: &PdfDocument) -> Vec<u8> {
    let path = std::env::temp_dir().join(format!("folio-review-cache-{}.pdf", std::process::id()));
    document.save(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(path);
    bytes
}
