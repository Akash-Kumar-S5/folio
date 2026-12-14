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
    click_at(cx, position);
    cx.update(|_, cx| {
        let edit = editor.read(cx).text_edit.as_ref().expect("span editor");
        assert_eq!(
            edit.input.read(cx).value(),
            edit.span.as_ref().unwrap().text
        );
        let line_height = edit.input.read(cx).line_height().unwrap();
        assert!(
            (f32::from(line_height) - span.rect.h * zoom).abs() < 1.,
            "line height {line_height:?} at zoom {zoom}"
        );
    });
    let bounds = cx.debug_bounds("editor-text-input").unwrap();
    let expected = page_point(&editor, cx, span.rect.x, span.rect.y);
    assert!((f32::from(bounds.left() - expected.x)).abs() < 1.);
    assert!((f32::from(bounds.top() - expected.y)).abs() < 1.);
    cx.simulate_keystrokes("escape");
    draw(cx);
    cx.update(|_, cx| assert!(editor.read(cx).text_edit.is_none()));

    click_at(cx, position);
    cx.simulate_keystrokes("cmd-a");
    let replacement = "Georgia serif line for editing.";
    cx.simulate_input(replacement);
    cx.update(|_, cx| {
        let edit = editor.read(cx).text_edit.as_ref().expect("span editor");
        assert_eq!(edit.input.read(cx).value(), replacement);
        assert_eq!(
            edit.preview.as_ref().unwrap().as_deref(),
            Ok("Original font")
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
                .text_spans(0)
                .unwrap()
                .iter()
                .any(|s| s.text == span.text && s.font.resource == "TT2")
        );
    });
    cx.simulate_keystrokes("cmd-shift-z");
    draw(cx);
    super::toolbar::with_temporary_pdf(|path| {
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
        Ok(())
    })
    .unwrap();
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

#[gpui::test]
#[ignore = "Corpus sweep reports known editor and engine failures; run explicitly"]
fn realworld_and_fonts_ui_sweep(cx: &mut TestAppContext) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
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
