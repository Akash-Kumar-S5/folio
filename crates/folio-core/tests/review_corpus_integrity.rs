use folio_core::{PdfDocument, textedit::TextSpan};
use lopdf::{Document, content::Operation};
use std::{path::Path, process};

fn pdf_files(directory: &Path) -> Vec<std::path::PathBuf> {
    let mut files = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "pdf"))
        .collect::<Vec<_>>();
    files.sort();
    files
}

fn show_operator(operator: &str) -> bool {
    matches!(operator, "Tj" | "TJ" | "'" | "\"")
}

fn page_ops(pdf: &Document, page_index: usize) -> Vec<Operation> {
    let page_id = *pdf.get_pages().values().nth(page_index).unwrap();
    let bytes = pdf.get_page_content(page_id);
    lopdf::content::Content::decode(&bytes)
        .unwrap_or_else(|error| panic!("page {page_index} content decode failed: {error}"))
        .operations
}

fn operation_value(operation: &Operation) -> (String, Vec<lopdf::Object>) {
    (operation.operator.clone(), operation.operands.clone())
}

fn assert_balanced(operations: &[Operation], path: &Path, page: usize) {
    let mut graphics = 0i32;
    let mut text = 0i32;
    for operation in operations {
        match operation.operator.as_str() {
            "q" => graphics += 1,
            "Q" => {
                graphics -= 1;
                assert!(graphics >= 0, "{} page {page}: Q without q", path.display());
            }
            "BT" => {
                text += 1;
                assert_eq!(text, 1, "{} page {page}: nested BT", path.display());
            }
            "ET" => {
                text -= 1;
                assert!(text >= 0, "{} page {page}: ET without BT", path.display());
            }
            _ => {}
        }
    }
    assert_eq!(
        graphics,
        0,
        "{} page {page}: unbalanced q/Q",
        path.display()
    );
    assert_eq!(text, 0, "{} page {page}: unbalanced BT/ET", path.display());
}

fn operation_offset_index(data: &[u8], wanted: usize) -> Option<usize> {
    const OPERATORS: &[&[u8]] = &[
        b"w", b"J", b"j", b"M", b"d", b"ri", b"i", b"gs", b"q", b"Q", b"cm", b"m", b"l", b"c",
        b"v", b"y", b"h", b"re", b"S", b"s", b"f", b"F", b"f*", b"B", b"B*", b"b", b"b*", b"n",
        b"W", b"W*", b"BT", b"ET", b"Tc", b"Tw", b"Tz", b"TL", b"Tf", b"Tr", b"Ts", b"Td", b"TD",
        b"Tm", b"T*", b"Tj", b"TJ", b"'", b"\"", b"d0", b"d1", b"CS", b"cs", b"SC", b"SCN", b"sc",
        b"scn", b"G", b"g", b"RG", b"rg", b"K", b"k", b"sh", b"BI", b"ID", b"EI", b"Do", b"MP",
        b"DP", b"BMC", b"BDC", b"EMC", b"BX", b"EX",
    ];
    let mut offsets = Vec::new();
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
                    offsets.push(start);
                    if start == wanted {
                        return offsets.len().checked_sub(1);
                    }
                }
            }
        }
    }
    None
}

fn is_delimiter(byte: u8) -> bool {
    byte.is_ascii_whitespace() || b"()<>[]{}/%".contains(&byte)
}

fn assert_edit_integrity(before: &Document, after: &Document, span: &TextSpan, path: &Path) {
    let before_ops = page_ops(before, span.page);
    let after_ops = page_ops(after, span.page);
    assert_balanced(&after_ops, path, span.page);

    let original_state = before_ops
        .iter()
        .filter(|operation| {
            !show_operator(&operation.operator)
                && !matches!(operation.operator.as_str(), "q" | "Q" | "Tf")
        })
        .map(operation_value)
        .collect::<Vec<_>>();
    let edited_state = after_ops
        .iter()
        .filter(|operation| {
            !show_operator(&operation.operator)
                && !matches!(operation.operator.as_str(), "q" | "Q" | "Tf")
        })
        .map(operation_value)
        .collect::<Vec<_>>();
    let mut edited_iter = edited_state.iter();
    for original_operation in &original_state {
        assert!(
            edited_iter.any(|edited_operation| edited_operation == original_operation),
            "{} page {} span {:?}: original non-show operator/operands were lost or reordered: {:?}",
            path.display(),
            span.page,
            span.text,
            original_operation
        );
    }
    let original_ops = before_ops
        .iter()
        .map(|op| op.operator.as_str())
        .collect::<Vec<_>>();
    let edited_ops = after_ops
        .iter()
        .map(|op| op.operator.as_str())
        .collect::<Vec<_>>();
    for operator in ["q", "Q", "BT", "ET"] {
        assert!(
            edited_ops.iter().filter(|op| **op == operator).count()
                >= original_ops.iter().filter(|op| **op == operator).count(),
            "{} page {} span {:?}: edit removed original {operator} operators",
            path.display(),
            span.page,
            span.text
        );
    }

    let page_id = *before.get_pages().values().nth(span.page).unwrap();
    let streams = before.get_page_contents(page_id);
    if let Some(stream_id) = streams.get(span.id.stream_index) {
        let data = before
            .get_object(*stream_id)
            .unwrap()
            .as_stream()
            .unwrap()
            .decompressed_content()
            .unwrap();
        let prior_operations = streams
            .iter()
            .take(span.id.stream_index)
            .map(|prior_id| {
                let prior = before
                    .get_object(*prior_id)
                    .unwrap()
                    .as_stream()
                    .unwrap()
                    .decompressed_content()
                    .unwrap();
                lopdf::content::Content::decode(&prior)
                    .unwrap()
                    .operations
                    .len()
            })
            .sum::<usize>();
        let target = operation_offset_index(&data, span.id.first_op_index)
            .map(|index| index + prior_operations);
        for (index, operation) in before_ops.iter().enumerate() {
            if operation.operator != "TJ" || target == Some(index) {
                continue;
            }
            assert!(
                after_ops
                    .iter()
                    .any(|edited| operation_value(edited) == operation_value(operation)),
                "{} page {} span {:?}: untouched TJ array was lost or altered: {:?}",
                path.display(),
                span.page,
                span.text,
                operation
            );
        }
    }
}

#[test]
#[ignore = "full-corpus review sweep; slow and includes known edit failures documented in TASKS.md"]
fn every_font_and_realworld_span_round_trips_without_stream_damage() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    let mut paths = pdf_files(&root.join("fonts"));
    paths.extend(pdf_files(&root.join("realworld")));
    let mut edit_errors = Vec::new();
    let mut edited_count = 0usize;

    for path in paths {
        let bytes = std::fs::read(&path).unwrap();
        let original = Document::load_mem(&bytes).unwrap();
        let source = PdfDocument::open_bytes(&bytes)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        for page in 0..source.page_count() {
            for span in source.text_spans(page).unwrap() {
                let mut replacement = span.text.chars().rev().collect::<String>();
                if replacement.is_empty() {
                    edit_errors.push(format!(
                        "{} p{page} {:?}: empty source span",
                        path.display(),
                        span.text
                    ));
                    continue;
                }
                let mut document = match PdfDocument::open_bytes(&bytes) {
                    Ok(document) => document,
                    Err(error) => {
                        edit_errors.push(format!("{} p{page}: reopen: {error}", path.display()));
                        continue;
                    }
                };
                if replacement.trim() == span.text.trim() && replacement.len() == 1 {
                    replacement.push(' ');
                }
                if let Err(error) = document.edit_span(&span.id, &replacement) {
                    edit_errors.push(format!(
                        "{} p{page} {:?}: {error}",
                        path.display(),
                        span.text
                    ));
                    continue;
                }
                let temp = std::env::temp_dir().join(format!(
                    "folio-review-integrity-{}-{edited_count}.pdf",
                    process::id()
                ));
                document.save(&temp).unwrap();
                let saved = std::fs::read(&temp).unwrap();
                let _ = std::fs::remove_file(&temp);
                let reloaded = Document::load_mem(&saved).unwrap_or_else(|error| {
                    panic!("{} saved PDF failed lopdf reload: {error}", path.display())
                });
                assert_edit_integrity(&original, &reloaded, &span, &path);
                edited_count += 1;
            }
        }
    }
    assert!(edited_count > 0, "no spans were edited");
    assert!(
        edit_errors.is_empty(),
        "{} corpus edits failed; first failures: {:#?}",
        edit_errors.len(),
        &edit_errors[..edit_errors.len().min(40)]
    );
}
