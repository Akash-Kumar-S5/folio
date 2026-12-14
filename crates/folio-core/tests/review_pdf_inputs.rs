use folio_core::PdfDocument;
use lopdf::{Document, Object, Stream, dictionary};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn minimal_pdf() -> Vec<u8> {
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
        b"BT /F1 12 Tf 72 700 Td (Input resilience) Tj ET".to_vec(),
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
    pdf.trailer.set(
        "ID",
        Object::Array(vec![
            Object::string_literal(b"folio-review-input-id".to_vec()),
            Object::string_literal(b"folio-review-input-id".to_vec()),
        ]),
    );
    let mut bytes = Vec::new();
    pdf.save_to(&mut bytes).unwrap();
    bytes
}

fn save_as_object_stream_pdf() -> Vec<u8> {
    let mut pdf = Document::load_mem(&minimal_pdf()).unwrap();
    let mut bytes = Vec::new();
    pdf.save_with_options(
        &mut bytes,
        lopdf::SaveOptions::builder()
            .use_object_streams(true)
            .build(),
    )
    .unwrap();
    assert!(bytes.windows(7).any(|window| window == b"/ObjStm"));
    bytes
}

fn encrypt_with_empty_user_password(bytes: &[u8]) -> Vec<u8> {
    let mut pdf = Document::load_mem(bytes).unwrap();
    let state = lopdf::EncryptionState::try_from(lopdf::EncryptionVersion::V2 {
        document: &pdf,
        owner_password: "review-owner",
        user_password: "",
        key_length: 128,
        permissions: lopdf::Permissions::all(),
    })
    .unwrap();
    pdf.encrypt(&state).unwrap();
    let mut encrypted = Vec::new();
    pdf.save_to(&mut encrypted).unwrap();
    encrypted
}

#[test]
fn truncated_and_broken_xref_inputs_never_panic() {
    let valid = include_bytes!("../../../fixtures/sample.pdf");
    let cuts = [0, 5, 20, valid.len() / 3, valid.len() / 2, valid.len() - 16];
    for cut in cuts {
        let result = catch_unwind(AssertUnwindSafe(|| {
            if let Ok(document) = PdfDocument::open_bytes(&valid[..cut]) {
                let _ = document.text_spans(0);
            }
        }));
        assert!(result.is_ok(), "truncated input at {cut} bytes panicked");
    }

    let mut broken = valid.to_vec();
    let marker = broken
        .windows(b"startxref".len())
        .rposition(|window| window == b"startxref")
        .expect("sample PDF has startxref");
    let value_start = marker + b"startxref".len();
    let digits_start = (value_start..broken.len())
        .find(|index| !broken[*index].is_ascii_whitespace())
        .unwrap();
    let digits_end = (digits_start..broken.len())
        .find(|index| !broken[*index].is_ascii_digit())
        .unwrap();
    broken.splice(digits_start..digits_end, b"999999999".iter().copied());
    let result = catch_unwind(AssertUnwindSafe(|| {
        if let Ok(document) = PdfDocument::open_bytes(&broken) {
            let _ = document.text_spans(0);
        }
    }));
    assert!(result.is_ok(), "broken xref input panicked");
}

#[test]
fn object_stream_pdf_can_be_edited_and_reloaded_by_lopdf() {
    let bytes = save_as_object_stream_pdf();
    let mut document = PdfDocument::open_bytes(&bytes).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "Input resilience")
        .unwrap();
    document.edit_span(&span.id, "Input was edited").unwrap();
    let path = std::env::temp_dir().join(format!("folio-review-objstm-{}.pdf", std::process::id()));
    document.save(&path).unwrap();
    let saved = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let reloaded = Document::load_mem(&saved).unwrap();
    let page_id = *reloaded.get_pages().values().next().unwrap();
    let content = reloaded.get_page_content(page_id);
    let decoded = lopdf::content::Content::decode(&content).unwrap();
    assert!(decoded.operations.iter().any(|operation| {
        operation.operator == "Tj"
            && operation.operands.iter().any(|operand| {
                operand
                    .as_str()
                    .ok()
                    .is_some_and(|text| text == b"Input was edited")
            })
    }));
}

#[test]
fn empty_user_password_encrypted_pdf_opens_edits_and_reloads() {
    let encrypted = encrypt_with_empty_user_password(&minimal_pdf());
    let mut document = PdfDocument::open_bytes(&encrypted).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "Input resilience")
        .unwrap();
    document.edit_span(&span.id, "Encrypted edit").unwrap();
    let path =
        std::env::temp_dir().join(format!("folio-review-encrypted-{}.pdf", std::process::id()));
    document.save(&path).unwrap();
    let saved = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let reloaded = Document::load_mem_with_password(&saved, "").unwrap();
    let page_id = *reloaded.get_pages().values().next().unwrap();
    let content = reloaded.get_page_content(page_id);
    let decoded = lopdf::content::Content::decode(&content).unwrap();
    assert!(decoded.operations.iter().any(|operation| {
        operation.operator == "Tj"
            && operation.operands.iter().any(|operand| {
                operand
                    .as_str()
                    .ok()
                    .is_some_and(|text| text == b"Encrypted edit")
            })
    }));
}
