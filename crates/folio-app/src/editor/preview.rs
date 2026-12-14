use super::{EditorView, canvas};
use folio_core::{
    PdfDocument, PdfRect, RenderedPage,
    textedit::{EditOptions, EditOutcome, TextSpan},
};
use gpui::{AppContext, Context, RenderImage, TextRun, Window, px};
use std::{sync::Arc, time::Duration};

pub(super) struct PreviewImage {
    pub image: Arc<RenderImage>,
    pub rect: PdfRect,
}

struct PreviewJob {
    bytes: Vec<u8>,
    span: TextSpan,
    text: String,
    options: EditOptions,
    scale: f32,
}

pub(super) fn needs_preview(
    span: &TextSpan,
    zoom: f32,
    window: &mut Window,
    cx: &mut Context<EditorView>,
) -> bool {
    if span.text.contains(['\n', '\r'])
        || (span.rect.h > span.size * 1.5 && span.rect.h > span.rect.w * 1.5)
    {
        return true;
    }
    let font = canvas::inline_font(span, &cx.text_system().all_font_names());
    let line = window.text_system().shape_line(
        span.text.clone().into(),
        px(span.size * zoom),
        &[TextRun {
            len: span.text.len(),
            font,
            ..Default::default()
        }],
        None,
    );
    width_mismatch(f32::from(line.width), span.rect.w * zoom)
}

fn width_mismatch(width: f32, target: f32) -> bool {
    if !width.is_finite() || !target.is_finite() || width <= 0. || target <= 0. {
        return true;
    }
    let factor = target / width;
    !(0.85..=1.15).contains(&factor) || (width / target - 1.).abs() > 0.03
}

fn render_preview(job: PreviewJob) -> Result<(EditOutcome, RenderedPage, PdfRect), String> {
    let mut document = PdfDocument::open_bytes(&job.bytes).map_err(|error| error.to_string())?;
    let original = document
        .render_page(job.span.page, job.scale)
        .map_err(|error| error.to_string())?;
    let outcome = document
        .edit_span_with(&job.span.id, &job.text, job.options)
        .map_err(|error| error.to_string())?;
    let rendered = document
        .render_page(job.span.page, job.scale)
        .map_err(|error| error.to_string())?;
    let mut rect = job.span.rect;
    if original.width != rendered.width || original.height != rendered.height {
        return Err("The preview changed the page dimensions".into());
    }

    let mut changed = None::<(u32, u32, u32, u32)>;
    for (index, (before, after)) in original
        .rgba
        .chunks_exact(4)
        .zip(rendered.rgba.chunks_exact(4))
        .enumerate()
    {
        if before != after {
            let x = index as u32 % rendered.width;
            let y = index as u32 / rendered.width;
            changed = Some(match changed {
                Some((left, top, right, bottom)) => {
                    (left.min(x), top.min(y), right.max(x + 1), bottom.max(y + 1))
                }
                None => (x, y, x + 1, y + 1),
            });
        }
    }
    if let Some((left, top, right, bottom)) = changed {
        let right = (rect.x + rect.w).max(right as f32 / job.scale);
        let bottom = (rect.y + rect.h).max(bottom as f32 / job.scale);
        rect.x = rect.x.min(left as f32 / job.scale);
        rect.y = rect.y.min(top as f32 / job.scale);
        rect.w = right - rect.x;
        rect.h = bottom - rect.y;
    }
    let margin = (job.span.size * 0.35).max(2.);
    let x0 = ((rect.x - margin) * job.scale)
        .floor()
        .clamp(0., rendered.width as f32) as u32;
    let y0 = ((rect.y - margin) * job.scale)
        .floor()
        .clamp(0., rendered.height as f32) as u32;
    let x1 = ((rect.x + rect.w + margin) * job.scale)
        .ceil()
        .clamp(0., rendered.width as f32) as u32;
    let y1 = ((rect.y + rect.h + margin) * job.scale)
        .ceil()
        .clamp(0., rendered.height as f32) as u32;
    if x0 >= x1 || y0 >= y1 {
        return Err("The text preview is outside the page".into());
    }
    let width = x1 - x0;
    let height = y1 - y0;
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for y in y0..y1 {
        let start = (y as usize * rendered.width as usize + x0 as usize) * 4;
        let end = start + width as usize * 4;
        rgba.extend_from_slice(&rendered.rgba[start..end]);
    }
    Ok((
        outcome,
        RenderedPage {
            width,
            height,
            rgba,
        },
        PdfRect::new(
            x0 as f32 / job.scale,
            y0 as f32 / job.scale,
            width as f32 / job.scale,
            height as f32 / job.scale,
        ),
    ))
}

impl EditorView {
    pub(super) fn sync_preview_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.text_edit.as_ref() else {
            return;
        };
        let Some(span) = edit.span.as_ref().filter(|_| edit.paragraph.is_none()) else {
            return;
        };
        if edit.preview_zoom == self.zoom {
            return;
        }

        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn width_mismatch_uses_three_percent_and_rejects_invalid_metrics() {
                assert!(!width_mismatch(100., 100.));
                assert!(!width_mismatch(102.9, 100.));
                assert!(width_mismatch(103.1, 100.));
                assert!(width_mismatch(80., 100.));
                assert!(width_mismatch(0., 100.));
                assert!(width_mismatch(100., f32::NAN));
            }
        }
        let required = needs_preview(span, self.zoom, window, cx);
        let changed = required != edit.preview_mode;
        self.text_edit.as_mut().unwrap().preview_zoom = self.zoom;
        if changed || required {
            let edit = self.text_edit.as_mut().unwrap();
            edit.preview_mode = required;
            edit.preview_image = None;
            edit.preview_task = None;
            self.refresh_span_preview(cx);
        }
    }

    pub(super) fn schedule_rendered_preview(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = self.text_edit.as_mut() else {
            return;
        };
        edit.preview_task = None;
        edit.preview_image = None;
        edit.preview = None;
        if edit.input.read(cx).value() == edit.initial_text {
            cx.notify();
            return;
        }
        let task = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
            let job = match this.update(cx, |editor, cx| {
                let edit = editor.text_edit.as_ref().ok_or("Text edit was closed")?;
                let span = edit.span.clone().ok_or("Text span is unavailable")?;
                let text = edit.input.read(cx).value().to_string();
                let options = EditOptions {
                    fit_width: edit.fit_width,
                };
                let bytes = editor.document_bytes()?;
                Ok(PreviewJob {
                    bytes,
                    span,
                    text,
                    options,
                    scale: editor.zoom * 2.,
                })
            }) {
                Ok(job) => job,
                Err(_) => return,
            };
            let result = match job {
                Ok(job) => {
                    cx.background_spawn(async move { render_preview(job) })
                        .await
                }
                Err(error) => Err(error),
            };
            let _ = this.update(cx, |editor, cx| {
                let Some(edit) = editor.text_edit.as_mut() else {
                    return;
                };
                match result {
                    Ok((outcome, rendered, rect)) => match canvas::bitmap(rendered) {
                        Ok(image) => {
                            edit.preview_image = Some(PreviewImage { image, rect });
                            edit.preview = Some(Ok(outcome));
                        }
                        Err(error) => edit.preview = Some(Err(error)),
                    },
                    Err(error) => edit.preview = Some(Err(error)),
                }
                cx.notify();
            });
        });
        self.text_edit.as_mut().unwrap().preview_task = Some(task);
        cx.notify();
    }
}
