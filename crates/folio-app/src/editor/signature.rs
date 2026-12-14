use super::{EditorView, Tool};
use crate::theme;
use folio_core::{Annotation, Color, PdfRect};
use gpui::{
    AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement, MouseButton,
    ParentElement, PathBuilder, PathPromptOptions, Pixels, Styled, Window, canvas, div, point,
    prelude::FluentBuilder, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use std::{cell::Cell, rc::Rc};

pub(super) enum Signature {
    Drawn(Vec<Vec<(f32, f32)>>),
    Typed(TypedSignature),
}

pub(super) struct TypedSignature {
    bytes: Vec<u8>,
    aspect_ratio: f32,
}

impl TypedSignature {
    fn new(text: &str) -> Result<Self, String> {
        if text.trim().is_empty() {
            return Err("Draw or type a signature first.".into());
        }
        let bytes = folio_core::convert::signature_png(text, 28., Color::BLACK)
            .map_err(|error| format!("Could not render signature: {error}"))?;
        let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
            .map_err(|error| format!("Could not read signature image: {error}"))?;
        if image.width() == 0 || image.height() == 0 {
            return Err("Signature image has invalid dimensions.".into());
        }
        Ok(Self {
            bytes,
            aspect_ratio: image.width() as f32 / image.height() as f32,
        })
    }

    pub(super) fn annotation(&self, page: usize, start: (f32, f32), end: (f32, f32)) -> Annotation {
        let mut rect = super::state::rect_between(start, end);
        if rect.w <= 2. || rect.h <= 2. {
            rect = PdfRect::new(start.0, start.1, 150., 50.);
        }
        let width = rect.w.min(rect.h * self.aspect_ratio);
        let height = width / self.aspect_ratio;
        Annotation::Image {
            page,
            rect: PdfRect::new(rect.x, rect.y, width, height),
            bytes: self.bytes.clone(),
        }
    }
}

pub(super) struct SignatureDialog {
    input: Entity<InputState>,
    strokes: Vec<Vec<(f32, f32)>>,
    drawing: bool,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    error: Option<String>,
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
            error: None,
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
                        .child(
                            div()
                                .debug_selector(|| "editor-signature-input".to_string())
                                .child(Input::new(&dialog.input)),
                        )
                        .when_some(dialog.error.clone(), |el, error| {
                            el.child(div().text_color(theme::danger()).child(error))
                        })
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    Button::new("use-sign")
                                        .label("Use signature")
                                        .debug_selector(|| "editor-use-signature".to_string())
                                        .primary()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let Some(mut dialog) = this.signature.take() else {
                                                return;
                                            };
                                            let typed = dialog.input.read(cx).value().to_string();
                                            if dialog.strokes.iter().any(|s| s.len() > 1) {
                                                this.pending_signature =
                                                    Some(Signature::Drawn(dialog.strokes));
                                            } else {
                                                match TypedSignature::new(&typed) {
                                                    Ok(signature) => {
                                                        this.pending_signature =
                                                            Some(Signature::Typed(signature));
                                                    }
                                                    Err(error) => {
                                                        dialog.error = Some(error);
                                                        this.signature = Some(dialog);
                                                        cx.notify();
                                                        return;
                                                    }
                                                }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_os = "macos")]
    fn typed_signature_preserves_aspect_and_survives_save() {
        let signature = TypedSignature::new("Ada Lovelace").unwrap();
        let annotation = signature.annotation(0, (200., 200.), (200., 200.));
        let Annotation::Image { rect, bytes, .. } = &annotation else {
            panic!("typed signature must be an image");
        };
        let png = image::load_from_memory(bytes).unwrap();
        assert!((rect.w / rect.h - png.width() as f32 / png.height() as f32).abs() < 0.001);
        assert!(rect.w <= 150. && rect.h <= 50.);

        let Annotation::Image { rect: dragged, .. } =
            signature.annotation(0, (300., 260.), (200., 200.))
        else {
            unreachable!();
        };
        assert_eq!((dragged.x, dragged.y), (200., 200.));
        assert!(dragged.w <= 100. && dragged.h <= 60.);
        assert!((dragged.w / dragged.h - signature.aspect_ratio).abs() < 0.001);

        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample.pdf");
        let mut document = folio_core::PdfDocument::open(&path).unwrap();
        let original = document.render_page(0, 1.).unwrap();
        document.apply_annotations(&[annotation]).unwrap();
        super::super::toolbar::with_temporary_pdf(|path| {
            document.save(path).map_err(|error| error.to_string())?;
            let reopened =
                folio_core::PdfDocument::open(path).map_err(|error| error.to_string())?;
            let saved = reopened
                .render_page(0, 1.)
                .map_err(|error| error.to_string())?;
            let changed = (200..250)
                .flat_map(|y| (200..350).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    let offset = (y * saved.width as usize + x) * 4;
                    u16::from(saved.rgba[offset]) + 30 < u16::from(original.rgba[offset])
                })
                .count();
            if changed < 10 {
                return Err("Saved signature is not visible at the placement position".into());
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn rejects_blank_typed_signature() {
        assert!(TypedSignature::new("  ").is_err());
    }
}
