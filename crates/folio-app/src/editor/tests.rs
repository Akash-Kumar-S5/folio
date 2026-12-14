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
    });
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
