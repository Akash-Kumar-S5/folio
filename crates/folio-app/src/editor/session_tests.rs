use super::*;
use crate::app::Navigate;
use gpui::{AppContext, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, size};
use std::{cell::RefCell, collections::BTreeMap, path::Path, rc::Rc};

struct SessionHost(Entity<FolioApp>);

impl Render for SessionHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
}

fn click(cx: &mut VisualTestContext, selector: &'static str) -> Result<(), String> {
    let position = cx
        .debug_bounds(selector)
        .ok_or_else(|| format!("UI: missing {selector}"))?
        .center();
    cx.simulate_mouse_move(position, None, Modifiers::none());
    cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
    draw(cx);
    Ok(())
}

type Texts = BTreeMap<(usize, String, String), usize>;

fn texts(spans: &[TextSpan]) -> Texts {
    let mut result = Texts::new();
    for span in spans {
        *result
            .entry((span.page, span.text.clone(), span.font.resource.clone()))
            .or_default() += 1;
    }
    result
}

fn read_spans(path: &Path) -> Result<Vec<TextSpan>, String> {
    let doc = PdfDocument::open(path).map_err(|error| format!("ENGINE: opening PDF: {error}"))?;
    let mut spans = Vec::new();
    for page in 0..doc.page_count() {
        spans.extend(
            doc.text_spans(page)
                .map_err(|error| format!("ENGINE: page {} spans: {error}", page + 1))?,
        );
    }
    Ok(spans)
}

fn read_page(path: &Path, page: usize) -> Result<Vec<TextSpan>, String> {
    PdfDocument::open(path)
        .and_then(|doc| doc.text_spans(page))
        .map_err(|error| format!("ENGINE: page {} spans: {error}", page + 1))
}

fn remove_text(expected: &mut Texts, span: &TextSpan) -> Result<(), String> {
    let key = (span.page, span.text.clone(), span.font.resource.clone());
    let count = expected
        .get_mut(&key)
        .ok_or_else(|| format!("TEST: missing expected original {key:?}"))?;
    *count -= 1;
    if *count == 0 {
        expected.remove(&key);
    }
    Ok(())
}

fn add_text(expected: &mut Texts, span: &TextSpan, text: String) {
    *expected
        .entry((span.page, text, span.font.resource.clone()))
        .or_default() += 1;
}

fn verify(path: &Path, expected: &Texts, stage: &str) -> Result<(), String> {
    verify_pages(path, expected, stage, false)
}

fn verify_pages(
    path: &Path,
    expected: &Texts,
    stage: &str,
    first_five: bool,
) -> Result<(), String> {
    let doc = PdfDocument::open(path).map_err(|error| format!("ENGINE: opening PDF: {error}"))?;
    let count = if first_five {
        doc.page_count().min(5)
    } else {
        doc.page_count()
    };
    let mut spans = Vec::new();
    for page in 0..count {
        spans.extend(
            doc.text_spans(page)
                .map_err(|error| format!("ENGINE: page {} spans: {error}", page + 1))?,
        );
    }
    let actual = texts(&spans);
    let expected: Texts = expected
        .iter()
        .filter(|((page, _, _), _)| *page < count)
        .map(|(key, value)| (key.clone(), *value))
        .collect();
    if actual == expected {
        return Ok(());
    }
    let missing: Vec<_> = expected
        .iter()
        .filter(|(key, count)| actual.get(*key).unwrap_or(&0) != *count)
        .take(3)
        .collect();
    let unexpected: Vec<_> = actual
        .iter()
        .filter(|(key, count)| expected.get(*key).unwrap_or(&0) != *count)
        .take(3)
        .collect();
    Err(format!(
        "ENGINE/EDITOR: {stage}: text/resource mismatch; missing {missing:?}; unexpected {unexpected:?}"
    ))
}

fn swapped(text: &str) -> Option<String> {
    let mut chars: Vec<char> = text.chars().collect();
    let a = chars.iter().position(|c| c.is_ascii_alphabetic())?;
    let b = chars
        .iter()
        .position(|c| c.is_ascii_alphabetic() && *c != chars[a])?;
    chars.swap(a, b);
    Some(chars.into_iter().collect())
}

fn choose_word(spans: &[TextSpan]) -> Option<(String, String)> {
    let mut counts = BTreeMap::<String, usize>::new();
    for span in spans {
        for word in span.text.split(|c: char| !c.is_ascii_alphabetic()) {
            if word.len() >= 3 && swapped(word).is_some() {
                *counts.entry(word.to_string()).or_default() += 1;
            }
        }
    }
    counts
        .into_iter()
        .filter(|(_, count)| *count >= 2)
        .max_by_key(|(_, count)| *count)
        .map(|(word, _)| {
            let replacement = swapped(&word).unwrap();
            (word, replacement)
        })
}

fn open_at(cx: &mut VisualTestContext, span: &TextSpan) -> Result<(), String> {
    let (thumbnail, page_selector) = match span.page {
        0 => ("editor-thumbnail-0", "editor-page-0"),
        1 => ("editor-thumbnail-1", "editor-page-1"),
        2 => ("editor-thumbnail-2", "editor-page-2"),
        3 => ("editor-thumbnail-3", "editor-page-3"),
        4 => ("editor-thumbnail-4", "editor-page-4"),
        _ => {
            return Err(format!(
                "TEST: page {} outside sweep selection",
                span.page + 1
            ));
        }
    };
    click(cx, thumbnail)?;
    let page = cx
        .debug_bounds(page_selector)
        .ok_or_else(|| format!("UI: page {} not rendered", span.page + 1))?;
    let position = point(
        page.left() + px(span.rect.x + span.rect.w / 2.),
        page.top() + px(span.rect.y + span.rect.h / 2.),
    );
    cx.simulate_mouse_move(position, None, Modifiers::none());
    cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
    draw(cx);
    if cx.debug_bounds("editor-text-input").is_none()
        && cx.debug_bounds("editor-preview-input").is_none()
    {
        return Err(format!("UI: no editor opened for {:?}", span.text));
    }
    Ok(())
}

fn save(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("cmd-s");
    draw(cx);
}

fn edit_line(
    cx: &mut VisualTestContext,
    path: &Path,
    original: &TextSpan,
    expected: &mut Texts,
) -> Result<(), String> {
    let current = read_page(path, original.page)?
        .into_iter()
        .find(|span| {
            span.page == original.page
                && span.font.resource == original.font.resource
                && (span.rect.y - original.rect.y).abs() < 2.
                && (span.rect.x - original.rect.x).abs() < 2.
        })
        .ok_or_else(|| format!("ENGINE: line disappeared before edit: {:?}", original.text))?;
    let replacement = swapped(&current.text).ok_or("TEST: cannot create line replacement")?;
    let before = std::fs::read(path).map_err(|error| format!("TEST: reading snapshot: {error}"))?;
    open_at(cx, &current)?;
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input(&replacement);
    cx.simulate_keystrokes("enter");
    draw(cx);
    if cx.debug_bounds("editor-text-input").is_some()
        || cx.debug_bounds("editor-preview-input").is_some()
    {
        return Err(format!(
            "ENGINE/EDITOR: line commit kept editor open: {:?}",
            current.text
        ));
    }
    remove_text(expected, &current)?;
    add_text(expected, &current, replacement.clone());
    save(cx);
    if let Err(error) = verify_pages(path, expected, "after line edit and Save", true) {
        let direct = PdfDocument::open_bytes(&before)
            .map_err(|error| format!("ENGINE: opening direct-edit snapshot: {error}"))
            .and_then(|mut doc| {
                let outcome = doc
                    .edit_span(&current.id, &replacement)
                    .map_err(|error| format!("ENGINE: direct edit failed: {error}"))?;
                let mut all = Vec::new();
                for page in 0..doc.page_count() {
                    all.extend(doc.text_spans(page).map_err(|error| error.to_string())?);
                }
                Ok((texts(&all), outcome))
            });
        if let Ok((actual, outcome)) = &direct
            && actual != expected
        {
            return Err(format!(
                "{error}; ENGINE: direct edit also changes extracted spans ({outcome:?})"
            ));
        }
        let diagnostic = match direct {
            Ok(_) => "direct edit preserved expected spans".to_string(),
            Err(error) => error,
        };
        return Err(format!("{error}; {diagnostic}"));
    }
    Ok(())
}

fn edit_paragraph(
    cx: &mut VisualTestContext,
    path: &Path,
    paragraph: &Paragraph,
    expected: &mut Texts,
) -> Result<(), String> {
    let current = PdfDocument::open(path)
        .map_err(|error| format!("ENGINE: opening paragraph: {error}"))?
        .paragraphs(paragraph.page)
        .map_err(|error| format!("ENGINE: reading paragraph: {error}"))?
        .into_iter()
        .find(|p| {
            (p.rect.y - paragraph.rect.y).abs() < 2.
                && p.lines[0].font.resource == paragraph.lines[0].font.resource
        })
        .ok_or("ENGINE: paragraph disappeared before edit")?;
    let replacement = swapped(&current.text).ok_or("TEST: cannot create paragraph replacement")?;
    click(cx, "editor-paragraph-mode")?;
    open_at(cx, &current.lines[0])?;
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input(&replacement);
    cx.simulate_keystrokes("cmd-enter");
    draw(cx);
    if cx.debug_bounds("editor-text-input").is_some() {
        return Err("ENGINE/EDITOR: paragraph commit kept editor open".into());
    }
    save(cx);
    let edited = PdfDocument::open(path)
        .map_err(|error| format!("ENGINE: reopening paragraph: {error}"))?
        .paragraphs(current.page)
        .map_err(|error| format!("ENGINE: reading edited paragraph: {error}"))?
        .into_iter()
        .find(|p| (p.rect.y - current.rect.y).abs() < 2. && p.text == replacement)
        .ok_or_else(|| format!("ENGINE: saved paragraph missing {replacement:?}"))?;
    for line in &current.lines {
        remove_text(expected, line)?;
    }
    for line in &edited.lines {
        if line.font.resource != current.lines[0].font.resource {
            return Err(format!(
                "ENGINE: paragraph font resource changed {} -> {}",
                current.lines[0].font.resource, line.font.resource
            ));
        }
        add_text(expected, line, line.text.clone());
    }
    verify_pages(path, expected, "after paragraph edit", true)?;
    click(cx, "editor-paragraph-mode")?;
    Ok(())
}

fn run_session(
    app: &Entity<FolioApp>,
    cx: &mut VisualTestContext,
    source: &Path,
    destination: &Path,
    reopen: bool,
) -> Result<(), String> {
    let original = std::fs::read(source).map_err(|error| format!("TEST: {error}"))?;
    let copy = destination.join("current.pdf");
    let saved_as = destination.join("save-as.pdf");
    let backup = destination.join("current.pdf.bak");
    std::fs::create_dir_all(destination).map_err(|error| format!("TEST: {error}"))?;
    for path in [&saved_as, &backup, &destination.join("save-as.pdf.bak")] {
        if path.exists() {
            std::fs::remove_file(path)
                .map_err(|error| format!("TEST: removing {}: {error}", path.display()))?;
        }
    }
    std::fs::write(&copy, &original).map_err(|error| format!("TEST: {error}"))?;
    cx.update(|window, cx| {
        app.update(cx, |app, cx| {
            app.navigate(
                Navigate::OpenEditor {
                    path: copy.clone(),
                    sign_mode: false,
                },
                window,
                cx,
            );
        });
    });
    draw(cx);
    let document = PdfDocument::open(&copy).map_err(|error| format!("ENGINE: open: {error}"))?;
    let original_spans = read_spans(&copy)?;
    let mut paragraphs = Vec::new();
    for page in 0..document.page_count().min(5) {
        paragraphs.extend(
            document
                .paragraphs(page)
                .map_err(|error| format!("ENGINE: paragraphs: {error}"))?,
        );
    }
    let paragraph = paragraphs
        .into_iter()
        .filter(|p| swapped(&p.text).is_some())
        .max_by_key(|p| p.lines.len())
        .ok_or("FIXTURE: no editable paragraph in first five pages")?;
    let mut outside = Vec::new();
    let mut inside = Vec::new();
    for span in original_spans.iter().filter(|span| span.page < 5) {
        if span.rect.w <= 1.
            || span.rect.h <= 1.
            || span.text.contains('\n')
            || swapped(&span.text).is_none()
            || outside.iter().chain(inside.iter()).any(|other: &TextSpan| {
                other.page == span.page && (other.baseline - span.baseline).abs() < 2.
            })
        {
            continue;
        }
        let clickable = document
            .span_read_only_reason(&span.id)
            .map_err(|error| format!("ENGINE: read-only check: {error}"))?
            .is_none()
            && document
                .span_at(
                    span.page,
                    span.rect.x + span.rect.w / 2.,
                    span.rect.y + span.rect.h / 2.,
                )
                .map_err(|error| format!("ENGINE: span hit test: {error}"))?
                .is_some_and(|hit| hit.id == span.id);
        if clickable {
            if paragraph.lines.iter().any(|line| line.id == span.id) {
                inside.push(span.clone());
            } else {
                outside.push(span.clone());
            }
        }
    }
    let mut selected = outside;
    selected.extend(inside);
    selected.truncate(5);
    if selected.len() != 5 {
        return Err(format!(
            "FIXTURE: only {} clickable distinct lines in first five pages; need 5",
            selected.len()
        ));
    }
    let mut expected = texts(&original_spans);
    edit_line(cx, &copy, &selected[0], &mut expected)?;
    edit_line(cx, &copy, &selected[1], &mut expected)?;
    if reopen {
        cx.update(|window, cx| {
            app.update(cx, |app, cx| app.navigate(Navigate::Home, window, cx));
        });
        draw(cx);
        if cx.debug_bounds("editor-page-0").is_some() {
            return Err("UI: editor did not close".into());
        }
        cx.update(|window, cx| {
            app.update(cx, |app, cx| {
                app.navigate(
                    Navigate::OpenEditor {
                        path: copy.clone(),
                        sign_mode: false,
                    },
                    window,
                    cx,
                );
            });
        });
        draw(cx);
        verify_pages(&copy, &expected, "after closing and reopening", true)?;
    }
    edit_paragraph(cx, &copy, &paragraph, &mut expected)?;
    edit_line(cx, &copy, &selected[2], &mut expected)?;
    let after_three = expected.clone();
    edit_line(cx, &copy, &selected[3], &mut expected)?;
    let after_four = expected.clone();
    edit_line(cx, &copy, &selected[4], &mut expected)?;
    cx.simulate_keystrokes("cmd-z cmd-z");
    draw(cx);
    save(cx);
    verify_pages(&copy, &after_three, "after undo twice", true)?;
    cx.simulate_keystrokes("cmd-shift-z");
    draw(cx);
    save(cx);
    verify_pages(&copy, &after_four, "after redo", true)?;
    expected = after_four;

    let (word, replacement) =
        choose_word(&read_spans(&copy)?).ok_or("FIXTURE: no repeated ASCII word")?;
    cx.simulate_keystrokes("cmd-f");
    draw(cx);
    if cx.debug_bounds("find-bar").is_none() {
        return Err("UI: Find bar did not open".into());
    }
    cx.simulate_input(&word);
    draw(cx);
    click(cx, "find-case-sensitive")?;
    click(cx, "find-replacement-input")?;
    cx.simulate_input(&replacement);
    draw(cx);
    click(cx, "find-replace-all")?;
    expected = expected
        .into_iter()
        .fold(Texts::new(), |mut map, ((page, text, font), count)| {
            *map.entry((page, text.replace(&word, &replacement), font))
                .or_default() += count;
            map
        });
    cx.simulate_keystrokes("escape");
    draw(cx);
    click(cx, "editor-thumbnail-0")?;
    let page = cx
        .debug_bounds("editor-page-0")
        .ok_or("UI: page 1 not rendered")?;
    let blank = point(page.left() + px(3.), page.top() + px(3.));
    cx.simulate_mouse_move(blank, None, Modifiers::none());
    cx.simulate_mouse_down(blank, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(blank, MouseButton::Left, Modifiers::none());
    draw(cx);
    save(cx);
    if let Err(error) = verify(&copy, &expected, "after Find & Replace All") {
        let mut diagnostics = Vec::new();
        let doc = PdfDocument::open(&copy).map_err(|error| error.to_string())?;
        for span in read_spans(&copy)?
            .into_iter()
            .filter(|span| span.text.contains(&word))
            .take(3)
        {
            let new_text = span.text.replace(&word, &replacement);
            let preview = doc.preview_edit(&span.id, &new_text);
            let direct = PdfDocument::open(&copy).and_then(|mut doc| {
                let outcome = doc.edit_span(&span.id, &new_text)?;
                let found = doc.text_spans(span.page)?.iter().any(|edited| {
                    edited.text == new_text && edited.font.resource == span.font.resource
                });
                Ok((outcome, found))
            });
            diagnostics.push(format!(
                "{:?}: preview {preview:?}, direct {direct:?}",
                span.text
            ));
        }
        return Err(format!(
            "{error}; direct previews: {}",
            diagnostics.join("; ")
        ));
    }
    if std::fs::read(&backup).map_err(|error| format!("TEST: backup: {error}"))? != original {
        return Err("EDITOR: .bak is not byte-identical to original".into());
    }
    cx.simulate_keystrokes("cmd-shift-s");
    if !cx.did_prompt_for_new_path() {
        return Err("UI: Save As did not prompt".into());
    }
    let output = saved_as.clone();
    cx.simulate_new_path_selection(move |_| Some(output));
    draw(cx);
    verify(&saved_as, &expected, "after Save As")
}

fn run_fixture(cx: &mut TestAppContext, fixture: &str) {
    cx.update(gpui_component::init);
    let slot = Rc::new(RefCell::new(None));
    let out = slot.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let app = cx.new(|cx| FolioApp::new(window, cx));
        *out.borrow_mut() = Some(app.clone());
        let host = cx.new(|_| SessionHost(app));
        gpui_component::Root::new(host, window, cx)
    });
    cx.simulate_resize(size(px(2600.), px(2200.)));
    let app = slot.borrow_mut().take().unwrap();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = root.join("fixtures").join(fixture);
    let target = root
        .join("target/tmp/p6f")
        .join(fixture.trim_end_matches(".pdf"));
    let mut failures = Vec::new();
    for (name, reopen) in [("continuous", false), ("reopen", true)] {
        match run_session(&app, cx, &source, &target.join(name), reopen) {
            Ok(()) => println!("P6F\t{fixture}\t{name}\tPASS"),
            Err(error) => {
                println!(
                    "P6F\t{fixture}\t{name}\tFAIL\t{}",
                    error.replace(['\n', '\t'], " ")
                );
                failures.push(format!("{name}: {error}"));
            }
        }
    }
    assert!(failures.is_empty(), "{fixture}: {}", failures.join("; "));
}

macro_rules! fixture_test {
    ($name:ident, $file:literal) => {
        #[gpui::test]
        #[ignore = "P6f corpus regression; run explicitly to report known failures"]
        fn $name(cx: &mut TestAppContext) {
            run_fixture(cx, $file);
        }
    };
}

fixture_test!(sample, "sample.pdf");
fixture_test!(big_mixed, "big/mixed-40p.pdf");
fixture_test!(big_text, "big/text-150p.pdf");
fixture_test!(font_multiline, "fonts/multiline-paragraph.pdf");
fixture_test!(font_quartz, "fonts/quartz-mixed.pdf");
fixture_test!(font_rotated, "fonts/rotated-90.pdf");
fixture_test!(font_std14, "fonts/std14-helvetica.pdf");
fixture_test!(font_type0, "fonts/type0-identity.pdf");
fixture_test!(realworld_01, "realworld/01-chrome-article.pdf");
fixture_test!(realworld_02, "realworld/02-chrome-two-column.pdf");
fixture_test!(realworld_03, "realworld/03-chrome-ligatures-kerning.pdf");
fixture_test!(realworld_04, "realworld/04-chrome-invoice-form.pdf");
fixture_test!(realworld_05, "realworld/05-webkit-report.pdf");
fixture_test!(realworld_06, "realworld/06-webkit-two-column.pdf");
fixture_test!(realworld_07, "realworld/07-coretext-kerned-ligatures.pdf");
fixture_test!(realworld_08, "realworld/08-coretext-cid-cjk.pdf");
fixture_test!(realworld_09, "realworld/09-pdfkit-contract-rotated.pdf");
fixture_test!(realworld_10, "realworld/10-textutil-cupsfilter.pdf");
fixture_test!(realworld_11, "realworld/11-appkit-print-op.pdf");
fixture_test!(realworld_12, "realworld/12-cid2-type0-invoice.pdf");
