use super::{EditorView, Gesture, HoveredSpan, ParagraphEdit, TextEdit, Tool, state};
use crate::theme;
use folio_core::{Annotation, Color, FieldKind, FontFamily, PdfRect};
use gpui::{
    AppContext, Bounds, Context, Image, ImageFormat, InteractiveElement, IntoElement,
    ParentElement, PathBuilder, Pixels, Point, Styled, Window, div, fill, img, point,
    prelude::FluentBuilder, px, quad, rgba, size,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{InputEvent, InputState, TextareaState},
};

fn outcome_label(outcome: &folio_core::textedit::EditOutcome) -> String {
    if outcome.font_preserved {
        "Original font".into()
    } else {
        format!(
            "Substituted: {} for {}",
            outcome.substitute_font.as_deref().unwrap_or("unknown font"),
            outcome.substituted_chars.iter().collect::<String>()
        )
    }
}

pub(super) fn font_badge(
    span: &folio_core::textedit::TextSpan,
    outcome: Option<&folio_core::textedit::EditOutcome>,
) -> String {
    let status = match outcome {
        Some(outcome) if !outcome.font_preserved => format!(
            "substituted with {}",
            outcome.substitute_font.as_deref().unwrap_or("unknown font")
        ),
        _ => "original".into(),
    };
    format!("Font: {} {}pt — {status}", span.font.base_font, span.size)
}

#[cfg(test)]
mod preview_tests {
    use super::*;

    #[test]
    fn reports_substitute_font_and_characters() {
        let outcome = folio_core::textedit::EditOutcome {
            font_preserved: false,
            resubset: false,
            substituted_chars: vec!['€', '—'],
            substitute_font: Some("Helvetica".into()),
        };
        assert_eq!(outcome_label(&outcome), "Substituted: Helvetica for €—");
    }
}

pub(super) fn color(c: Color) -> gpui::Rgba {
    rgba(((c.r as u32) << 24) | ((c.g as u32) << 16) | ((c.b as u32) << 8) | c.a as u32)
}

fn screen_rect(origin: Point<Pixels>, zoom: f32, rect: PdfRect) -> Bounds<Pixels> {
    Bounds::new(
        point(origin.x + px(rect.x * zoom), origin.y + px(rect.y * zoom)),
        size(px(rect.w * zoom), px(rect.h * zoom)),
    )
}

fn stroke(
    points: &[(f32, f32)],
    origin: Point<Pixels>,
    zoom: f32,
    width: f32,
    c: Color,
    window: &mut Window,
) {
    if points.len() < 2 {
        return;
    }
    let mut path = PathBuilder::stroke(px((width * zoom).max(0.5)));
    path.move_to(point(
        origin.x + px(points[0].0 * zoom),
        origin.y + px(points[0].1 * zoom),
    ));
    for &(x, y) in &points[1..] {
        path.line_to(point(origin.x + px(x * zoom), origin.y + px(y * zoom)));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color(c));
    }
}

pub(super) fn paint(
    bounds: Bounds<Pixels>,
    zoom: f32,
    annotations: &[Annotation],
    selected: Option<&Annotation>,
    window: &mut Window,
) {
    for annotation in annotations {
        let r = state::bounds(annotation);
        match annotation {
            Annotation::Whiteout { color: c, .. } | Annotation::Highlight { color: c, .. } => {
                window.paint_quad(fill(screen_rect(bounds.origin, zoom, r), color(*c)))
            }
            Annotation::Rect {
                stroke: c, width, ..
            } => window.paint_quad(quad(
                screen_rect(bounds.origin, zoom, r),
                px(0.),
                gpui::transparent_black(),
                px(width * zoom),
                color(*c),
                Default::default(),
            )),
            Annotation::Ellipse {
                stroke: c, width, ..
            } => {
                let center = (r.x + r.w / 2., r.y + r.h / 2.);
                let points = (0..=48)
                    .map(|i| {
                        let t = i as f32 * std::f32::consts::TAU / 48.;
                        (center.0 + r.w / 2. * t.cos(), center.1 + r.h / 2. * t.sin())
                    })
                    .collect::<Vec<_>>();
                stroke(&points, bounds.origin, zoom, *width, *c, window);
            }
            Annotation::Line {
                from,
                to,
                color: c,
                width,
                ..
            } => stroke(&[*from, *to], bounds.origin, zoom, *width, *c, window),
            Annotation::Ink {
                strokes,
                color: c,
                width,
                ..
            } => {
                for points in strokes {
                    stroke(points, bounds.origin, zoom, *width, *c, window);
                }
            }
            Annotation::FormField { .. } => window.paint_quad(quad(
                screen_rect(bounds.origin, zoom, r),
                px(0.),
                gpui::rgba(0x70b0ff30),
                px(1.),
                gpui::rgb(0x2563eb),
                Default::default(),
            )),
            Annotation::Text { .. } | Annotation::Image { .. } => {}
        }
    }
    if let Some(annotation) = selected {
        let r = state::bounds(annotation);
        window.paint_quad(quad(
            screen_rect(bounds.origin, zoom, r),
            px(0.),
            gpui::transparent_black(),
            px(1.),
            theme::selection(),
            Default::default(),
        ));
        let handle = PdfRect::new(
            r.x + r.w - 4. / zoom,
            r.y + r.h - 4. / zoom,
            8. / zoom,
            8. / zoom,
        );
        window.paint_quad(fill(
            screen_rect(bounds.origin, zoom, handle),
            theme::accent(),
        ));
    }
}

pub(super) fn visuals(annotations: &[Annotation], zoom: f32) -> Vec<gpui::AnyElement> {
    let mut elements = Vec::new();
    for annotation in annotations {
        match annotation {
            Annotation::Text {
                rect,
                text,
                font_size,
                color: c,
                italic,
                ..
            } => {
                elements.push(
                    div()
                        .absolute()
                        .left(px(rect.x * zoom))
                        .top(px(rect.y * zoom))
                        .w(px(rect.w * zoom))
                        .h(px(rect.h * zoom))
                        .overflow_hidden()
                        .text_size(px(font_size * zoom))
                        .text_color(color(*c))
                        .when(*italic, |el| el.italic().font_family("Times New Roman"))
                        .child(text.clone())
                        .into_any_element(),
                );
            }
            Annotation::Image { rect, bytes, .. } => {
                let format = if bytes.starts_with(b"\x89PNG") {
                    ImageFormat::Png
                } else {
                    ImageFormat::Jpeg
                };
                let image = std::sync::Arc::new(Image::from_bytes(format, bytes.clone()));
                elements.push(
                    div()
                        .absolute()
                        .left(px(rect.x * zoom))
                        .top(px(rect.y * zoom))
                        .w(px(rect.w * zoom))
                        .h(px(rect.h * zoom))
                        .child(img(image).size_full())
                        .into_any_element(),
                );
            }
            _ => {}
        }
    }
    elements
}

pub(super) fn local(position: Point<Pixels>, bounds: Bounds<Pixels>, zoom: f32) -> (f32, f32) {
    (
        f32::from(position.x - bounds.origin.x) / zoom,
        f32::from(position.y - bounds.origin.y) / zoom,
    )
}

impl EditorView {
    fn next_field_name(&self) -> Result<String, String> {
        let fields = self
            .document
            .as_ref()
            .ok_or("No document open")?
            .form_fields()
            .map_err(|e| e.to_string())?;
        for n in 1usize.. {
            let name = format!("Field{n}");
            let existing = fields.iter().any(|field| field.name == name)
                || self.annotations.iter().any(|annotation| matches!(annotation, Annotation::FormField { name: field_name, .. } if *field_name == name));
            if !existing {
                return Ok(name);
            }
        }
        unreachable!()
    }

    pub(super) fn preview(&self, page: usize) -> Option<Annotation> {
        let Gesture::Create {
            page: p,
            start,
            current,
            points,
        } = self.gesture.as_ref()?
        else {
            return None;
        };
        if *p != page {
            return None;
        }

        let rect = state::rect_between(*start, *current);
        let color = self.color;
        let width = self.stroke_width;
        match self.tool {
            Tool::Highlight => Some(Annotation::Highlight {
                page,
                rect,
                color: Color::YELLOW,
            }),
            Tool::Rectangle => Some(Annotation::Rect {
                page,
                rect,
                stroke: color,
                fill: None,
                width,
            }),
            Tool::Ellipse => Some(Annotation::Ellipse {
                page,
                rect,
                stroke: color,
                fill: None,
                width,
            }),
            Tool::Line => Some(Annotation::Line {
                page,
                from: *start,
                to: *current,
                color,
                width,
            }),
            Tool::Whiteout => Some(Annotation::Whiteout {
                page,
                rect,
                color: Color::WHITE,
            }),
            Tool::Draw => Some(Annotation::Ink {
                page,
                strokes: vec![points.clone()],
                color,
                width,
            }),
            Tool::Sign => match &self.pending_signature {
                Some(super::signature::Signature::Typed(signature)) => {
                    Some(signature.annotation(page, *start, *current))
                }
                _ => None,
            },
            Tool::TextField | Tool::Checkbox => Some(Annotation::FormField {
                page,
                rect,
                kind: FieldKind::Text,
                name: String::new(),
                value: String::new(),
            }),
            _ => None,
        }
    }

    pub(super) fn page_down(
        &mut self,
        page: usize,
        position: Point<Pixels>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.text_edit.is_some() {
            return;
        }
        self.focus.focus(window, cx);
        self.page = page;
        let at = local(position, bounds, self.zoom);
        if self.tool == Tool::Select {
            self.selected = self
                .annotations
                .iter()
                .enumerate()
                .rev()
                .find(|(_, a)| {
                    let mut rect = state::bounds(a);
                    let margin = 4. / self.zoom;
                    rect.x -= margin;
                    rect.y -= margin;
                    rect.w += 2. * margin;
                    rect.h += 2. * margin;
                    a.page() == page && rect.contains(at.0, at.1)
                })
                .map(|(i, _)| i);
            if let Some(index) = self.selected {
                let rect = state::bounds(&self.annotations[index]);
                let resize = (at.0 - rect.x - rect.w).abs() <= 10. / self.zoom
                    && (at.1 - rect.y - rect.h).abs() <= 10. / self.zoom;
                self.gesture = Some(Gesture::Transform {
                    index,
                    start: at,
                    current: at,
                    original: rect,
                    resize,
                });
            }
        } else if self.tool == Tool::AddText {
            self.begin_text(
                page,
                PdfRect::new(at.0, at.1, 180., self.font_size * 1.5),
                String::new(),
                self.font_size,
                None,
                window,
                cx,
            );
        } else if self.tool == Tool::EditText {
            if self.paragraph_mode {
                self.begin_paragraph_at(page, at, window, cx);
                return;
            }
            match self.document.as_ref().unwrap().span_at(page, at.0, at.1) {
                Ok(Some(span)) => {
                    let reason = self
                        .hovered_span
                        .as_ref()
                        .filter(|hover| hover.span.id == span.id)
                        .map(|hover| hover.read_only_reason.clone())
                        .unwrap_or_else(|| {
                            super::span_read_only_reason(self.document.as_ref().unwrap(), &span.id)
                                .unwrap_or_else(|error| {
                                    Some(format!(
                                        "Could not check whether text is editable: {error}"
                                    ))
                                })
                        });
                    if let Some(reason) = reason {
                        self.hovered_span = Some(HoveredSpan {
                            span,
                            read_only_reason: Some(reason),
                        });
                    } else {
                        self.begin_text(
                            page,
                            span.rect,
                            span.text.clone(),
                            span.size,
                            Some(span),
                            window,
                            cx,
                        );
                    }
                }
                Ok(None) => {}
                Err(e) => self.error = Some(format!("Could not read page text: {e}")),
            }
        } else if self.tool != Tool::Sign || self.pending_signature.is_some() {
            self.gesture = Some(Gesture::Create {
                page,
                start: at,
                current: at,
                points: vec![at],
            });
        }
        cx.notify();
    }

    pub(super) fn begin_text(
        &mut self,
        page: usize,
        rect: PdfRect,
        text: String,
        font_size: f32,
        span: Option<folio_core::textedit::TextSpan>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let preview_mode = span
            .as_ref()
            .is_some_and(|span| super::preview::needs_preview(span, self.zoom, window, cx));
        let subscription = span.as_ref().map(|_| {
            cx.subscribe(&input, |this, source, event: &InputEvent, cx| {
                if !matches!(event, InputEvent::Change) {
                    return;
                }
                let Some(edit) = this.text_edit.as_ref() else {
                    return;
                };
                if edit.input != source {
                    return;
                }
                if edit.span.is_none() {
                    return;
                }
                this.refresh_span_preview(cx);
            })
        });
        input.update(cx, |input, cx| input.focus(window, cx));
        let initial_text = input.read(cx).value().to_string();
        self.text_edit = Some(TextEdit {
            page,
            rect,
            font_size,
            input,
            initial_text,
            span,
            paragraph: None,
            fit_width: false,
            preview: None,
            preview_mode,
            preview_zoom: self.zoom,
            preview_image: None,
            preview_task: None,
            _subscription: subscription,
        });
        cx.on_next_frame(window, |this, window, cx| {
            if let Some(edit) = &this.text_edit {
                edit.focus(window, cx);
            }
        });
        self.hovered_span = None;
        self.edit_badge = None;
    }

    pub(super) fn refresh_span_preview(&mut self, cx: &mut Context<Self>) {
        if self
            .text_edit
            .as_ref()
            .is_some_and(|edit| edit.preview_mode && edit.paragraph.is_none())
        {
            self.schedule_rendered_preview(cx);
            return;
        }
        let Some(edit) = self.text_edit.as_ref() else {
            return;
        };
        let Some(span) = edit.span.as_ref() else {
            return;
        };
        if edit.paragraph.is_some() {
            return;
        }
        let text = edit.input.read(cx).value().to_string();
        let options = super::EditOptions {
            fit_width: edit.fit_width,
        };
        let preview = self
            .document
            .as_ref()
            .expect("text edit requires a document")
            .preview_edit_with(&span.id, &text, options)
            .map_err(|error| error.to_string());
        self.text_edit.as_mut().unwrap().preview = Some(preview);
        cx.notify();
    }

    pub(super) fn begin_paragraph_at(
        &mut self,
        page: usize,
        at: (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(edit) = &self.text_edit {
            if edit.paragraph.is_some() {
                return;
            }
            if edit
                .span
                .as_ref()
                .is_some_and(|_| edit.input.read(cx).value() != edit.initial_text)
            {
                self.error = Some("Finish or cancel the current text edit first".into());
                cx.notify();
                return;
            }
        }
        let paragraphs = match self.document.as_ref().unwrap().paragraphs(page) {
            Ok(paragraphs) => paragraphs,
            Err(error) => {
                self.error = Some(format!("Could not read paragraph: {error}"));
                cx.notify();
                return;
            }
        };
        let Some(paragraph) = paragraphs
            .into_iter()
            .filter(|paragraph| paragraph.rect.contains(at.0, at.1))
            .min_by(|a, b| (a.rect.w * a.rect.h).total_cmp(&(b.rect.w * b.rect.h)))
        else {
            return;
        };
        let Some(span) = paragraph.lines.first().cloned() else {
            return;
        };
        for line in &paragraph.lines {
            match super::span_read_only_reason(self.document.as_ref().unwrap(), &line.id) {
                Ok(None) => {}
                Ok(Some(reason)) => {
                    self.error = Some(reason);
                    cx.notify();
                    return;
                }
                Err(error) => {
                    self.error = Some(format!("Could not check whether text is editable: {error}"));
                    cx.notify();
                    return;
                }
            }
        }
        let textarea = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(paragraph.lines.len().max(2))
                .default_value(paragraph.text.clone())
        });
        self.begin_text(
            page,
            paragraph.rect,
            span.text.clone(),
            span.size,
            Some(span),
            window,
            cx,
        );
        self.text_edit.as_mut().unwrap().paragraph = Some(ParagraphEdit {
            paragraph,
            input: textarea,
        });
        self.text_edit.as_ref().unwrap().focus(window, cx);
        self.error = None;
        cx.notify();
    }

    pub(super) fn text_editor(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let edit = self.text_edit.as_ref()?;
        if edit.span.is_some() {
            return None;
        }
        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_3()
                .py_2()
                .bg(theme::surface())
                .child(
                    div()
                        .flex_1()
                        .child(format!("Editing text on page {}", edit.page + 1)),
                )
                .child(
                    Button::new("apply-text")
                        .label("Place text")
                        .debug_selector(|| "editor-place-text".to_string())
                        .primary()
                        .on_click(cx.listener(|this, _, window, cx| {
                            if let Some(edit) = this.text_edit.take() {
                                let text = edit.input.read(cx).value().to_string();
                                this.checkpoint();
                                this.annotations.push(Annotation::Text {
                                    page: edit.page,
                                    rect: edit.rect,
                                    text,
                                    font_size: edit.font_size,
                                    color: this.color,
                                    font: FontFamily::Helvetica,
                                    bold: false,
                                    italic: false,
                                });
                                this.selected = Some(this.annotations.len() - 1);
                                this.tool = Tool::Select;
                                this.focus.focus(window, cx);
                                cx.notify();
                            }
                        })),
                )
                .child(
                    Button::new("cancel-text")
                        .label("Cancel")
                        .ghost()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.text_edit = None;
                            this.focus.focus(window, cx);
                            cx.notify();
                        })),
                )
                .into_any_element(),
        )
    }

    pub(super) fn page_move(
        &mut self,
        page: usize,
        position: Point<Pixels>,
        bounds: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if self.tool == Tool::EditText && self.text_edit.is_none() {
            let at = local(position, bounds, self.zoom);
            match self.document.as_ref().unwrap().span_at(page, at.0, at.1) {
                Ok(span) => {
                    let old = self.hovered_span.as_ref().map(|hover| &hover.span.id);
                    let new = span.as_ref().map(|s| &s.id);
                    if old != new {
                        self.hovered_span = span.map(|span| {
                            let read_only_reason = super::span_read_only_reason(
                                self.document.as_ref().unwrap(),
                                &span.id,
                            )
                            .unwrap_or_else(|error| {
                                Some(format!("Could not check whether text is editable: {error}"))
                            });
                            HoveredSpan {
                                span,
                                read_only_reason,
                            }
                        });
                        cx.notify();
                    }
                }
                Err(error) => {
                    let message = format!("Could not read page text: {error}");
                    if self.error.as_deref() != Some(&message) {
                        self.error = Some(message);
                        cx.notify();
                    }
                }
            }
            return;
        }
        if self.gesture.is_none() {
            return;
        }
        let at = local(position, bounds, self.zoom);
        if let Some(Gesture::Create {
            page: p,
            current,
            points,
            ..
        }) = &mut self.gesture
        {
            if *p == page {
                *current = at;
                if self.tool == Tool::Draw {
                    points.push(at);
                }
            }
        } else if let Some(Gesture::Transform { current, .. }) = &mut self.gesture {
            *current = at;
        }
        cx.notify();
    }

    pub(super) fn commit_text_span(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.text_edit.as_ref() else {
            return;
        };
        let Some(span) = edit.span.as_ref() else {
            return;
        };
        let text = edit.input.read(cx).value().to_string();
        if text == edit.initial_text {
            self.text_edit = None;
            self.focus.focus(window, cx);
            cx.notify();
            return;
        }
        let id = span.id.clone();
        let badge_span = span.clone();
        let options = super::EditOptions {
            fit_width: edit.fit_width,
        };
        let document = self
            .document
            .as_ref()
            .expect("text edit requires a document");
        if let Err(error) = document.preview_edit_with(&id, &text, options) {
            self.error = Some(format!("Could not preview text edit: {error}"));
            cx.notify();
            return;
        }
        let previous = match self.document_history() {
            Ok(history) => history,
            Err(error) => {
                self.error = Some(format!("Could not record text history: {error}"));
                cx.notify();
                return;
            }
        };
        match self
            .document
            .as_mut()
            .unwrap()
            .edit_span_with(&id, &text, options)
        {
            Ok(outcome) => {
                self.record_history(previous);
                self.cache.clear();
                self.cached_scales.clear();
                self.search_highlights.clear();
                self.active_search_highlight = None;
                self.dirty = true;
                self.error = None;
                self.edit_badge = Some(font_badge(&badge_span, Some(&outcome)));
                self.text_edit = None;
                self.focus.focus(window, cx);
            }
            Err(error) => self.error = Some(format!("Could not edit text: {error}")),
        }
        cx.notify();
    }

    pub(super) fn commit_paragraph(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self
            .text_edit
            .as_ref()
            .and_then(|edit| edit.paragraph.as_ref())
        else {
            return;
        };
        let text = edit.input.read(cx).value().to_string();
        if text == edit.paragraph.text {
            self.text_edit = None;
            self.focus.focus(window, cx);
            cx.notify();
            return;
        }
        if text.contains(['\n', '\r']) {
            self.error = Some("The PDF engine cannot yet preserve explicit paragraph line breaks. Remove them before applying, or cancel the edit.".into());
            cx.notify();
            return;
        }
        let id = edit.paragraph.id.clone();
        let previous = match self.document_history() {
            Ok(history) => history,
            Err(error) => {
                self.error = Some(format!("Could not record text history: {error}"));
                cx.notify();
                return;
            }
        };
        match self.document.as_mut().unwrap().edit_paragraph(&id, &text) {
            Ok(outcome) => {
                self.record_history(previous);
                self.cache.clear();
                self.cached_scales.clear();
                self.search_highlights.clear();
                self.active_search_highlight = None;
                self.dirty = true;
                self.error = None;
                self.edit_badge = if outcome.font_preserved() {
                    Some("Original font".into())
                } else {
                    Some(
                        outcome
                            .line_outcomes
                            .iter()
                            .filter(|item| !item.font_preserved)
                            .map(outcome_label)
                            .collect::<Vec<_>>()
                            .join("; "),
                    )
                };
                self.text_edit = None;
                self.focus.focus(window, cx);
            }
            Err(error) => self.error = Some(format!("Could not edit paragraph: {error}")),
        }
        cx.notify();
    }

    pub(super) fn page_up(
        &mut self,
        page: usize,
        position: Point<Pixels>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(edit) = &self.text_edit {
            edit.focus(window, cx);
            return;
        }
        let at = local(position, bounds, self.zoom);
        let Some(gesture) = self.gesture.take() else {
            return;
        };
        match gesture {
            Gesture::Transform {
                index,
                start,
                original,
                resize,
                ..
            } => {
                let dx = at.0 - start.0;
                let dy = at.1 - start.1;
                if dx.abs() + dy.abs() > 0.1 {
                    self.checkpoint();
                    let next = if resize {
                        PdfRect::new(
                            original.x,
                            original.y,
                            (original.w + dx).max(4.),
                            (original.h + dy).max(4.),
                        )
                    } else {
                        PdfRect::new(original.x + dx, original.y + dy, original.w, original.h)
                    };
                    state::set_bounds(&mut self.annotations[index], next);
                }
            }
            Gesture::Create {
                page: p,
                start,
                mut points,
                ..
            } if p == page => {
                let mut rect = state::rect_between(start, at);
                if rect.w < 2. {
                    rect.w = 2.;
                }
                if rect.h < 2. {
                    rect.h = 2.;
                }
                let color = self.color;
                let width = self.stroke_width;
                let a = match self.tool {
                    Tool::Highlight => Some(Annotation::Highlight {
                        page,
                        rect,
                        color: Color { a: 110, ..color },
                    }),
                    Tool::Rectangle => Some(Annotation::Rect {
                        page,
                        rect,
                        stroke: color,
                        fill: None,
                        width,
                    }),
                    Tool::Ellipse => Some(Annotation::Ellipse {
                        page,
                        rect,
                        stroke: color,
                        fill: None,
                        width,
                    }),
                    Tool::Line => Some(Annotation::Line {
                        page,
                        from: start,
                        to: at,
                        color,
                        width,
                    }),
                    Tool::Whiteout => Some(Annotation::Whiteout {
                        page,
                        rect,
                        color: Color::WHITE,
                    }),
                    Tool::Draw => {
                        points.push(at);
                        Some(Annotation::Ink {
                            page,
                            strokes: vec![points],
                            color,
                            width,
                        })
                    }
                    Tool::Image => {
                        self.image_bytes
                            .take()
                            .map(|bytes| Annotation::Image { page, rect, bytes })
                    }
                    Tool::Sign => match self.pending_signature.take() {
                        Some(super::signature::Signature::Drawn(mut strokes)) => {
                            let mut a = Annotation::Ink {
                                page,
                                strokes: std::mem::take(&mut strokes),
                                color: Color::BLACK,
                                width: 2.,
                            };
                            let dest = if rect.w <= 2. || rect.h <= 2. {
                                PdfRect::new(start.0, start.1, 150., 50.)
                            } else {
                                rect
                            };
                            state::set_bounds(&mut a, dest);
                            Some(a)
                        }
                        Some(super::signature::Signature::Typed(signature)) => {
                            Some(signature.annotation(page, start, at))
                        }
                        None => None,
                    },
                    Tool::TextField | Tool::Checkbox => match self.next_field_name() {
                        Ok(name) => Some(Annotation::FormField {
                            page,
                            rect,
                            kind: if self.tool == Tool::Checkbox {
                                FieldKind::Checkbox
                            } else {
                                FieldKind::Text
                            },
                            name,
                            value: String::new(),
                        }),
                        Err(error) => {
                            self.error = Some(format!("Could not create form field: {error}"));
                            None
                        }
                    },
                    _ => None,
                };
                if let Some(a) = a {
                    self.checkpoint();
                    self.annotations.push(a);
                    self.selected = Some(self.annotations.len() - 1);
                    self.tool = Tool::Select;
                    self.error = None;
                }
            }
            _ => {}
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_window_position_to_page_points() {
        let bounds = Bounds::new(point(px(80.), px(120.)), size(px(400.), px(600.)));
        assert_eq!(local(point(px(140.), px(200.)), bounds, 2.), (30., 40.));
    }
}
