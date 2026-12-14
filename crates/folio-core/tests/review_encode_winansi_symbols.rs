use folio_core::PdfDocument;
use lopdf::{Document, Object};
use std::path::PathBuf;

fn winansi_subset_fixture() -> Vec<u8> {
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/quartz-mixed.pdf");
    let mut pdf = Document::load(source).unwrap();
    let target = pdf
        .objects
        .iter()
        .find_map(|(id, object)| {
            let font = object.as_dict().ok()?;
            let base = font.get(b"BaseFont").ok()?.as_name().ok()?;
            (font.get(b"Subtype").ok()?.as_name().ok()? == b"TrueType"
                && base == b"AAAAAE+HelveticaNeue")
                .then_some(*id)
        })
        .expect("Helvetica Neue simple TrueType subset");
    pdf.get_object_mut(target)
        .unwrap()
        .as_dict_mut()
        .unwrap()
        .set("Encoding", Object::Name(b"WinAnsiEncoding".to_vec()));
    let mut bytes = Vec::new();
    pdf.save_to(&mut bytes).unwrap();
    bytes
}

#[test]
fn simple_truetype_resubset_encodes_quotes_for_the_fonts_base_encoding() {
    let mut document = PdfDocument::open_bytes(&winansi_subset_fixture()).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text.starts_with("Helvetica Neue clean"))
        .expect("target subset span");
    let replacement = "Invoice “quoted”";
    let outcome = document.edit_span(&span.id, replacement).unwrap();
    assert!(outcome.font_preserved && outcome.resubset, "{outcome:?}");
    assert!(
        document.page_text(0).unwrap().contains(replacement),
        "replacement was encoded using codes inconsistent with WinAnsi: {:?}",
        document.page_text(0).unwrap()
    );
}
