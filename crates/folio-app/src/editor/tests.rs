use super::*;
use folio_core::FieldKind;
use gpui::{
    AppContext, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, point,
    px, size,
};
use std::{cell::RefCell, rc::Rc};

struct TestHost {
    _app: Entity<FolioApp>,
    editor: Entity<EditorView>,
}

struct TestFindBar;

impl Render for TestFindBar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .debug_selector(|| "test-find-bar".into())
            .child("Find")
    }
}

impl Render for TestHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.editor.clone()
    }
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample.pdf")
}

fn mount(cx: &mut TestAppContext, zoom: f32) -> (Entity<EditorView>, &mut VisualTestContext) {
    mount_file(cx, zoom, fixture())
}

fn mount_file(
    cx: &mut TestAppContext,
    zoom: f32,
    path: PathBuf,
) -> (Entity<EditorView>, &mut VisualTestContext) {
    cx.update(gpui_component::init);
    let editor_slot = Rc::new(RefCell::new(None));
    let slot = editor_slot.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let app = cx.new(|cx| FolioApp::new(window, cx));
        let editor = cx.new(|cx| EditorView::new(app.downgrade(), path, false, window, cx));
        *slot.borrow_mut() = Some(editor.clone());
        let host = cx.new(|_| TestHost { _app: app, editor });
        gpui_component::Root::new(host, window, cx)
    });
    cx.simulate_resize(size(px(2600.), px(2200.)));
    let editor = editor_slot.borrow_mut().take().unwrap();
    editor.update(cx, |editor, cx| {
        editor.zoom = zoom;
        cx.notify();
    });
    draw(cx);
    (editor, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
}

fn click_at(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_mouse_move(position, None, Modifiers::none());
    cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
    draw(cx);
}

fn click_control(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing control {selector}"));
    click_at(cx, bounds.center());
}

fn page_point(
    editor: &Entity<EditorView>,
    cx: &mut VisualTestContext,
    x: f32,
    y: f32,
) -> Point<Pixels> {
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        let origin = editor.page_origins[&0].get().origin;
        point(
            origin.x + px(x * editor.zoom),
            origin.y + px(y * editor.zoom),
        )
    })
}

fn drag(
    editor: &Entity<EditorView>,
    cx: &mut VisualTestContext,
    start: (f32, f32),
    end: (f32, f32),
) {
    let a = page_point(editor, cx, start.0, start.1);
    let b = page_point(editor, cx, end.0, end.1);
    cx.simulate_mouse_move(a, None, Modifiers::none());
    cx.simulate_mouse_down(a, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(b, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(b, MouseButton::Left, Modifiers::none());
    draw(cx);
}

pub(crate) fn report_inline_typography(cx: &mut TestAppContext, root: &std::path::Path) {
    for folder in ["fonts", "realworld"] {
        let directory = root.join("fixtures").join(folder);
        let mut files: Vec<_> = std::fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "pdf"))
            .collect();
        files.sort();
        for path in files {
            let label = format!("{}/{}", folder, path.file_name().unwrap().to_string_lossy());
            let (editor, cx) = mount_file(cx, 1., path);
            let spans = cx.update(|_, cx| {
                editor
                    .read(cx)
                    .document
                    .as_ref()
                    .unwrap()
                    .text_spans(0)
                    .unwrap()
            });
            let runs = cx.update(|_, cx| {
                editor
                    .read(cx)
                    .document
                    .as_ref()
                    .unwrap()
                    .text_runs(0)
                    .unwrap()
            });
            for (index, span) in spans.iter().enumerate() {
                for zoom in [1., 2.] {
                    cx.update(|window, cx| {
                        editor.update(cx, |editor, cx| {
                            editor.zoom = zoom;
                            editor.text_edit = None;
                            editor.begin_text(
                                0,
                                span.rect,
                                span.text.clone(),
                                span.size,
                                Some(span.clone()),
                                window,
                                cx,
                            );
                            cx.notify();
                        });
                    });
                    draw(cx);
                    cx.update(|window, cx| {
                        let editor = editor.read(cx);
                        let edit = editor.text_edit.as_ref().unwrap();
                        let fonts = cx.text_system().all_font_names();
                        let font = super::canvas::inline_font(span, &fonts);
                        let text = edit.input.read(cx).value().to_string();
                        let match_type = if span.font.family == ".SFNS" || super::canvas::matching_family(&span.font.family, &fonts).is_some() { "matched" } else { "fallback" };
                        if span.text.is_empty() || span.text.contains('\n') || text != span.text {
                            for (line_index, part) in span.text.split('\n').enumerate() {
                                let line = window.text_system().shape_line(
                                    part.to_string().into(),
                                    px(span.size * zoom),
                                    &[gpui::TextRun { len: part.len(), font: font.clone(), ..Default::default() }],
                                    None,
                                );
                                let matches: Vec<_> = runs.iter().filter(|run| {
                                    !part.trim().is_empty()
                                        && run.text.trim() == part.trim()
                                        && run.rect.x < span.rect.x + span.rect.w + 2.
                                        && run.rect.x + run.rect.w + 2. > span.rect.x
                                        && run.rect.y < span.rect.y + span.rect.h + 2.
                                        && run.rect.y + run.rect.h + 2. > span.rect.y
                                }).collect();
                                let target = if matches.len() == 1 { Some(matches[0].rect.w * zoom) } else { None };
                                let width = f32::from(line.width);
                                let error = target.filter(|width| *width > 0.).map(|target| format!("{:.2}", (width / target - 1.) * 100.)).unwrap_or_else(|| "-".into());
                                println!("TYPOLINE\t{label}\t{index}\t{line_index}\t{zoom}\t{}\t{width:.3}\t{}\t{error}\t{match_type}\t{:?}\t{:?}\t{}", font.family, target.map(|w| format!("{w:.3}")).unwrap_or_else(|| "-".into()), part, text, matches.len());
                            }
                            println!("TYPO\t{label}\t{index}\t{zoom}\t{}\t-\t-\t{match_type} multiline/normalized; see line measurements\t{}", font.family, span.font.family);
                            return;
                        }
                        let line = window.text_system().shape_line(
                            text.clone().into(),
                            px(span.size * zoom),
                            &[gpui::TextRun { len: text.len(), font: font.clone(), ..Default::default() }],
                            None,
                        );
                        let input = edit.input.read(cx);
                        let bounds = input.text_bounds().unwrap();
                        let line_height = input.line_height().unwrap();
                        let baseline = bounds.top() + (line_height - line.ascent - line.descent) / 2. + line.ascent;
                        let page_top = editor.page_origins[&0].get().origin.y;
                        let baseline_error = f32::from(baseline - page_top) - span.baseline * zoom;
                        let width_error = (f32::from(line.width) / (span.rect.w * zoom) - 1.) * 100.;
                        println!("TYPO\t{label}\t{index}\t{zoom}\t{}\t{width_error:.2}\t{baseline_error:.2}\t{match_type}\t{}", font.family, span.font.family);
                    });
                }
            }
        }
    }
}

fn annotations(editor: &Entity<EditorView>, cx: &mut VisualTestContext) -> Vec<Annotation> {
    cx.update(|_, cx| editor.read(cx).annotations.clone())
}

fn assert_rect(actual: PdfRect, expected: PdfRect) {
    for (name, a, b) in [
        ("x", actual.x, expected.x),
        ("y", actual.y, expected.y),
        ("width", actual.w, expected.w),
        ("height", actual.h, expected.h),
    ] {
        assert!((a - b).abs() <= 2., "{name}: {a} differs from {b}");
    }
}

fn reset(editor: &Entity<EditorView>, cx: &mut VisualTestContext) {
    editor.update(cx, |editor, cx| {
        editor.annotations.clear();
        editor.selected = None;
        editor.undo.clear();
        editor.redo.clear();
        cx.notify();
    });
    draw(cx);
}

fn check_drag_tools(cx: &mut TestAppContext, zoom: f32) {
    let (editor, cx) = mount(cx, zoom);
    for (selector, kind) in [
        ("editor-tool-Highlight", 0),
        ("editor-tool-Draw", 1),
        ("editor-tool-Rectangle", 2),
        ("editor-tool-Ellipse", 3),
        ("editor-tool-Line", 4),
        ("editor-tool-Whiteout", 5),
        ("editor-tool-Text field", 6),
        ("editor-tool-Checkbox", 7),
    ] {
        reset(&editor, cx);
        click_control(cx, selector);
        drag(&editor, cx, (50., 70.), (130., 110.));
        let annotations = annotations(&editor, cx);
        assert_eq!(annotations.len(), 1, "{selector}");
        let annotation = &annotations[0];
        assert_eq!(annotation.page(), 0, "{selector}");
        assert!(
            match (kind, annotation) {
                (0, Annotation::Highlight { .. })
                | (1, Annotation::Ink { .. })
                | (2, Annotation::Rect { .. })
                | (3, Annotation::Ellipse { .. })
                | (4, Annotation::Line { .. })
                | (5, Annotation::Whiteout { .. }) => true,
                (
                    6,
                    Annotation::FormField {
                        kind: FieldKind::Text,
                        ..
                    },
                )
                | (
                    7,
                    Annotation::FormField {
                        kind: FieldKind::Checkbox,
                        ..
                    },
                ) => true,
                _ => false,
            },
            "{selector}: {annotation:?}"
        );
        assert_rect(state::bounds(annotation), PdfRect::new(50., 70., 80., 40.));
    }
}

#[gpui::test]
fn drag_tools_at_100_percent(cx: &mut TestAppContext) {
    check_drag_tools(cx, 1.);
}

#[gpui::test]
fn drag_tools_at_200_percent(cx: &mut TestAppContext) {
    check_drag_tools(cx, 2.);
}

#[gpui::test]
fn unchanged_normalized_span_does_not_modify_document(cx: &mut TestAppContext) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/realworld/01-chrome-article.pdf");
    let (editor, cx) = mount_file(cx, 1., path);
    let original = cx.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            let original = editor.document.as_ref().unwrap().text_spans(0).unwrap()[0].clone();
            let mut span = original.clone();
            span.text.push_str("\nsecond line");
            editor.begin_text(
                0,
                span.rect,
                span.text.clone(),
                span.size,
                Some(span.clone()),
                window,
                cx,
            );
            assert_ne!(editor.text_edit.as_ref().unwrap().initial_text, span.text);
            original
        })
    });
    draw(cx);
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        assert!(editor.text_edit.is_none());
        assert!(!editor.dirty);
        assert!(editor.undo.is_empty());
        assert_eq!(
            editor.document.as_ref().unwrap().text_spans(0).unwrap()[0],
            original
        );
    });
}

pub(crate) fn check_preview_mode_quartz(cx: &mut TestAppContext, root: &std::path::Path) {
    let path = root.join("fixtures/fonts/quartz-mixed.pdf");
    let (editor, cx) = mount_file(cx, 1., path);
    let span = cx.update(|_, cx| {
        editor
            .read(cx)
            .document
            .as_ref()
            .unwrap()
            .text_spans(0)
            .unwrap()[1]
            .clone()
    });
    let position = page_point(
        &editor,
        cx,
        span.rect.x + span.rect.w / 2.,
        span.rect.y + span.rect.h / 2.,
    );
    click_at(cx, position);
    let (mode, has_fonts) = cx.update(|_, cx| {
        (
            editor.read(cx).text_edit.as_ref().unwrap().preview_mode,
            !cx.text_system().all_font_names().is_empty(),
        )
    });
    if has_fonts {
        assert!(!mode, "matching Georgia span should remain inline");
        assert!(cx.debug_bounds("editor-text-input").is_some());
        assert!(cx.debug_bounds("editor-preview-input").is_none());
    } else {
        assert!(
            mode,
            "unreliable test-font measurements must use preview mode"
        );
        assert!(cx.debug_bounds("editor-preview-input").is_some());
    }
}

#[gpui::test]
fn preview_mode_quartz_follows_font_measurements(cx: &mut TestAppContext) {
    check_preview_mode_quartz(cx, &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
}

pub(crate) fn check_preview_mode_rotated(cx: &mut TestAppContext, root: &std::path::Path) {
    let path = root.join("fixtures/fonts/rotated-90.pdf");
    let (editor, cx) = mount_file(cx, 1., path);
    let span = cx.update(|_, cx| {
        editor
            .read(cx)
            .document
            .as_ref()
            .unwrap()
            .text_spans(0)
            .unwrap()[0]
            .clone()
    });
    let position = page_point(
        &editor,
        cx,
        span.rect.x + span.rect.w / 2.,
        span.rect.y + span.rect.h / 2.,
    );
    click_at(cx, position);
    cx.update(|_, cx| {
        let edit = editor.read(cx).text_edit.as_ref().unwrap();
        assert_eq!(edit.span.as_ref().unwrap().id, span.id);
        assert!(edit.preview_mode);
        assert!(edit.preview_image.is_none());
    });
    assert!(cx.debug_bounds("editor-preview-input").is_some());
    assert!(cx.debug_bounds("editor-text-input").is_none());

    let replacement: String = span
        .text
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .take(2)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input(&replacement.chars().next().unwrap().to_string());
    draw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(100));
    draw(cx);
    cx.update(|_, cx| {
        assert!(
            editor
                .read(cx)
                .text_edit
                .as_ref()
                .unwrap()
                .preview_image
                .is_none()
        )
    });
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input(&replacement);
    draw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(20));
    draw(cx);
    cx.update(|_, cx| {
        assert!(
            editor
                .read(cx)
                .text_edit
                .as_ref()
                .unwrap()
                .preview_image
                .is_none()
        )
    });
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(100));
    draw(cx);
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        let edit = editor.text_edit.as_ref().unwrap();
        assert!(
            edit.preview.as_ref().is_some_and(Result::is_ok),
            "{:?}",
            edit.preview
        );
        let preview = edit.preview_image.as_ref().expect("preview image");
        let History::Document { bytes, .. } = editor.document_history().unwrap() else {
            panic!("missing document bytes");
        };
        let mut staged = PdfDocument::open_bytes(&bytes).unwrap();
        staged.edit_span(&span.id, &replacement).unwrap();
        let expected = staged.render_page(0, 2.).unwrap();
        let x = (preview.rect.x * 2.).round() as usize;
        let y = (preview.rect.y * 2.).round() as usize;
        let width = (preview.rect.w * 2.).round() as usize;
        let height = (preview.rect.h * 2.).round() as usize;
        let actual = preview.image.as_bytes(0).unwrap();
        assert_eq!(actual.len(), width * height * 4);
        for row in 0..height {
            for col in 0..width {
                let i = (row * width + col) * 4;
                let j = ((y + row) * expected.width as usize + x + col) * 4;
                assert_eq!(
                    &actual[i..i + 4],
                    &[
                        expected.rgba[j + 2],
                        expected.rgba[j + 1],
                        expected.rgba[j],
                        expected.rgba[j + 3]
                    ]
                );
            }
        }
        assert_eq!(
            editor.document.as_ref().unwrap().text_spans(0).unwrap()[0],
            span
        );
        assert!(editor.undo.is_empty());
        assert!(!editor.dirty);
    });
    assert!(cx.debug_bounds("editor-preview-image").is_some());
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input(&format!("{replacement}{replacement}"));
    draw(cx);
    cx.simulate_keystrokes("escape");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(120));
    draw(cx);
    assert!(cx.debug_bounds("editor-preview-image").is_none());
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        assert!(editor.text_edit.is_none());
        assert!(!editor.dirty);
        assert!(editor.undo.is_empty());
    });
}

#[gpui::test]
fn preview_mode_rotated_renders_staged_edit(cx: &mut TestAppContext) {
    check_preview_mode_rotated(cx, &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
}

fn check_original_font_edit(cx: &mut TestAppContext, zoom: f32) {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/quartz-mixed.pdf");
    let (editor, cx) = mount_file(cx, zoom, path);
    let span = cx.update(|_, cx| {
        let editor = editor.read(cx);
        assert_eq!(editor.tool, Tool::EditText);
        let spans = editor.document.as_ref().unwrap().text_spans(0).unwrap();
        let span = spans[1].clone();
        assert_eq!(span.font.resource, "TT2");
        assert_eq!(span.text, "Regular Georgia serif line for editing.");
        span
    });
    let scale = (zoom * 2.).to_bits();
    let original_image = cx.update(|_, cx| editor.read(cx).cache[&(0, scale)].clone());
    let position = page_point(
        &editor,
        cx,
        span.rect.x + span.rect.w / 2.,
        span.rect.y + span.rect.h / 2.,
    );
    cx.simulate_mouse_move(position, None, Modifiers::none());
    draw(cx);
    cx.update(|_, cx| assert!(editor.read(cx).hovered_span.is_some()));
    let hover = cx.debug_bounds("editor-hover-editable").unwrap();
    let expected = page_point(&editor, cx, span.rect.x, span.rect.y);
    assert!((f32::from(hover.left() - expected.x)).abs() < 1.);
    assert!(
        (f32::from(hover.top() - expected.y)).abs() < 1.,
        "hover {hover:?}, expected {expected:?}, selected {:?}",
        cx.update(|_, cx| editor
            .read(cx)
            .hovered_span
            .as_ref()
            .map(|hover| hover.span.clone()))
    );
    click_at(cx, position);
    cx.update(|window, cx| {
        let edit = editor.read(cx).text_edit.as_ref().expect("span editor");
        assert_eq!(
            edit.input.read(cx).value(),
            edit.span.as_ref().unwrap().text
        );
        if edit.preview_mode {
            return;
        }
        let line_height = edit.input.read(cx).line_height().unwrap();
        assert!(
            (f32::from(line_height) - span.rect.h * zoom).abs() < 1.,
            "line height {line_height:?} at zoom {zoom}"
        );
        let font = super::canvas::inline_font(&span, &cx.text_system().all_font_names());
        let line = window.text_system().shape_line(
            span.text.clone().into(),
            px(span.size * zoom),
            &[gpui::TextRun {
                len: span.text.len(),
                font,
                ..Default::default()
            }],
            None,
        );
        let input_top = edit.input.read(cx).text_bounds().unwrap().top();
        let baseline = input_top + (line_height - line.ascent - line.descent) / 2. + line.ascent;
        let page_top = editor.read(cx).page_origins[&0].get().origin.y;
        assert!((f32::from(baseline - page_top) - span.baseline * zoom).abs() < 1.);
    });
    assert!(cx.debug_bounds("editor-font-badge").is_some());
    assert_eq!(
        super::overlay::font_badge(&span, None),
        format!("Font: {} {}pt — original", span.font.base_font, span.size)
    );
    if let Some(bounds) = cx.debug_bounds("editor-text-input") {
        let expected = page_point(&editor, cx, span.rect.x, span.rect.y);
        assert!((f32::from(bounds.left() - expected.x)).abs() < 1.);
        assert!((f32::from(bounds.top() - expected.y)).abs() < 1.);
    } else {
        assert!(cx.debug_bounds("editor-preview-input").is_some());
    }
    cx.simulate_keystrokes("escape");
    draw(cx);
    cx.update(|_, cx| assert!(editor.read(cx).text_edit.is_none()));

    click_at(cx, position);
    cx.simulate_keystrokes("cmd-a");
    let replacement = "Georgia serif line for editing.";
    cx.simulate_input(replacement);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(120));
    draw(cx);
    cx.update(|_, cx| {
        let edit = editor.read(cx).text_edit.as_ref().expect("span editor");
        assert_eq!(edit.input.read(cx).value(), replacement);
        assert!(
            edit.preview
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .font_preserved
        );
        assert!(
            editor
                .read(cx)
                .document
                .as_ref()
                .unwrap()
                .text_spans(0)
                .unwrap()
                .iter()
                .any(|s| s.text == span.text)
        );
    });
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        assert!(editor.text_edit.is_none(), "{:?}", editor.error);
        assert!(editor.annotations.is_empty());
        let edited = editor.document.as_ref().unwrap().text_spans(0).unwrap();
        assert!(
            edited
                .iter()
                .any(|s| s.text == replacement && s.font.resource == "TT2"),
            "{edited:?}"
        );
        let image = &editor.cache[&(0, scale)];
        assert!(!std::sync::Arc::ptr_eq(&original_image, image));
        assert_ne!(original_image.as_bytes(0), image.as_bytes(0));
        assert_eq!(
            editor.edit_badge.as_deref(),
            Some(super::overlay::font_badge(&span, None).as_str())
        );
    });
    cx.simulate_keystrokes("cmd-z");
    draw(cx);
    cx.update(|_, cx| {
        assert!(
            editor
                .read(cx)
                .document
                .as_ref()
                .unwrap()
                .text_spans(0)
                .unwrap()
                .iter()
                .any(|s| s.text == span.text && s.font.resource == "TT2")
        );
    });
    cx.simulate_keystrokes("cmd-shift-z");
    draw(cx);
    super::toolbar::with_temporary_pdf(|path| {
        let source =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/quartz-mixed.pdf");
        std::fs::copy(source, path).map_err(|error| error.to_string())?;
        editor.update(cx, |editor, _| editor.path = path.to_path_buf());
        cx.simulate_keystrokes("cmd-s");
        draw(cx);
        let reopened = PdfDocument::open(path).map_err(|error| error.to_string())?;
        if !reopened
            .text_spans(0)
            .map_err(|error| error.to_string())?
            .iter()
            .any(|s| s.text == replacement && s.font.resource == "TT2")
        {
            return Err("Saved PDF did not contain edited text".into());
        }
        std::fs::remove_file(path.with_file_name("document.pdf.bak"))
            .map_err(|error| error.to_string())?;
        Ok(())
    })
    .unwrap();
}

#[gpui::test]
fn hover_read_only_tooltip_and_font_preview_badges(cx: &mut TestAppContext) {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/std14-helvetica.pdf");
    let (editor, cx) = mount_file(cx, 1., path);
    let span = cx.update(|_, cx| {
        editor
            .read(cx)
            .document
            .as_ref()
            .unwrap()
            .text_spans(0)
            .unwrap()[0]
            .clone()
    });
    let position = page_point(
        &editor,
        cx,
        span.rect.x + 5.,
        span.rect.y + span.rect.h / 2.,
    );
    cx.simulate_mouse_move(position, None, Modifiers::none());
    draw(cx);
    editor.update(cx, |editor, cx| {
        editor.hovered_span.as_mut().unwrap().read_only_reason =
            Some("Type3 fonts are read-only".into());
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("editor-hover-read-only").is_some());
    assert!(
        cx.debug_bounds("editor-read-only-tooltip:Type3 fonts are read-only")
            .is_some()
    );
    cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
    draw(cx);
    cx.update(|_, cx| assert!(editor.read(cx).text_edit.is_none()));
    editor.update(cx, |editor, cx| {
        editor.hovered_span.as_mut().unwrap().read_only_reason = None;
        cx.notify();
    });
    click_at(cx, position);
    let expected = format!(
        "Font: {} {}pt — substituted with Helvetica",
        span.font.base_font, span.size
    );
    editor.update(cx, |editor, cx| {
        editor.text_edit.as_mut().unwrap().preview = Some(Ok(folio_core::textedit::EditOutcome {
            font_preserved: false,
            resubset: false,
            substituted_chars: vec!['€'],
            substitute_font: Some("Helvetica".into()),
        }));
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("editor-font-badge").is_some());
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        let preview = editor
            .text_edit
            .as_ref()
            .unwrap()
            .preview
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap();
        assert_eq!(super::overlay::font_badge(&span, Some(preview)), expected);
    });
    editor.update(cx, |editor, cx| {
        editor.text_edit.as_mut().unwrap().preview = Some(Err("preview error".into()));
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("editor-font-badge").is_some());
}

#[gpui::test]
fn find_hooks_highlight_scroll_and_mount_slot(cx: &mut TestAppContext) {
    let (editor, cx) = mount(cx, 1.);
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);
    cx.update(|window, cx| {
        let bar = cx.new(|_| TestFindBar);
        editor.update(cx, |editor, cx| {
            assert!(!editor.all_text_spans().unwrap().is_empty());
            editor.set_find_bar(Some(bar.into()), cx);
            editor
                .set_search_highlights(
                    vec![
                        SearchHighlight {
                            page: 0,
                            rect: PdfRect::new(72., 72., 60., 15.),
                        },
                        SearchHighlight {
                            page: 2,
                            rect: PdfRect::new(72., 550., 60., 15.),
                        },
                    ],
                    Some(0),
                    cx,
                )
                .unwrap();
            assert!(editor.set_search_highlights(vec![], Some(0), cx).is_err());
            editor.scroll_to_search_match(1, window, cx).unwrap();
        });
    });
    draw(cx);
    assert!(cx.debug_bounds("test-find-bar").is_some());
    assert!(cx.debug_bounds("editor-search-highlight-1").is_some());
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        assert_eq!(editor.active_search_highlight, Some(1));
        assert_eq!(editor.page, 2);
        assert!(editor.scroll.offset().y < px(0.));
        let origin = editor.page_origins[&2].get().origin;
        let viewport = editor.scroll.bounds();
        let highlight_y = origin.y + px(557.5);
        assert!(highlight_y >= viewport.top() && highlight_y <= viewport.bottom());
    });
    editor.update(cx, |editor, cx| editor.set_find_bar(None, cx));
    draw(cx);
    assert!(cx.debug_bounds("test-find-bar").is_none());
}

#[gpui::test]
fn find_batch_replacements_are_one_undo_step_and_reject_stale_spans(cx: &mut TestAppContext) {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/quartz-mixed.pdf");
    let (editor, cx) = mount_file(cx, 1., path);
    let spans = cx.update(|_, cx| editor.read(cx).all_text_spans().unwrap());
    let replacements = vec![
        SpanReplacement {
            span: spans[0].clone(),
            text: "Folio Font".into(),
        },
        SpanReplacement {
            span: spans[1].clone(),
            text: "Georgia serif line for editing.".into(),
        },
    ];
    let position = page_point(
        &editor,
        cx,
        spans[1].rect.x + 5.,
        spans[1].rect.y + spans[1].rect.h / 2.,
    );
    click_at(cx, position);
    assert!(
        editor
            .update(cx, |editor, cx| editor
                .replace_text_spans(replacements.clone(), cx))
            .is_err()
    );
    cx.simulate_keystrokes("escape");
    draw(cx);
    let results = editor
        .update(cx, |editor, cx| {
            editor.replace_text_spans(replacements.clone(), cx)
        })
        .unwrap();
    assert!(
        results.iter().all(|result| result.outcome.is_ok()),
        "{results:?}"
    );
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        assert!(editor.is_dirty());
        assert_eq!(editor.undo.len(), 1);
        let updated = editor.all_text_spans().unwrap();
        for replacement in &replacements {
            assert!(updated.iter().any(|span| span.text == replacement.text));
        }
    });
    let stale = editor
        .update(cx, |editor, cx| {
            editor.replace_text_spans(vec![replacements[0].clone()], cx)
        })
        .unwrap();
    assert!(stale[0].outcome.is_err());
    cx.update(|_, cx| assert_eq!(editor.read(cx).undo.len(), 1));
    cx.simulate_keystrokes("cmd-z");
    draw(cx);
    cx.update(|_, cx| {
        let original = editor.read(cx).all_text_spans().unwrap();
        assert!(replacements.iter().all(|replacement| {
            original
                .iter()
                .any(|span| span.text == replacement.span.text)
        }));
    });
    cx.simulate_keystrokes("cmd-shift-z");
    draw(cx);
    cx.update(|_, cx| {
        let redone = editor.read(cx).all_text_spans().unwrap();
        assert!(
            replacements
                .iter()
                .all(|replacement| redone.iter().any(|span| span.text == replacement.text))
        );
    });
    let mut invalid = spans[2].clone();
    invalid.id.page = 9999;
    let mixed = editor
        .update(cx, |editor, cx| {
            editor.replace_text_spans(
                vec![
                    SpanReplacement {
                        span: invalid,
                        text: "invalid".into(),
                    },
                    SpanReplacement {
                        span: spans[2].clone(),
                        text: "Italic Georgia note".into(),
                    },
                ],
                cx,
            )
        })
        .unwrap();
    assert!(mixed[0].outcome.is_err());
    assert!(mixed[1].outcome.is_ok(), "{mixed:?}");
}

#[gpui::test]
fn original_font_edit_commit_cancel_undo_and_save(cx: &mut TestAppContext) {
    check_original_font_edit(cx, 1.);
}

#[gpui::test]
fn original_font_edit_at_double_zoom(cx: &mut TestAppContext) {
    check_original_font_edit(cx, 2.);
}

#[gpui::test]
fn inline_text_selection_and_keyboard_navigation(cx: &mut TestAppContext) {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/quartz-mixed.pdf");
    let (editor, cx) = mount_file(cx, 1., path);
    let span = cx.update(|_, cx| {
        editor
            .read(cx)
            .document
            .as_ref()
            .unwrap()
            .text_spans(0)
            .unwrap()[1]
            .clone()
    });
    let position = page_point(
        &editor,
        cx,
        span.rect.x + 5.,
        span.rect.y + span.rect.h / 2.,
    );
    click_at(cx, position);
    let input = cx.update(|_, cx| editor.read(cx).text_edit.as_ref().unwrap().input.clone());
    let input_bounds = cx.update(|_, cx| input.read(cx).input_bounds());
    let word_position = point(input_bounds.left() + px(12.), input_bounds.center().y);
    cx.simulate_mouse_move(word_position, None, Modifiers::none());
    cx.simulate_event(gpui::MouseDownEvent {
        button: MouseButton::Left,
        position: word_position,
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    cx.simulate_event(gpui::MouseUpEvent {
        button: MouseButton::Left,
        position: word_position,
        modifiers: Modifiers::none(),
        click_count: 2,
    });
    cx.update(|_, cx| {
        let state = input.read(cx);
        assert_eq!(&state.value()[state.selected_range()], "Regular");
    });
    cx.simulate_keystrokes("end left shift-left");
    cx.update(|_, cx| {
        let state = input.read(cx);
        assert_eq!(
            state.selected_range(),
            span.text.len() - 2..span.text.len() - 1
        );
    });
    cx.simulate_keystrokes("home right");
    cx.update(|_, cx| assert_eq!(input.read(cx).selected_range(), 1..1));
    cx.simulate_keystrokes("cmd-a");
    cx.update(|_, cx| assert_eq!(input.read(cx).selected_range(), 0..span.text.len()));
    cx.simulate_keystrokes("backspace");
    draw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(120));
    draw(cx);
    cx.update(|_, cx| {
        assert!(
            editor
                .read(cx)
                .text_edit
                .as_ref()
                .unwrap()
                .preview
                .as_ref()
                .unwrap()
                .is_err()
        );
    });
    cx.simulate_input("G");
    draw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(120));
    draw(cx);
    cx.update(|_, cx| {
        assert!(
            editor
                .read(cx)
                .text_edit
                .as_ref()
                .unwrap()
                .preview
                .as_ref()
                .unwrap()
                .is_ok()
        );
    });
    cx.simulate_keystrokes("cmd-z");
    cx.update(|_, cx| assert_ne!(input.read(cx).value(), "G"));
    cx.simulate_keystrokes("cmd-shift-z");
    cx.update(|_, cx| assert_eq!(input.read(cx).value(), "G"));
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| assert!(editor.read(cx).text_edit.is_none()));
}

#[gpui::test]
fn paragraph_toggle_edit_undo_and_triple_click(cx: &mut TestAppContext) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/fonts/multiline-paragraph.pdf");
    let (editor, cx) = mount_file(cx, 1., path);
    let paragraph = cx.update(|_, cx| {
        editor
            .read(cx)
            .document
            .as_ref()
            .unwrap()
            .paragraphs(0)
            .unwrap()
            .into_iter()
            .find(|p| p.text.starts_with("Folio edits"))
            .unwrap()
    });
    let position = page_point(
        &editor,
        cx,
        paragraph.lines[0].rect.x + 10.,
        paragraph.lines[0].rect.y + paragraph.lines[0].rect.h / 2.,
    );
    click_control(cx, "editor-paragraph-mode");
    click_at(cx, position);
    let textarea = cx.update(|_, cx| {
        let edit = editor.read(cx).text_edit.as_ref().unwrap();
        let paragraph_edit = edit.paragraph.as_ref().expect("paragraph editor");
        assert_eq!(paragraph_edit.paragraph.id, paragraph.id);
        assert_eq!(paragraph_edit.input.read(cx).value(), paragraph.text);
        paragraph_edit.input.clone()
    });
    let bounds = cx.debug_bounds("editor-text-input").unwrap();
    assert!((f32::from(bounds.size.width) - paragraph.rect.w).abs() < 1.);
    cx.simulate_keystrokes("end enter");
    cx.update(|_, cx| assert!(textarea.read(cx).value().contains('\n')));
    cx.simulate_keystrokes("cmd-enter");
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        assert!(editor.text_edit.is_some());
        assert!(
            editor
                .error
                .as_deref()
                .unwrap()
                .contains("cannot yet preserve")
        );
        assert!(!editor.dirty);
    });
    cx.simulate_keystrokes("cmd-a");
    let replacement =
        "Folio edits the original font, point size, and colour of each line in the paragraph.";
    cx.simulate_input(replacement);
    cx.simulate_keystrokes("cmd-enter");
    draw(cx);
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        assert!(editor.text_edit.is_none(), "{:?}", editor.error);
        assert!(editor.dirty);
        assert!(
            editor
                .document
                .as_ref()
                .unwrap()
                .paragraphs(0)
                .unwrap()
                .iter()
                .any(|p| p.text == replacement)
        );
        assert_eq!(editor.edit_badge.as_deref(), Some("Original font"));
    });
    cx.simulate_keystrokes("cmd-z");
    draw(cx);
    cx.update(|_, cx| {
        assert!(
            editor
                .read(cx)
                .document
                .as_ref()
                .unwrap()
                .paragraphs(0)
                .unwrap()
                .iter()
                .any(|p| p.text == paragraph.text)
        )
    });
    cx.simulate_keystrokes("cmd-shift-z");
    draw(cx);
    cx.update(|_, cx| {
        assert!(
            editor
                .read(cx)
                .document
                .as_ref()
                .unwrap()
                .paragraphs(0)
                .unwrap()
                .iter()
                .any(|p| p.text == replacement)
        )
    });
    super::toolbar::with_temporary_pdf(|path| {
        editor.update(cx, |editor, cx| editor.save_to(path.to_path_buf(), cx))?;
        let reopened = PdfDocument::open(path).map_err(|error| error.to_string())?;
        if !reopened
            .paragraphs(0)
            .map_err(|error| error.to_string())?
            .iter()
            .any(|p| p.text == replacement)
        {
            return Err("Saved PDF did not contain edited paragraph".into());
        }
        Ok(())
    })
    .unwrap();
    cx.simulate_keystrokes("cmd-z");
    draw(cx);
    click_control(cx, "editor-paragraph-mode");
    let position = page_point(
        &editor,
        cx,
        paragraph.lines[0].rect.x + 10.,
        paragraph.lines[0].rect.y + paragraph.lines[0].rect.h / 2.,
    );
    click_at(cx, position);
    for count in [2, 3] {
        cx.simulate_event(gpui::MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::none(),
            click_count: count,
            first_mouse: false,
        });
        cx.simulate_event(gpui::MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::none(),
            click_count: count,
        });
        draw(cx);
    }
    cx.update(|_, cx| {
        assert_eq!(
            editor
                .read(cx)
                .text_edit
                .as_ref()
                .unwrap()
                .paragraph
                .as_ref()
                .unwrap()
                .paragraph
                .text,
            paragraph.text
        )
    });
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| assert!(editor.read(cx).text_edit.is_none()));
}

#[gpui::test]
fn fit_width_checkbox_passes_options_to_core(cx: &mut TestAppContext) {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/quartz-mixed.pdf");
    let (editor, cx) = mount_file(cx, 1., path);
    let span = cx.update(|_, cx| {
        editor
            .read(cx)
            .document
            .as_ref()
            .unwrap()
            .text_spans(0)
            .unwrap()[1]
            .clone()
    });
    let position = page_point(
        &editor,
        cx,
        span.rect.x + 5.,
        span.rect.y + span.rect.h / 2.,
    );
    click_at(cx, position);
    cx.update(|_, cx| assert!(!editor.read(cx).text_edit.as_ref().unwrap().fit_width));
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("Georgia");
    click_control(cx, "editor-fit-width");
    cx.update(|_, cx| assert!(editor.read(cx).text_edit.as_ref().unwrap().fit_width));
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        assert!(editor.text_edit.is_none(), "{:?}", editor.error);
        let edited = editor
            .document
            .as_ref()
            .unwrap()
            .text_spans(0)
            .unwrap()
            .into_iter()
            .find(|s| s.text == "Georgia")
            .unwrap();
        assert!(
            (edited.rect.w - span.rect.w).abs() < 3.,
            "fit: {} original: {}",
            edited.rect.w,
            span.rect.w
        );
    });
}

#[gpui::test]
fn saves_edited_bytes_and_annotations_without_renaming_fonts(cx: &mut TestAppContext) {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/std14-helvetica.pdf");
    let (editor, cx) = mount_file(cx, 1., path);
    let span = cx.update(|_, cx| {
        editor
            .read(cx)
            .document
            .as_ref()
            .unwrap()
            .text_spans(0)
            .unwrap()[0]
            .clone()
    });
    let point = page_point(
        &editor,
        cx,
        span.rect.x + 5.,
        span.rect.y + span.rect.h / 2.,
    );
    click_at(cx, point);
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("Standard Helvetica Heading");
    cx.simulate_keystrokes("enter");
    draw(cx);
    let edited_bytes = super::toolbar::with_temporary_pdf(|path| {
        cx.update(|_, cx| editor.read(cx).document.as_ref().unwrap().save(path))
            .map_err(|error| error.to_string())?;
        std::fs::read(path).map_err(|error| error.to_string())
    })
    .unwrap();
    super::toolbar::with_temporary_pdf(|output| {
        editor.update(cx, |editor, cx| editor.save_to(output.to_path_buf(), cx))?;
        if std::fs::read(output).map_err(|e| e.to_string())? != edited_bytes {
            return Err("Save did not preserve the edited bytes".into());
        }
        let reopened = PdfDocument::open(output).map_err(|e| e.to_string())?;
        if !reopened
            .text_spans(0)
            .map_err(|e| e.to_string())?
            .iter()
            .any(|s| {
                s.text == "Standard Helvetica Heading" && s.font.resource == span.font.resource
            })
        {
            return Err("Save changed the text's font resource".into());
        }
        Ok(())
    })
    .unwrap();
    cx.simulate_keystrokes("cmd-z cmd-shift-z");
    draw(cx);
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        2,
        2,
        image::Rgba([0, 255, 0, 255]),
    ))
    .write_to(&mut png, image::ImageFormat::Png)
    .unwrap();
    editor.update(cx, |editor, _| {
        editor.annotations = vec![
            Annotation::Rect {
                page: 0,
                rect: PdfRect::new(200., 300., 50., 50.),
                stroke: Color::RED,
                fill: Some(Color::RED),
                width: 2.,
            },
            Annotation::Image {
                page: 0,
                rect: PdfRect::new(120., 300., 50., 50.),
                bytes: png.into_inner(),
            },
            Annotation::FormField {
                page: 0,
                rect: PdfRect::new(200., 400., 100., 25.),
                kind: FieldKind::Text,
                name: "test-field".into(),
                value: "Hello".into(),
            },
        ];
    });
    super::toolbar::with_temporary_pdf(|output| {
        editor.update(cx, |editor, cx| editor.save_to(output.to_path_buf(), cx))?;
        let verify = |path: &std::path::Path| -> Result<Vec<u8>, String> {
            let reopened = PdfDocument::open(path).map_err(|e| e.to_string())?;
            if !reopened
                .text_spans(0)
                .map_err(|e| e.to_string())?
                .iter()
                .any(|s| {
                    s.text == "Standard Helvetica Heading" && s.font.resource == span.font.resource
                })
            {
                return Err("Annotations changed the edited text's font resource".into());
            }
            if reopened
                .form_fields()
                .map_err(|e| e.to_string())?
                .iter()
                .filter(|field| field.name == "test-field")
                .count()
                != 1
            {
                return Err("Form field missing or duplicated".into());
            }
            let rendered = reopened.render_page(0, 1.).map_err(|e| e.to_string())?;
            let pixel = |x: usize, y: usize| {
                let i = (y * rendered.width as usize + x) * 4;
                &rendered.rgba[i..i + 4]
            };
            if pixel(225, 325)[0] < 180 || pixel(225, 325)[1] > 100 {
                return Err(format!("Rectangle missing: {:?}", pixel(225, 325)));
            }
            if pixel(145, 325)[1] < 180 || pixel(145, 325)[0] > 100 {
                return Err(format!("Image missing: {:?}", pixel(145, 325)));
            }
            Ok(rendered.rgba)
        };
        let first = verify(output)?;
        editor.update(cx, |editor, cx| editor.save_to(output.to_path_buf(), cx))?;
        if verify(output)? != first {
            return Err("Repeated save changed the rendered page".into());
        }
        let reopened = PdfDocument::open(output).map_err(|e| e.to_string())?;
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            2,
            2,
            image::Rgba([0, 0, 255, 255]),
        ))
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
        super::toolbar::with_temporary_pdf(|next| {
            reopened
                .save_with_annotations(
                    next,
                    &[Annotation::Image {
                        page: 0,
                        rect: PdfRect::new(300., 300., 50., 50.),
                        bytes: png.into_inner(),
                    }],
                )
                .map_err(|e| e.to_string())?;
            let second = PdfDocument::open(next)
                .map_err(|e| e.to_string())?
                .render_page(0, 1.)
                .map_err(|e| e.to_string())?;
            let pixel = |x: usize, y: usize| {
                let i = (y * second.width as usize + x) * 4;
                &second.rgba[i..i + 4]
            };
            if pixel(145, 325)[1] < 180 || pixel(325, 325)[2] < 180 {
                return Err("Saving another image changed the previous image".into());
            }
            Ok(())
        })?;
        let mut backup = output.as_os_str().to_os_string();
        backup.push(".bak");
        std::fs::remove_file(PathBuf::from(backup)).map_err(|e| e.to_string())?;
        Ok(())
    })
    .unwrap();
}

#[gpui::test]
fn shell_hooks_observe_state_and_preserve_first_backup(cx: &mut TestAppContext) {
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/std14-helvetica.pdf");
    super::toolbar::with_temporary_pdf(|path| {
        std::fs::copy(&source, path).map_err(|e| e.to_string())?;
        let original = std::fs::read(path).map_err(|e| e.to_string())?;
        let (editor, cx) = mount_file(cx, 1., path.to_path_buf());
        let changes = Rc::new(RefCell::new(Vec::new()));
        let recorded = changes.clone();
        let _subscription = cx.update(|_, cx| {
            cx.observe(&editor, move |editor, cx| {
                let editor = editor.read(cx);
                recorded
                    .borrow_mut()
                    .push((editor.path().to_path_buf(), editor.is_dirty()));
            })
        });
        let span = cx.update(|_, cx| {
            assert!(!editor.read(cx).is_dirty());
            editor
                .read(cx)
                .document
                .as_ref()
                .unwrap()
                .text_spans(0)
                .unwrap()[0]
                .clone()
        });
        let point = page_point(
            &editor,
            cx,
            span.rect.x + 5.,
            span.rect.y + span.rect.h / 2.,
        );
        click_at(cx, point);
        cx.update(|_, cx| assert!(editor.read(cx).is_dirty()));
        assert!(
            editor
                .update(cx, |editor, cx| editor.save_to_current_path(cx))
                .is_err()
        );
        assert_eq!(std::fs::read(path).map_err(|e| e.to_string())?, original);
        cx.simulate_keystrokes("escape");
        draw(cx);
        editor.update(cx, |editor, cx| {
            editor.dirty = true;
            cx.notify();
        });
        editor.update(cx, |editor, cx| editor.save_to_current_path(cx))?;
        let backup = path.with_file_name("document.pdf.bak");
        assert_eq!(std::fs::read(&backup).map_err(|e| e.to_string())?, original);
        std::fs::write(path, b"changed after the first save").map_err(|e| e.to_string())?;
        editor.update(cx, |editor, cx| {
            editor.dirty = true;
            cx.notify();
        });
        editor.update(cx, |editor, cx| editor.save_to_current_path(cx))?;
        assert_eq!(std::fs::read(&backup).map_err(|e| e.to_string())?, original);

        let destination = path.with_file_name("other.pdf");
        let destination_backup = path.with_file_name("other.pdf.bak");
        std::fs::copy(&source, &destination).map_err(|e| e.to_string())?;
        std::fs::create_dir(&destination_backup).map_err(|e| e.to_string())?;
        editor.update(cx, |editor, cx| {
            editor.dirty = true;
            cx.notify();
        });
        assert!(
            editor
                .update(cx, |editor, cx| editor.save_to(destination.clone(), cx))
                .is_err()
        );
        cx.update(|_, cx| {
            assert!(editor.read(cx).is_dirty());
            assert_eq!(editor.read(cx).path(), path);
        });
        assert_eq!(
            std::fs::read(&destination).map_err(|e| e.to_string())?,
            original
        );
        std::fs::remove_dir(&destination_backup).map_err(|e| e.to_string())?;
        editor.update(cx, |editor, cx| editor.save_to(destination.clone(), cx))?;
        draw(cx);
        assert_eq!(
            std::fs::read(&destination_backup).map_err(|e| e.to_string())?,
            original
        );
        assert!(
            changes
                .borrow()
                .iter()
                .any(|(p, dirty)| p == path && *dirty)
        );
        assert!(
            changes
                .borrow()
                .iter()
                .any(|(p, dirty)| p == &destination && !dirty)
        );
        let new_path = path.with_file_name("new.pdf");
        let new_backup = path.with_file_name("new.pdf.bak");
        editor.update(cx, |editor, cx| editor.save_to(new_path.clone(), cx))?;
        assert!(!new_backup.exists());
        cx.update(|_, cx| assert_eq!(editor.read(cx).path(), new_path));
        for file in [&backup, &destination, &destination_backup, &new_path] {
            std::fs::remove_file(file).map_err(|e| e.to_string())?;
        }
        Ok(())
    })
    .unwrap();
}

#[gpui::test]
fn read_only_destination_is_not_replaced(cx: &mut TestAppContext) {
    use std::os::unix::fs::PermissionsExt;

    super::toolbar::with_temporary_pdf(|path| {
        std::fs::copy(fixture(), path).map_err(|error| error.to_string())?;
        let before = std::fs::read(path).map_err(|error| error.to_string())?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o444))
            .map_err(|error| error.to_string())?;
        let (editor, cx) = mount_file(cx, 1., path.to_path_buf());
        editor.update(cx, |editor, _| editor.dirty = true);
        let error = editor
            .update(cx, |editor, cx| editor.save_to_current_path(cx))
            .unwrap_err();
        assert!(error.contains("read-only"), "{error}");
        assert!(cx.update(|_, cx| editor.read(cx).is_dirty()));
        assert_eq!(
            std::fs::read(path).map_err(|error| error.to_string())?,
            before
        );
        assert!(!path.with_file_name("document.pdf.bak").exists());
        Ok(())
    })
    .unwrap();
}

#[gpui::test]
fn pending_gesture_and_image_guard_save_and_can_be_cancelled(cx: &mut TestAppContext) {
    let (editor, cx) = mount(cx, 1.);
    click_control(cx, "editor-tool-Rectangle");
    let position = page_point(&editor, cx, 50., 70.);
    cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
    cx.update(|_, cx| assert!(editor.read(cx).is_dirty()));
    assert!(
        editor
            .update(cx, |editor, cx| editor.save_to_current_path(cx))
            .is_err()
    );
    cx.simulate_keystrokes("escape");
    cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
    draw(cx);
    cx.update(|_, cx| assert!(!editor.read(cx).is_dirty()));

    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        2,
        2,
        image::Rgba([0, 255, 0, 255]),
    ))
    .write_to(&mut png, image::ImageFormat::Png)
    .unwrap();
    editor.update(cx, |editor, cx| {
        editor.image_bytes = Some(png.into_inner());
        editor.tool = Tool::Image;
        cx.notify();
    });
    cx.update(|_, cx| assert!(editor.read(cx).is_dirty()));
    assert!(
        editor
            .update(cx, |editor, cx| editor.save_to_current_path(cx))
            .is_err()
    );
    drag(&editor, cx, (50., 70.), (90., 110.));
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        assert!(editor.image_bytes.is_none());
        assert!(matches!(
            editor.annotations.last(),
            Some(Annotation::Image { .. })
        ));
        assert!(editor.is_dirty());
    });
    super::toolbar::with_temporary_pdf(|path| {
        editor.update(cx, |editor, cx| editor.save_to(path.to_path_buf(), cx))?;
        cx.update(|_, cx| assert!(!editor.read(cx).is_dirty()));
        Ok(())
    })
    .unwrap();
}

#[test]
fn history_limits_bound_snapshots_and_discard_oldest() {
    let snapshot = |n| History::Document {
        bytes: vec![0; n],
        annotations: Vec::new(),
        page: 0,
    };
    let mut undo = vec![snapshot(4), snapshot(5), snapshot(6)];
    let mut redo = Vec::new();
    super::trim_history(&mut undo, &mut redo, 2, 20);
    assert_eq!(undo.len(), 2);
    assert_eq!(undo[0].allocated_bytes(), 5);
    redo.push(snapshot(4));
    super::trim_history(&mut undo, &mut redo, 50, 10);
    assert_eq!(undo.len(), 1);
    assert_eq!(undo[0].allocated_bytes(), 6);
    assert_eq!(redo.len(), 1);
    redo.push(snapshot(11));
    super::trim_history(&mut undo, &mut redo, 50, 10);
    assert!(redo.is_empty());
    undo = (0..super::HISTORY_LIMIT + 3).map(snapshot).collect();
    super::trim_history(
        &mut undo,
        &mut redo,
        super::HISTORY_LIMIT,
        super::HISTORY_BYTES_LIMIT,
    );
    assert_eq!(undo.len(), super::HISTORY_LIMIT);
    assert_eq!(undo[0].allocated_bytes(), 3);
}

#[gpui::test]
fn history_limit_preserves_latest_undo_and_redo(cx: &mut TestAppContext) {
    let (editor, cx) = mount(cx, 1.);
    editor.update(cx, |editor, _| {
        for index in 0..super::HISTORY_LIMIT + 3 {
            editor.checkpoint();
            editor.annotations.push(Annotation::Whiteout {
                page: 0,
                rect: PdfRect::new(index as f32, 0., 1., 1.),
                color: Color::WHITE,
            });
        }
        assert_eq!(editor.undo.len(), super::HISTORY_LIMIT);
        assert!(editor.history_warning.is_some());
        for _ in 0..super::HISTORY_LIMIT + 1 {
            editor.undo();
        }
        assert_eq!(editor.annotations.len(), 3);
        assert_eq!(editor.redo.len(), super::HISTORY_LIMIT);
        for _ in 0..super::HISTORY_LIMIT {
            editor.redo();
        }
        assert_eq!(editor.annotations.len(), super::HISTORY_LIMIT + 3);
    });
}

fn sweep_span(
    editor: &Entity<EditorView>,
    cx: &mut VisualTestContext,
    path: &std::path::Path,
    index: usize,
    output: &std::path::Path,
) -> Result<(), String> {
    cx.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            *editor = EditorView::new(editor.app.clone(), path.to_path_buf(), false, window, cx);
            cx.notify();
        });
    });
    draw(cx);
    let span = cx.update(|_, cx| {
        let editor = editor.read(cx);
        let document = editor
            .document
            .as_ref()
            .ok_or_else(|| editor.error.clone().unwrap_or_else(|| "No document".into()))?;
        document
            .text_spans(0)
            .map_err(|error| error.to_string())?
            .get(index)
            .cloned()
            .ok_or_else(|| format!("No span {index} on page 1"))
    })?;
    if span.rect.w <= 0. || span.rect.h <= 0. {
        return Err(format!("Unclickable span {index}: {:?}", span.rect));
    }
    let chars: String = span
        .text
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .take(2)
        .collect();
    let mut replacement: String = chars.chars().rev().collect();
    if replacement.is_empty() {
        replacement = "A".into();
    }
    if replacement == span.text {
        replacement.push(replacement.chars().next().unwrap());
    }
    let position = page_point(
        editor,
        cx,
        span.rect.x + span.rect.w / 2.,
        span.rect.y + span.rect.h / 2.,
    );
    click_at(cx, position);
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        let edit = editor
            .text_edit
            .as_ref()
            .ok_or_else(|| format!("Click did not open span {index}: {:?}", editor.error))?;
        let clicked = edit
            .span
            .as_ref()
            .ok_or("Click did not open original text")?;
        if clicked.id != span.id {
            return Err(format!(
                "Click targeted {:?} instead of {:?}",
                clicked.id, span.id
            ));
        }
        Ok(())
    })?;
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input(&replacement);
    cx.update(|_, cx| {
        let edit = editor
            .read(cx)
            .text_edit
            .as_ref()
            .ok_or("Text editor closed unexpectedly")?;
        if edit.input.read(cx).value() != replacement {
            return Err(format!("Input did not receive {replacement:?}"));
        }
        Ok(())
    })?;
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        if editor.text_edit.is_some() {
            return Err(format!(
                "Commit failed: {}",
                editor.error.as_deref().unwrap_or("editor remains open")
            ));
        }
        Ok(())
    })?;
    let before_save = cx.update(|_, cx| {
        let document = editor.read(cx).document.as_ref().unwrap();
        let page_text = document.page_text(0).map_err(|error| error.to_string())?;
        let spans = document.text_spans(0).map_err(|error| error.to_string())?;
        if !page_text.contains(&replacement) {
            return Err(format!("In-memory page text missing {replacement:?}"));
        }
        if !spans
            .iter()
            .any(|edited| edited.text == replacement && edited.font.resource == span.font.resource)
        {
            return Err(format!(
                "In-memory span missing {replacement:?} on {}",
                span.font.resource
            ));
        }
        Ok(())
    });
    cx.simulate_keystrokes("cmd-shift-s");
    if !cx.did_prompt_for_new_path() {
        return Err("Save As did not open the path dialog".into());
    }
    let output_path = output.to_path_buf();
    cx.simulate_new_path_selection(move |_| Some(output_path));
    draw(cx);
    cx.update(|_, cx| {
        let editor = editor.read(cx);
        if editor.path != output || editor.dirty {
            return Err(format!("Save As failed: {:?}", editor.error));
        }
        Ok(())
    })?;
    let reopened = PdfDocument::open(output).map_err(|error| format!("Reopen failed: {error}"))?;
    let page_text = reopened.page_text(0).map_err(|error| error.to_string())?;
    if !page_text.contains(&replacement) {
        return Err(format!(
            "Saved page text missing {replacement:?} (resource {}); before Save As: {before_save:?}",
            span.font.resource,
        ));
    }
    let spans = reopened.text_spans(0).map_err(|error| error.to_string())?;
    if !spans
        .iter()
        .any(|edited| edited.text == replacement && edited.font.resource == span.font.resource)
    {
        let resources: Vec<_> = spans
            .iter()
            .filter(|s| s.text == replacement)
            .map(|s| s.font.resource.as_str())
            .collect();
        return Err(format!(
            "Saved span {replacement:?} uses {resources:?}, expected {}; before Save As: {before_save:?}",
            span.font.resource,
        ));
    }
    before_save
}

pub(crate) fn run_ui_sweep(cx: &mut TestAppContext, root: &std::path::Path) {
    let output = root.join("target/tmp/ui-sweep");
    std::fs::create_dir_all(&output).unwrap();
    let mut files = Vec::new();
    for group in ["fonts", "realworld"] {
        let mut entries: Vec<_> = std::fs::read_dir(root.join("fixtures").join(group))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
            })
            .collect();
        entries.sort();
        files.extend(entries.into_iter().map(|path| (group, path)));
    }

    #[gpui::test]
    #[ignore = "Corpus sweep reports known editor and engine failures; run explicitly"]
    fn realworld_and_fonts_ui_sweep(cx: &mut TestAppContext) {
        run_ui_sweep(cx, &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    }
    assert!(!files.is_empty(), "No sweep fixtures found");
    let (editor, cx) = mount_file(cx, 1., files[0].1.clone());
    let mut failures = Vec::new();
    for (group, path) in files {
        let name = path.file_name().unwrap().to_string_lossy();
        let dest = output.join(name.as_ref());
        for index in 0..3 {
            match sweep_span(&editor, cx, &path, index, &dest) {
                Ok(()) => println!("SWEEP\t{group}/{name}\t{index}\tPASS"),
                Err(error) => {
                    let error = error.replace(['\n', '\t'], " ");
                    println!("SWEEP\t{group}/{name}\t{index}\tFAIL\t{error}");
                    failures.push(format!("{group}/{name} span {index}: {error}"));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
