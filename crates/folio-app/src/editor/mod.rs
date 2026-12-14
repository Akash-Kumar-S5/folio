//! PDF editing workspace.
mod canvas;
mod overlay;
mod sidebar;
mod signature;
mod state;
#[cfg(test)]
mod tests;
mod toolbar;

use crate::app::FolioApp;
use folio_core::textedit::{EditOptions, Paragraph, TextSpan};
use folio_core::{Annotation, Color, PdfDocument, PdfRect};
use gpui::{
    Context, Entity, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Render, ScrollHandle, Styled, Subscription, WeakEntity, Window, div, prelude::FluentBuilder,
    px,
};
use gpui_component::{
    checkbox::Checkbox,
    input::{InputState, TextareaState},
};
use state::Tool;
use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
};

struct TextEdit {
    page: usize,
    rect: PdfRect,
    font_size: f32,
    input: Entity<InputState>,
    span: Option<TextSpan>,
    paragraph: Option<ParagraphEdit>,
    fit_width: bool,
    preview: Option<Result<String, String>>,
    _subscription: Option<Subscription>,
}

struct ParagraphEdit {
    paragraph: Paragraph,
    input: Entity<TextareaState>,
}

impl TextEdit {
    fn focus(&self, window: &mut Window, cx: &mut Context<EditorView>) {
        if let Some(paragraph) = &self.paragraph {
            paragraph
                .input
                .update(cx, |input, cx| input.focus(window, cx));
        } else {
            self.input.update(cx, |input, cx| input.focus(window, cx));
        }
    }
}

enum Gesture {
    Create {
        page: usize,
        start: (f32, f32),
        current: (f32, f32),
        points: Vec<(f32, f32)>,
    },
    Transform {
        index: usize,
        start: (f32, f32),
        current: (f32, f32),
        original: PdfRect,
        resize: bool,
    },
}

enum History {
    Annotations(Vec<Annotation>),
    Document {
        bytes: Vec<u8>,
        annotations: Vec<Annotation>,
        page: usize,
    },
}

pub struct EditorView {
    app: WeakEntity<FolioApp>,
    path: PathBuf,
    document: Option<PdfDocument>,
    error: Option<String>,
    annotations: Vec<Annotation>,
    undo: Vec<History>,
    redo: Vec<History>,
    selected: Option<usize>,
    tool: Tool,
    paragraph_mode: bool,
    page: usize,
    zoom: f32,
    dirty: bool,
    color: Color,
    font_size: f32,
    stroke_width: f32,
    cache: HashMap<(usize, u32), std::sync::Arc<gpui::RenderImage>>,
    cached_scales: VecDeque<u32>,
    page_origins: HashMap<usize, std::rc::Rc<std::cell::Cell<gpui::Bounds<gpui::Pixels>>>>,
    scroll: ScrollHandle,
    sidebar_scroll: ScrollHandle,
    focus: FocusHandle,
    gesture: Option<Gesture>,
    text_edit: Option<TextEdit>,
    hovered_span: Option<TextSpan>,
    edit_badge: Option<String>,
    image_bytes: Option<Vec<u8>>,
    signature: Option<signature::SignatureDialog>,
    pending_signature: Option<signature::Signature>,
}

impl EditorView {
    /// Includes unfinished interactions so close prompts cannot discard them silently.
    pub fn is_dirty(&self) -> bool {
        self.dirty
            || self.text_edit.is_some()
            || self.signature.is_some()
            || self.pending_signature.is_some()
    }

    /// The current save destination. Observe this entity for path or dirty-state changes.
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    pub fn new(
        app: WeakEntity<FolioApp>,
        path: PathBuf,
        sign_mode: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (document, error) = match PdfDocument::open(&path) {
            Ok(doc) => (Some(doc), None),
            Err(error) => (None, Some(format!("Could not open PDF: {error}"))),
        };
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut view = Self {
            app,
            path,
            document,
            error,
            annotations: Vec::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            selected: None,
            tool: if sign_mode {
                Tool::Sign
            } else {
                Tool::EditText
            },
            paragraph_mode: false,
            page: 0,
            zoom: 1.0,
            dirty: false,
            color: Color::BLUE,
            font_size: 16.0,
            stroke_width: 2.0,
            cache: HashMap::new(),
            cached_scales: VecDeque::new(),
            page_origins: HashMap::new(),
            scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            focus,
            gesture: None,
            text_edit: None,
            hovered_span: None,
            edit_badge: None,
            image_bytes: None,
            signature: None,
            pending_signature: None,
        };
        if sign_mode && view.document.is_some() {
            view.open_signature(window, cx);
        }
        view
    }

    fn checkpoint(&mut self) {
        self.undo
            .push(History::Annotations(self.annotations.clone()));
        self.redo.clear();
        self.dirty = true;
    }

    fn document_history(&self) -> Result<History, String> {
        let doc = self.document.as_ref().ok_or("No document open")?;
        let bytes = toolbar::with_temporary_pdf(|path| {
            doc.save(path).map_err(|e| e.to_string())?;
            std::fs::read(path).map_err(|e| e.to_string())
        })?;
        Ok(History::Document {
            bytes,
            annotations: self.annotations.clone(),
            page: self.page,
        })
    }

    fn undo(&mut self) {
        self.swap_history(false);
    }

    fn redo(&mut self) {
        self.swap_history(true);
    }

    fn swap_history(&mut self, redo: bool) {
        let target = if redo {
            self.redo.pop()
        } else {
            self.undo.pop()
        };
        let Some(target) = target else { return };
        let inverse = match &target {
            History::Annotations(_) => Ok(History::Annotations(self.annotations.clone())),
            History::Document { .. } => self.document_history(),
        };
        let inverse = match inverse {
            Ok(value) => value,
            Err(error) => {
                if redo {
                    self.redo.push(target);
                } else {
                    self.undo.push(target);
                }
                self.error = Some(format!("Could not restore edit history: {error}"));
                return;
            }
        };
        match target {
            History::Annotations(previous) => self.annotations = previous,
            History::Document {
                bytes,
                annotations,
                page,
            } => match PdfDocument::open_bytes(&bytes) {
                Ok(document) => {
                    self.document = Some(document);
                    self.annotations = annotations;
                    self.page = page;
                    self.cache.clear();
                    self.cached_scales.clear();
                    self.scroll.scroll_to_item(page);
                }
                Err(error) => {
                    let target = History::Document {
                        bytes,
                        annotations,
                        page,
                    };
                    if redo {
                        self.redo.push(target);
                    } else {
                        self.undo.push(target);
                    }
                    self.error = Some(format!("Could not restore edit history: {error}"));
                    return;
                }
            },
        }
        if redo {
            self.undo.push(inverse);
        } else {
            self.redo.push(inverse);
        }
        self.selected = None;
        self.hovered_span = None;
        self.edit_badge = None;
        self.dirty = true;
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let m = event.keystroke.modifiers;
        if m.platform && key.eq_ignore_ascii_case("s") {
            if m.shift {
                self.save_as(window, cx);
            } else {
                let _ = self.save_to_current_path(cx);
            }
        } else if self.text_edit.is_none()
            && self.signature.is_none()
            && m.platform
            && key.eq_ignore_ascii_case("z")
        {
            if m.shift {
                self.redo();
            } else {
                self.undo();
            }
        } else if m.platform && (key == "=" || key == "+") {
            self.zoom = (self.zoom + 0.1).min(3.0);
        } else if m.platform && key == "-" {
            self.zoom = (self.zoom - 0.1).max(0.25);
        } else if self.text_edit.is_none() && (key == "backspace" || key == "delete") {
            if let Some(index) = self.selected.take() {
                self.checkpoint();
                self.annotations.remove(index);
            }
        } else if key == "escape" && self.signature.is_some() {
            self.signature = None;
            self.focus.focus(window, cx);
        } else if key == "escape" {
            self.selected = None;
            self.gesture = None;
        } else {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = crate::app::document_title(&self.path, self.is_dirty());
        if window.window_title() != title {
            window.set_window_title(&title);
        }
        let toolbar = self.toolbar(cx);
        let sidebar = self.sidebar(cx);
        let canvas = self.canvas(window, cx);
        let properties = self.properties(cx);
        let editor = self.text_editor(cx);
        let signature = self.signature_dialog(cx);
        let preview = self
            .text_edit
            .as_ref()
            .filter(|edit| edit.span.is_some())
            .map(|edit| {
                (
                    edit.preview.as_ref(),
                    edit.paragraph.is_some(),
                    edit.fit_width,
                )
            });
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this
                    .text_edit
                    .as_ref()
                    .is_some_and(|edit| edit.span.is_some())
                {
                    if event.keystroke.key == "escape" {
                        this.text_edit = None;
                        this.error = None;
                        this.focus.focus(window, cx);
                        cx.stop_propagation();
                        cx.notify();
                    } else if event.keystroke.key == "enter" {
                        if this
                            .text_edit
                            .as_ref()
                            .is_some_and(|edit| edit.paragraph.is_some())
                        {
                            if event.keystroke.modifiers.platform {
                                this.commit_paragraph(window, cx);
                                cx.stop_propagation();
                            }
                        } else {
                            this.commit_text_span(window, cx);
                            cx.stop_propagation();
                        }
                    }
                }
            }))
            .on_key_down(cx.listener(Self::on_key_down))
            .child(toolbar)
            .child(properties)
            .when_some(self.error.clone(), |el, error| {
                el.child(
                    div()
                        .px_4()
                        .py_2()
                        .bg(gpui::rgb(0xffe9e7))
                        .text_color(crate::theme::danger())
                        .child(error),
                )
            })
            .when_some(editor, |el, editor| el.child(editor))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .flex()
                    .child(sidebar)
                    .child(canvas),
            )
            .when_some(preview, |el, (preview, paragraph, fit_width)| {
                let (message, failed) = match (preview, paragraph) {
                    (_, true) => ("Paragraph · Cmd+Enter to apply".into(), false),
                    (Some(Ok(message)), false) => (format!("Preview: {message}"), false),
                    (Some(Err(error)), false) => (format!("Preview unavailable: {error}"), true),
                    (None, false) => ("Editing original text".into(), false),
                };
                el.child(
                    div()
                        .absolute()
                        .right(px(24.))
                        .bottom(px(16.))
                        .px_3()
                        .py_1()
                        .text_sm()
                        .bg(crate::theme::surface_alt())
                        .when(failed, |el| el.text_color(crate::theme::danger()))
                        .child(message)
                        .when(!paragraph, |el| {
                            el.child(
                                div()
                                    .debug_selector(|| "editor-fit-width".to_string())
                                    .child(
                                        Checkbox::new("fit-width")
                                            .label("Fit to width")
                                            .checked(fit_width)
                                            .on_click(cx.listener(
                                                |this, checked: &bool, window, cx| {
                                                    if let Some(edit) = this.text_edit.as_mut() {
                                                        edit.fit_width = *checked;
                                                        this.refresh_span_preview(cx);
                                                        cx.on_next_frame(
                                                            window,
                                                            |this, window, cx| {
                                                                if let Some(edit) = &this.text_edit
                                                                {
                                                                    edit.focus(window, cx);
                                                                }
                                                            },
                                                        );
                                                    }
                                                },
                                            )),
                                    ),
                            )
                        }),
                )
            })
            .when_some(self.edit_badge.clone(), |el, badge| {
                el.child(
                    div()
                        .absolute()
                        .right(px(24.))
                        .bottom(px(16.))
                        .px_3()
                        .py_1()
                        .text_sm()
                        .bg(crate::theme::surface_alt())
                        .child(badge),
                )
            })
            .when_some(signature, |el, signature| el.child(signature))
    }
}
