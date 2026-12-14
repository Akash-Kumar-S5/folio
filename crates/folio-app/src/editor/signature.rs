use super::{EditorView, Tool};
use crate::theme;
use gpui::{
    AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement, MouseButton,
    ParentElement, PathBuilder, PathPromptOptions, Pixels, Styled, Window, canvas, div, point, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use std::{cell::Cell, rc::Rc};

pub(super) enum Signature {
    Drawn(Vec<Vec<(f32, f32)>>),
    Typed(String),
}

pub(super) struct SignatureDialog {
    input: Entity<InputState>,
    strokes: Vec<Vec<(f32, f32)>>,
    drawing: bool,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl EditorView {
    pub(super) fn pick_image(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose a PNG or JPEG image".into()),
        });
        cx.spawn_in(window, async move |this, cx| match answer.await {
            Ok(Ok(Some(paths))) => {
                if let Some(path) = paths.first() {
                    let result = std::fs::read(path);
                    let _ = this.update_in(cx, |this, _, cx| {
                        match result {
                            Ok(bytes)
                                if bytes.starts_with(b"\x89PNG\r\n\x1a\n")
                                    || bytes.starts_with(&[0xff, 0xd8, 0xff]) =>
                            {
                                this.image_bytes = Some(bytes);
                                this.tool = Tool::Image;
                                this.error = None;
                            }
                            Ok(_) => this.error = Some("Choose a PNG or JPEG image.".into()),
                            Err(e) => this.error = Some(format!("Could not read image: {e}")),
                        }
                        cx.notify();
                    });
                }
            }
            Ok(Ok(None)) => {}
            Ok(Err(e)) => {
                let _ = this.update_in(cx, |this, _, cx| {
                    this.error = Some(format!("Image picker failed: {e}"));
                    cx.notify();
                });
            }
            Err(e) => {
                let _ = this.update_in(cx, |this, _, cx| {
                    this.error = Some(format!("Image picker failed: {e}"));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn open_signature(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.signature = Some(SignatureDialog {
            input: cx.new(|cx| InputState::new(window, cx).placeholder("Type your name")),
            strokes: Vec::new(),
            drawing: false,
            bounds: Rc::new(Cell::new(Bounds::default())),
        });
        cx.notify();
    }

    pub(super) fn signature_dialog(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let dialog = self.signature.as_ref()?;
        let bounds = dialog.bounds.clone();
        let strokes = dialog.strokes.clone();
        let pad = canvas(
            move |b, _, _| bounds.set(b),
            move |b, _, window, _| {
                for points in strokes {
                    if points.len() < 2 {
                        continue;
                    }
                    let mut path = PathBuilder::stroke(px(2.));
                    path.move_to(point(
                        b.origin.x + px(points[0].0),
                        b.origin.y + px(points[0].1),
                    ));
                    for (x, y) in points.into_iter().skip(1) {
                        path.line_to(point(b.origin.x + px(x), b.origin.y + px(y)));
                    }
                    if let Ok(path) = path.build() {
                        window.paint_path(path, gpui::black());
                    }
                }
            },
        )
        .size_full();
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::rgba(0x00000088))
                .child(
                    div()
                        .w(px(480.))
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .bg(theme::surface())
                        .rounded_lg()
                        .child("Create your signature")
                        .child("Draw with your mouse:")
                        .child(
                            div()
                                .id("signature-pad")
                                .w_full()
                                .h(px(150.))
                                .border_1()
                                .border_color(theme::border())
                                .child(pad)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                                        if let Some(dialog) = &mut this.signature {
                                            let b = dialog.bounds.get();
                                            dialog.strokes.push(vec![(
                                                f32::from(event.position.x - b.origin.x),
                                                f32::from(event.position.y - b.origin.y),
                                            )]);
                                            dialog.drawing = true;
                                            cx.notify();
                                        }
                                    }),
                                )
                                .on_mouse_move(cx.listener(
                                    |this, event: &gpui::MouseMoveEvent, _, cx| {
                                        if let Some(dialog) = &mut this.signature {
                                            if dialog.drawing {
                                                let b = dialog.bounds.get();
                                                if let Some(stroke) = dialog.strokes.last_mut() {
                                                    stroke.push((
                                                        f32::from(event.position.x - b.origin.x),
                                                        f32::from(event.position.y - b.origin.y),
                                                    ));
                                                }
                                                cx.notify();
                                            }
                                        }
                                    },
                                ))
                                .on_mouse_up(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        if let Some(dialog) = &mut this.signature {
                                            dialog.drawing = false;
                                            cx.notify();
                                        }
                                    }),
                                )
                                .on_mouse_up_out(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        if let Some(dialog) = &mut this.signature {
                                            dialog.drawing = false;
                                            cx.notify();
                                        }
                                    }),
                                ),
                        )
                        .child(
                            Button::new("clear-sign")
                                .label("Clear drawing")
                                .ghost()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(dialog) = &mut this.signature {
                                        dialog.strokes.clear();
                                        cx.notify();
                                    }
                                })),
                        )
                        .child("Or type your name:")
                        .child(Input::new(&dialog.input))
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    Button::new("use-sign")
                                        .label("Use signature")
                                        .primary()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let Some(dialog) = this.signature.take() else {
                                                return;
                                            };
                                            let typed = dialog.input.read(cx).value().to_string();
                                            if dialog.strokes.iter().any(|s| s.len() > 1) {
                                                this.pending_signature =
                                                    Some(Signature::Drawn(dialog.strokes));
                                            } else if !typed.trim().is_empty() {
                                                this.pending_signature =
                                                    Some(Signature::Typed(typed));
                                            } else {
                                                this.error =
                                                    Some("Draw or type a signature first.".into());
                                                this.signature = Some(dialog);
                                                cx.notify();
                                                return;
                                            }
                                            this.tool = Tool::Sign;
                                            this.error = Some(
                                                "Drag on a page to place your signature.".into(),
                                            );
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("cancel-sign").label("Cancel").ghost().on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.signature = None;
                                            cx.notify();
                                        }),
                                    ),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }
}
