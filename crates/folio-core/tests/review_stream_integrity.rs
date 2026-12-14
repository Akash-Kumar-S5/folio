use folio_core::PdfDocument;
use lopdf::{Document, Object, Stream, content::Operation, dictionary};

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
    let source = b"q\n1 0 0 1 72 700 cm\nBT /F1 12 Tf 72 700 Td (Replace me) Tj ET\nBT /F1 12 Tf 72 650 Td [(Keep) -20 ( this)] TJ ET\nQ";
    let content_id = pdf.add_object(Stream::new(lopdf::Dictionary::new(), source.to_vec()));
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

fn operation_value(operation: &Operation) -> (String, Vec<Object>) {
    (operation.operator.clone(), operation.operands.clone())
}

fn operator_tokens(data: &[u8]) -> Vec<Vec<u8>> {
    const OPERATORS: &[&[u8]] = &[
        b"q", b"Q", b"cm", b"BT", b"ET", b"Tf", b"Td", b"TD", b"Tm", b"T*", b"Tj", b"TJ", b"'",
        b"\"", b"Tc", b"Tw", b"Tz", b"TL", b"Tr", b"Ts", b"re", b"W", b"W*", b"n", b"Do", b"BMC",
        b"BDC", b"EMC", b"rg", b"RG", b"g", b"G", b"k", b"K",
    ];
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < data.len() {
        match data[index] {
            byte if byte.is_ascii_whitespace() || byte == 0 => index += 1,
            b'%' => {
                while index < data.len() && !matches!(data[index], b'\n' | b'\r') {
                    index += 1;
                }
            }
            b'(' => {
                index += 1;
                let mut depth = 1usize;
                while index < data.len() && depth > 0 {
                    match data[index] {
                        b'\\' => index = (index + 2).min(data.len()),
                        b'(' => {
                            depth += 1;
                            index += 1;
                        }
                        b')' => {
                            depth -= 1;
                            index += 1;
                        }
                        _ => index += 1,
                    }
                }
            }
            b'<' if data.get(index + 1) != Some(&b'<') => {
                index += 1;
                while index < data.len() && data[index] != b'>' {
                    index += 1;
                }
                index = (index + 1).min(data.len());
            }
            b'/' => {
                index += 1;
                while index < data.len() && !is_delimiter(data[index]) {
                    index += 1;
                }
            }
            byte if is_delimiter(byte) => index += 1,
            _ => {
                let start = index;
                while index < data.len() && !is_delimiter(data[index]) {
                    index += 1;
                }
                let token = &data[start..index];
                if OPERATORS.contains(&token) {
                    tokens.push(token.to_vec());
                }
            }
        }
    }
    tokens
}

fn is_delimiter(byte: u8) -> bool {
    byte.is_ascii_whitespace() || b"()<>[]{}/%".contains(&byte)
}

#[test]
fn editing_one_tj_leaves_graphics_text_state_and_other_tj_intact() {
    let bytes = fixture();
    let original = Document::load_mem(&bytes).unwrap();
    let mut document = PdfDocument::open_bytes(&bytes).unwrap();
    let span = document
        .text_spans(0)
        .unwrap()
        .into_iter()
        .find(|span| span.text == "Replace me")
        .unwrap();
    document.edit_span(&span.id, "Change it").unwrap();
    let path = std::env::temp_dir().join(format!("folio-review-stream-{}.pdf", std::process::id()));
    document.save(&path).unwrap();
    let saved = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let edited = Document::load_mem(&saved).unwrap();
    let page_id = *original.get_pages().values().next().unwrap();
    let original_content = original.get_page_content(page_id);
    let old_ops = lopdf::content::Content::decode(&original_content)
        .unwrap()
        .operations;
    let edited_page = *edited.get_pages().values().next().unwrap();
    let edited_content = edited.get_page_content(edited_page);
    let new_ops = lopdf::content::Content::decode(&edited_content)
        .unwrap()
        .operations;

    let balance = |operations: &[Operation], open: &str, close: &str| {
        let mut depth = 0i32;
        for operation in operations {
            if operation.operator == open {
                depth += 1;
            } else if operation.operator == close {
                depth -= 1;
                assert!(depth >= 0, "{close} without matching {open}");
            }
        }
        assert_eq!(depth, 0, "unbalanced {open}/{close}");
    };
    balance(&new_ops, "q", "Q");
    balance(&new_ops, "BT", "ET");

    let old_state = old_ops
        .iter()
        .filter(|operation| !matches!(operation.operator.as_str(), "Tj" | "TJ" | "'" | "\""))
        .map(operation_value)
        .collect::<Vec<_>>();
    let new_state = new_ops
        .iter()
        .filter(|operation| !matches!(operation.operator.as_str(), "Tj" | "TJ" | "'" | "\""))
        .map(operation_value)
        .collect::<Vec<_>>();
    assert_eq!(old_state, new_state, "non-show operators changed");
    let old_tokens = operator_tokens(&original_content)
        .into_iter()
        .filter(|token| !matches!(token.as_slice(), b"Tj" | b"TJ" | b"'" | b"\""))
        .collect::<Vec<_>>();
    let new_tokens = operator_tokens(&edited_content)
        .into_iter()
        .filter(|token| !matches!(token.as_slice(), b"Tj" | b"TJ" | b"'" | b"\""))
        .collect::<Vec<_>>();
    assert_eq!(old_tokens, new_tokens, "untouched operator tokens changed");

    let old_tj = old_ops
        .iter()
        .find(|operation| operation.operator == "TJ")
        .unwrap();
    assert!(
        new_ops
            .iter()
            .any(|operation| operation_value(operation) == operation_value(old_tj))
    );
}
