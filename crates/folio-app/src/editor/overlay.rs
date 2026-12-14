use super::{EditorView, Gesture, TextEdit, Tool, state};
use crate::theme;
use folio_core::{Annotation, Color, FieldKind, FontFamily, PdfRect};
use gpui::{
    AppContext, Bounds, Context, Image, ImageFormat, IntoElement, ParentElement, PathBuilder,
    Pixels, Point, Styled, Window, div, fill, img, point, prelude::FluentBuilder, px, quad, rgba,
    size,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::InputState,
};

fn color(c: Color) -> gpui::Rgba {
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

fn local(position: Point<Pixels>, bounds: Bounds<Pixels>, zoom: f32) -> (f32, f32) {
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
                None,
                String::new(),
                self.font_size,
                window,
                cx,
            );
        } else if self.tool == Tool::EditText {
            match self.document.as_ref().unwrap().text_runs(page) {
                Ok(runs) => {
                    if let Some(run) = runs.into_iter().find(|r| r.rect.contains(at.0, at.1)) {
                        self.begin_text(
                            page,
                            run.rect,
                            Some(run.rect),
                            run.text,
                            run.font_size,
                            window,
                            cx,
                        );
                    }
                }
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

    fn begin_text(
        &mut self,
        page: usize,
        rect: PdfRect,
        original: Option<PdfRect>,
        text: String,
        font_size: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        input.update(cx, |input, cx| input.focus(window, cx));
        self.text_edit = Some(TextEdit {
            page,
            rect,
            original,
            font_size,
            input,
        });
    }

    pub(super) fn text_editor(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let edit = self.text_edit.as_ref()?;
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
                        .primary()
                        .on_click(cx.listener(|this, _, window, cx| {
                            if let Some(edit) = this.text_edit.take() {
                                let text = edit.input.read(cx).value().to_string();
                                this.checkpoint();
                                if let Some(rect) = edit.original {
                                    this.annotations.push(Annotation::Whiteout {
                                        page: edit.page,
                                        rect,
                                        color: Color::WHITE,
                                    });
                                }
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

    pub(super) fn page_up(
        &mut self,
        page: usize,
        position: Point<Pixels>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
                    Tool::Image => self.image_bytes.clone().map(|bytes| Annotation::Image {
                        page,
                        rect,
                        bytes,
                    }),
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
                        Some(super::signature::Signature::Typed(text)) => Some(Annotation::Text {
                            page,
                            rect: if rect.w <= 2. || rect.h <= 2. {
                                PdfRect::new(start.0, start.1, 150., 50.)
                            } else {
                                rect
                            },
                            text,
                            font_size: 28.,
                            color: Color::BLACK,
                            font: FontFamily::Times,
                            bold: false,
                            italic: true,
                        }),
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
