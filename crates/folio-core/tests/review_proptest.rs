use folio_core::PdfDocument;
use lopdf::{Document, content::Content};
use proptest::{
    prelude::*,
    test_runner::{Config, TestCaseError, TestRunner},
};
use std::{collections::BTreeMap, path::PathBuf};

fn corpus() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    let mut files = Vec::new();
    for directory in [root.join("fonts"), root.join("realworld")] {
        let mut current = std::fs::read_dir(directory)
            .expect("fixture directory")
            .map(|entry| entry.expect("fixture entry").path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "pdf"))
            .collect::<Vec<_>>();
        current.sort();
        files.extend(current);
    }
    files
}

fn replacements() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just("Z".to_owned()),
        Just("A".repeat(200)),
        prop::collection::vec(Just(' '), 1..6)
            .prop_map(|characters| characters.into_iter().collect()),
        Just("0123456789 !?.,:;+-=[](){}".to_owned()),
        Just("Café naïve Ångström résumé".to_owned()),
        prop::collection::vec(
            prop_oneof![
                Just('Ε'),
                Just('λ'),
                Just('η'),
                Just('ν'),
                Just('ι'),
                Just('κ'),
                Just('ά'),
                Just('Ω'),
                Just('μ'),
                Just('γ'),
                Just('α'),
                Just(' ')
            ],
            1..15,
        )
        .prop_map(|characters| characters.into_iter().collect()),
        prop::collection::vec(
            prop_oneof![
                Just('中'),
                Just('文'),
                Just('漢'),
                Just('字'),
                Just('日'),
                Just('本'),
                Just('語')
            ],
            1..8,
        )
        .prop_map(|characters| characters.into_iter().collect()),
        Just("🧪🙂🚀".to_owned()),
        Just("العَرَبِيَّة".to_owned()),
        Just("e\u{301} n\u{303} A\u{30a}".to_owned()),
        prop::collection::vec(prop_oneof![Just('\n'), Just('\t'), Just('\u{1}')], 1..4,)
            .prop_map(|characters| characters.into_iter().collect()),
        Just("MiXeD 42 — € Ελληνικά 中文 🧩".to_owned()),
        prop::collection::vec(
            prop_oneof![
                Just('a'),
                Just('Q'),
                Just('7'),
                Just(' '),
                Just('!'),
                Just('€'),
                Just('—')
            ],
            1..32,
        )
        .prop_map(|characters| characters.into_iter().collect()),
    ]
}

fn assert_balanced(pdf: &Document, page: usize) -> Result<(), String> {
    let page_id = *pdf
        .get_pages()
        .values()
        .nth(page)
        .ok_or("edited page missing")?;
    let bytes = pdf.get_page_content(page_id);
    let operations = Content::decode(&bytes)
        .map_err(|e| format!("content decode failed: {e}"))?
        .operations;
    let mut graphics = 0i32;
    let mut text = 0i32;
    for operation in operations {
        match operation.operator.as_str() {
            "q" => graphics += 1,
            "Q" => {
                graphics -= 1;
                if graphics < 0 {
                    return Err("Q without q".into());
                }
            }
            "BT" => {
                text += 1;
                if text > 1 {
                    return Err("nested BT".into());
                }
            }
            "ET" => {
                text -= 1;
                if text < 0 {
                    return Err("ET without BT".into());
                }
            }
            _ => {}
        }
    }
    if graphics != 0 || text != 0 {
        return Err(format!(
            "unbalanced operators: q/Q={graphics}, BT/ET={text}"
        ));
    }
    Ok(())
}

fn run_property(cases: u32) {
    let files = corpus();
    let strategy = (0usize..files.len(), any::<u32>(), replacements());
    let mut runner = TestRunner::new(Config {
        cases,
        failure_persistence: None,
        ..Config::default()
    });
    runner
        .run(&strategy, |(file_index, seed, replacement)| {
            let path = &files[file_index];
            let mut document = PdfDocument::open(path).map_err(|error| {
                TestCaseError::fail(format!("{} could not open: {error}", path.display()))
            })?;
            let page_count = document.page_count();
            if page_count == 0 {
                return Ok(());
            }
            let page = seed as usize % page_count;
            let spans = document.text_spans(page).map_err(|error| {
                TestCaseError::fail(format!(
                    "{} page {page} span extraction: {error}",
                    path.display()
                ))
            })?;
            if spans.is_empty() {
                return Ok(());
            }
            let span = spans[seed.rotate_left(13) as usize % spans.len()].clone();
            let before_page = document
                .page_text(page)
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            let before_other_pages = (0..page_count)
                .filter(|index| *index != page)
                .map(|index| {
                    let text = document.page_text(index)?;
                    let spans = document
                        .text_spans(index)?
                        .into_iter()
                        .map(|span| span.text)
                        .collect::<Vec<_>>();
                    Ok((index, (text, spans)))
                })
                .collect::<folio_core::Result<BTreeMap<_, _>>>()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;

            let outcome = match document.edit_span(&span.id, &replacement) {
                Ok(outcome) => outcome,
                Err(error) => {
                    let message = error.to_string();
                    if message.trim().is_empty() {
                        return Err(TestCaseError::fail(format!(
                            "{} page {page} span {:?}: empty error",
                            path.display(),
                            span.text
                        )));
                    }
                    let after_error = document
                        .page_text(page)
                        .map_err(|e| TestCaseError::fail(e.to_string()))?;
                    let after_error_spans = document
                        .text_spans(page)
                        .map_err(|e| TestCaseError::fail(e.to_string()))?;
                    if after_error != before_page
                        || after_error_spans
                            .iter()
                            .map(|item| &item.text)
                            .ne(spans.iter().map(|item| &item.text))
                    {
                        return Err(TestCaseError::fail(format!(
                            "{} page {page} span {:?}: Err mutated document ({message})",
                            path.display(),
                            span.text
                        )));
                    }
                    return Ok(());
                }
            };

            let output = std::env::temp_dir().join(format!(
                "folio-review-proptest-{}-{file_index}-{seed}.pdf",
                std::process::id()
            ));
            let result = (|| -> Result<(), String> {
                document
                    .save(&output)
                    .map_err(|e| format!("save failed: {e}"))?;
                let reopened =
                    PdfDocument::open(&output).map_err(|e| format!("PDFKit reload failed: {e}"))?;
                let saved =
                    Document::load(&output).map_err(|e| format!("lopdf reload failed: {e}"))?;
                for page_index in 0..page_count {
                    assert_balanced(&saved, page_index)?;
                }
                let spans_after = reopened
                    .text_spans(page)
                    .map_err(|e| format!("span extraction failed: {e}"))?;
                if outcome.substituted_chars.is_empty()
                    && !spans_after
                        .iter()
                        .any(|candidate| candidate.text == replacement)
                {
                    return Err(format!(
                        "replacement span was not extracted exactly; got {:?}; outcome={outcome:?}",
                        spans_after
                            .iter()
                            .map(|candidate| &candidate.text)
                            .collect::<Vec<_>>()
                    ));
                }
                for (other_page, (text, before_spans)) in &before_other_pages {
                    let after = reopened
                        .page_text(*other_page)
                        .map_err(|e| format!("other page extraction failed: {e}"))?;
                    if &after != text {
                        return Err(format!("other page {other_page} changed"));
                    }
                    let mut after_spans = reopened
                        .text_spans(*other_page)
                        .map_err(|e| format!("other page span extraction failed: {e}"))?
                        .into_iter()
                        .map(|span| span.text)
                        .collect::<Vec<_>>();
                    let mut expected_spans = before_spans.clone();
                    after_spans.sort();
                    expected_spans.sort();
                    if after_spans != expected_spans {
                        return Err(format!("other page {other_page} spans changed: expected {expected_spans:?}, got {after_spans:?}"));
                    }
                }
                let expected_other = spans
                    .iter()
                    .filter(|item| item.id != span.id)
                    .map(|item| item.text.clone())
                    .collect::<Vec<_>>();
                let mut actual_other = spans_after
                    .iter()
                    .map(|item| item.text.clone())
                    .collect::<Vec<_>>();
                for old_span_text in &expected_other {
                    if let Some(index) = actual_other
                        .iter()
                        .position(|text| text == old_span_text)
                    {
                        actual_other.remove(index);
                    } else {
                        return Err(format!(
                            "untouched span changed or disappeared: {old_span_text:?}; output spans={:?}",
                            spans_after.iter().map(|item| &item.text).collect::<Vec<_>>()
                        ));
                    }
                }
                Ok(())
            })();
            let _ = std::fs::remove_file(&output);
            result.map_err(|message| {
                TestCaseError::fail(format!(
                    "{} page {page} span {:?} replacement {:?}: {message}",
                    path.display(),
                    span.text,
                    replacement
                ))
            })
        })
        .expect("property test failure");
}

#[test]
fn randomized_corpus_edits_preserve_pdf_integrity() {
    run_property(24);
}

#[test]
#[ignore = "long randomized corpus sweep; run explicitly for extended review"]
fn randomized_corpus_edits_long_sweep() {
    run_property(300);
}
