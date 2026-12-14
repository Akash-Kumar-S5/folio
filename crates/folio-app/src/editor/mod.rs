//! PDF editing workspace.
mod canvas;
mod overlay;
mod preview;
mod search;
mod sidebar;
mod signature;
mod state;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod session_tests;
mod toolbar;

use crate::app::FolioApp;
use folio_core::textedit::{EditOptions, EditOutcome, Paragraph, SpanId, TextSpan};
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
pub use search::{SearchHighlight, SpanReplacement, SpanReplacementResult};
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
    initial_text: String,
    span: Option<TextSpan>,
    paragraph: Option<ParagraphEdit>,
    fit_width: bool,
    preview: Option<Result<EditOutcome, String>>,
    preview_mode: bool,
    preview_zoom: f32,
    preview_image: Option<preview::PreviewImage>,
    preview_task: Option<gpui::Task<()>>,
    _subscription: Option<Subscription>,
}

struct ParagraphEdit {
    paragraph: Paragraph,
    input: Entity<TextareaState>,
}

struct HoveredSpan {
    span: TextSpan,
    read_only_reason: Option<String>,
}

fn span_read_only_reason(document: &PdfDocument, id: &SpanId) -> Result<Option<String>, String> {
    document
        .span_read_only_reason(id)
        .map_err(|error| error.to_string())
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

const HISTORY_LIMIT: usize = 50;
const HISTORY_BYTES_LIMIT: usize = 200 * 1024 * 1024;

impl History {
    fn allocated_bytes(&self) -> usize {
        let (bytes, annotations) = match self {
            Self::Annotations(annotations) => (0, annotations),
            Self::Document {
                bytes, annotations, ..
            } => (bytes.capacity(), annotations),
        };
        annotations.iter().fold(
            bytes.saturating_add(
                annotations
                    .capacity()
                    .saturating_mul(std::mem::size_of::<Annotation>()),
            ),
            |total, annotation| {
                let extra = match annotation {
                    Annotation::Text { text, .. } => text.capacity(),
                    Annotation::Image { bytes, .. } => bytes.capacity(),
                    Annotation::FormField { name, value, .. } => {
                        name.capacity().saturating_add(value.capacity())
                    }
                    Annotation::Ink { strokes, .. } => strokes.iter().fold(
                        strokes
                            .capacity()
                            .saturating_mul(std::mem::size_of::<Vec<(f32, f32)>>()),
                        |sum, stroke| {
                            sum.saturating_add(
                                stroke
                                    .capacity()
                                    .saturating_mul(std::mem::size_of::<(f32, f32)>()),
                            )
                        },
                    ),
                    _ => 0,
                };
                total.saturating_add(extra)
            },
        )
    }
}

fn trim_history(
    undo: &mut Vec<History>,
    redo: &mut Vec<History>,
    entries: usize,
    bytes: usize,
) -> bool {
    let mut trimmed = false;
    while undo.len() + redo.len() > entries
        || undo.iter().chain(redo.iter()).fold(0usize, |total, entry| {
            total.saturating_add(entry.allocated_bytes())
        }) > bytes
    {
        if !undo.is_empty() {
            undo.remove(0);
            trimmed = true;
        } else if !redo.is_empty() {
            redo.remove(0);
            trimmed = true;
        } else {
            break;
        }
    }
    trimmed
}

pub struct EditorView {
    app: WeakEntity<FolioApp>,
    path: PathBuf,
    document: Option<PdfDocument>,
    error: Option<String>,
    annotations: Vec<Annotation>,
    undo: Vec<History>,
    redo: Vec<History>,
    history_warning: Option<String>,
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
    hovered_span: Option<HoveredSpan>,
    search_highlights: Vec<SearchHighlight>,
    active_search_highlight: Option<usize>,
    find_bar: Option<gpui::AnyView>,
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
            || self.gesture.is_some()
            || self.image_bytes.is_some()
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
            history_warning: None,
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
            search_highlights: Vec::new(),
            active_search_highlight: None,
            find_bar: None,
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
        self.record_history(History::Annotations(self.annotations.clone()));
        self.dirty = true;
    }

    fn record_history(&mut self, history: History) {
        self.redo.clear();
        self.undo.push(history);
        self.limit_history();
    }

    fn limit_history(&mut self) {
        if trim_history(
            &mut self.undo,
            &mut self.redo,
            HISTORY_LIMIT,
            HISTORY_BYTES_LIMIT,
        ) {
            self.history_warning =
                Some("Older undo/redo history was removed to limit memory use.".into());
        }
    }

    fn document_history(&self) -> Result<History, String> {
        Ok(History::Document {
            bytes: self.document_bytes()?,
            annotations: self.annotations.clone(),
            page: self.page,
        })
    }

    fn document_bytes(&self) -> Result<Vec<u8>, String> {
        let doc = self.document.as_ref().ok_or("No document open")?;
        toolbar::with_temporary_pdf(|path| {
            doc.save(path).map_err(|e| e.to_string())?;
            std::fs::read(path).map_err(|e| e.to_string())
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
        self.limit_history();
        self.selected = None;
        self.hovered_span = None;
        self.search_highlights.clear();
        self.active_search_highlight = None;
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
            if self.image_bytes.take().is_some() && self.tool == Tool::Image {
                self.tool = Tool::Select;
            }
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
                    edit.span.as_ref().unwrap(),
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
            .children(self.find_bar.clone())
            .child(properties)
            .when_some(self.error.clone(), |el, error| {
                el.child(
                    div()
                        .px_4()
                        .py_2()
                        .bg(crate::theme::danger_soft())
                        .text_color(crate::theme::danger())
                        .child(error),
                )
            })
            .when_some(self.history_warning.clone(), |el, warning| {
                el.child(
                    div()
                        .px_4()
                        .py_2()
                        .bg(crate::theme::surface_alt())
                        .child(warning),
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
            .when_some(preview, |el, (preview, paragraph, fit_width, span)| {
                let (message, failed) = match (preview, paragraph) {
                    (_, true) => ("Paragraph · Cmd+Enter to apply".into(), false),
                    (Some(Ok(_)), false) => ("Preview".into(), false),
                    (Some(Err(error)), false) => (format!("Preview unavailable: {error}"), true),
                    (None, false) => ("Editing original text".into(), false),
                };
                let badge = match preview {
                    Some(Err(_)) => format!(
                        "Font: {} {}pt — preview unavailable",
                        span.font.base_font, span.size
                    ),
                    _ => {
                        overlay::font_badge(span, preview.and_then(|preview| preview.as_ref().ok()))
                    }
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
                        .child(
                            div()
                                .debug_selector(|| "editor-font-badge".into())
                                .child(badge),
                        )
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
