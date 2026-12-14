use super::EditorView;
use crate::theme;
use folio_core::RenderedPage;
use gpui::{
    Bounds, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels,
    RenderImage, StatefulInteractiveElement, Styled, Window, canvas, div, img,
    prelude::FluentBuilder, px,
};
use gpui_component::scroll::{Scrollbar, ScrollbarMode};
use image::{Frame, RgbaImage};
use std::{cell::Cell, rc::Rc, sync::Arc};

pub(super) fn matching_family<'a>(family: &str, fonts: &'a [String]) -> Option<&'a str> {
    let normalized = |name: &str| {
        name.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    fonts
        .iter()
        .find(|name| name.eq_ignore_ascii_case(family))
        .or_else(|| {
            let family = normalized(family);
            fonts.iter().find(|name| normalized(name) == family)
        })
        .or_else(|| {
            let family = normalized(family);
            fonts.iter().find(|name| {
                let normalized_name = normalized(name);
                family.strip_prefix(&normalized_name).is_some_and(|suffix| {
                    matches!(
                        suffix,
                        "ps" | "psmt"
                            | "mt"
                            | "regular"
                            | "roman"
                            | "bold"
                            | "italic"
                            | "bolditalic"
                            | "oblique"
                            | "boldoblique"
                    ) || (suffix.len() == 2
                        && suffix.starts_with('w')
                        && suffix.as_bytes()[1].is_ascii_digit())
                })
            })
        })
        .map(String::as_str)
}

pub(super) fn inline_font(span: &folio_core::textedit::TextSpan, fonts: &[String]) -> gpui::Font {
    let family = if span.font.family == ".SFNS" {
        Some(".SystemUIFont")
    } else {
        matching_family(&span.font.family, fonts)
    }
    .map(str::to_owned)
    .unwrap_or_else(|| {
        if span.font.monospace {
            "Menlo".into()
        } else if span.font.serif {
            "Times New Roman".into()
        } else {
            "Helvetica".into()
        }
    });
    let mut font = gpui::font(family);
    if span.font.bold {
        font = font.bold();
    }
    if span.font.italic {
        font = font.italic();
    }
    font
}

pub(super) fn bitmap(page: RenderedPage) -> Result<Arc<RenderImage>, String> {
    let expected = (page.width as usize)
        .checked_mul(page.height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or("Page image is too large")?;
    if page.rgba.len() != expected || page.width == 0 || page.height == 0 {
        return Err("PDF renderer returned invalid image dimensions".into());
    }
    let mut bgra = page.rgba;
    for pixel in bgra.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    let image = RgbaImage::from_raw(page.width, page.height, bgra)
        .ok_or("PDF renderer returned invalid image data")?;
    Ok(Arc::new(RenderImage::new([Frame::new(image)])))
}

impl EditorView {
    pub(super) fn page_image(
        &mut self,
        page: usize,
        scale: f32,
    ) -> Result<Arc<RenderImage>, String> {
        let key = (page, scale.to_bits());
        if let Some(image) = self.cache.get(&key) {
            return Ok(image.clone());
        }
        let doc = self.document.as_ref().ok_or("No document open")?;
        let image = bitmap(doc.render_page(page, scale).map_err(|e| e.to_string())?)?;
        if scale.to_bits() != 0.25f32.to_bits() && !self.cached_scales.contains(&key.1) {
            self.cached_scales.push_back(key.1);
            if self.cached_scales.len() > 2 {
                if let Some(oldest) = self.cached_scales.pop_front() {
                    self.cache.retain(|(_, scale), _| *scale != oldest);
                }
            }
        }
        self.cache.insert(key, image.clone());
        Ok(image)
    }

    pub(super) fn canvas(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        self.sync_preview_mode(window, cx);
        let count = self.document.as_ref().map_or(0, |d| d.page_count());
        let mut pages = Vec::new();
        for page in 0..count {
            let size = match self.document.as_ref().unwrap().page_size(page) {
                Ok(size) => size,
                Err(e) => {
                    pages.push(
                        div()
                            .text_color(gpui::white())
                            .child(format!("Page {}: {e}", page + 1))
                            .into_any_element(),
                    );
                    continue;
                }
            };
            let image = match self.page_image(page, self.zoom * 2.) {
                Ok(image) => image,
                Err(e) => {
                    pages.push(
                        div()
                            .text_color(gpui::white())
                            .child(format!("Page {}: {e}", page + 1))
                            .into_any_element(),
                    );
                    continue;
                }
            };
            let origin = self
                .page_origins
                .entry(page)
                .or_insert_with(|| Rc::new(Cell::new(Bounds::<Pixels>::default())))
                .clone();
            let origin_for_paint = origin.clone();
            let page_width = size.width * self.zoom;
            let page_height = size.height * self.zoom;
            let mut annotations = self
                .annotations
                .iter()
                .enumerate()
                .filter(|(_, a)| a.page() == page)
                .map(|(i, a)| {
                    let mut a = a.clone();
                    if let Some(super::Gesture::Transform {
                        index,
                        start,
                        current,
                        original,
                        resize,
                    }) = &self.gesture
                    {
                        if *index == i {
                            let dx = current.0 - start.0;
                            let dy = current.1 - start.1;
                            let rect = if *resize {
                                folio_core::PdfRect::new(
                                    original.x,
                                    original.y,
                                    (original.w + dx).max(4.),
                                    (original.h + dy).max(4.),
                                )
                            } else {
                                folio_core::PdfRect::new(
                                    original.x + dx,
                                    original.y + dy,
                                    original.w,
                                    original.h,
                                )
                            };
                            super::state::set_bounds(&mut a, rect);
                        }
                    }
                    a
                })
                .collect::<Vec<_>>();
            if let Some(preview) = self.preview(page) {
                annotations.push(preview);
            }
            let selected = self
                .selected
                .filter(|i| self.annotations[*i].page() == page)
                .and_then(|selected| {
                    let position = self.annotations[..=selected]
                        .iter()
                        .filter(|a| a.page() == page)
                        .count()
                        .checked_sub(1)?;
                    annotations.get(position).cloned()
                });
            let zoom = self.zoom;
            let visuals = super::overlay::visuals(&annotations, zoom);
            let search_highlights: Vec<_> = self
                .search_highlights
                .iter()
                .enumerate()
                .filter(|(_, highlight)| highlight.page == page)
                .map(|(index, highlight)| {
                    let rect = highlight.rect;
                    div()
                        .absolute()
                        .debug_selector(move || format!("editor-search-highlight-{index}"))
                        .left(px(rect.x * zoom))
                        .top(px(rect.y * zoom))
                        .w(px(rect.w * zoom))
                        .h(px(rect.h * zoom))
                        .bg(if self.active_search_highlight == Some(index) {
                            gpui::rgba(0xff9f1c99)
                        } else {
                            gpui::rgba(0xffe45c88)
                        })
                })
                .collect();
            let overlay = canvas(
                move |bounds, _, _| origin_for_paint.set(bounds),
                move |bounds, _, window, _| {
                    super::overlay::paint(bounds, zoom, &annotations, selected.as_ref(), window)
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full();
            let input = self
                .text_edit
                .as_ref()
                .filter(|edit| edit.page == page)
                .map(|edit| {
                    if edit.preview_mode && edit.paragraph.is_none() {
                        let width = page_width.min(280.).max(1.);
                        let height = 40.;
                        let right = (edit.rect.x + edit.rect.w) * zoom + 8.;
                        let left_side = edit.rect.x * zoom - width - 8.;
                        let below = (edit.rect.y + edit.rect.h) * zoom + 8.;
                        let (left, top) = if right + width <= page_width {
                            (
                                right,
                                (edit.rect.y * zoom).clamp(0., (page_height - height).max(0.)),
                            )
                        } else if left_side >= 0. {
                            (
                                left_side,
                                (edit.rect.y * zoom).clamp(0., (page_height - height).max(0.)),
                            )
                        } else {
                            let left = (edit.rect.x * zoom).clamp(0., (page_width - width).max(0.));
                            let top = if below + height <= page_height {
                                below
                            } else {
                                (edit.rect.y * zoom - height - 8.).max(0.)
                            };
                            (left, top)
                        };
                        return div()
                            .absolute()
                            .debug_selector(|| "editor-preview-input".to_string())
                            .left(px(left))
                            .top(px(top))
                            .w(px(width))
                            .h(px(height))
                            .bg(gpui::white())
                            .border_1()
                            .border_color(theme::accent())
                            .child(gpui_component::input::Input::new(&edit.input))
                            .into_any_element();
                    }
                    let mut container = div()
                        .absolute()
                        .debug_selector(|| "editor-text-input".to_string())
                        .left(px(edit.rect.x * zoom))
                        .top(px(edit.rect.y * zoom));
                    if let Some(span) = &edit.span {
                        let fonts = cx.text_system().all_font_names();
                        let font = inline_font(span, &fonts);
                        let height = edit.paragraph.as_ref().map_or(edit.rect.h, |paragraph| {
                            edit.rect
                                .h
                                .max(paragraph.paragraph.leading.max(span.size * 1.2) * 2.)
                        });
                        let line_height =
                            edit.paragraph.as_ref().map_or(edit.rect.h, |paragraph| {
                                if paragraph.paragraph.leading > 0. {
                                    paragraph.paragraph.leading
                                } else {
                                    span.size * 1.2
                                }
                            });
                        let baseline_shift = if edit.paragraph.is_none()
                            && !span.text.is_empty()
                            && !span.text.contains('\n')
                            && span.baseline >= span.rect.y - span.size
                            && span.baseline <= span.rect.y + span.rect.h + span.size
                        {
                            let line = window.text_system().shape_line(
                                span.text.clone().into(),
                                px(span.size * zoom),
                                &[gpui::TextRun {
                                    len: span.text.len(),
                                    font: font.clone(),
                                    ..Default::default()
                                }],
                                None,
                            );
                            let offset = (px(line_height * zoom) - line.ascent - line.descent) / 2.
                                + line.ascent;
                            px((span.baseline - span.rect.y) * zoom) - offset
                        } else {
                            px(0.)
                        };
                        container = container
                            .w(px(edit.rect.w * zoom))
                            .h(px(height * zoom))
                            .bg(gpui::white());
                        let weight = if span.font.bold {
                            gpui::FontWeight::BOLD
                        } else {
                            gpui::FontWeight::NORMAL
                        };
                        let child = if let Some(paragraph) = &edit.paragraph {
                            gpui_component::input::Textarea::new(&paragraph.input)
                                .appearance(false)
                                .h(px(height * zoom))
                                .size_full()
                                .px_0()
                                .py_0()
                                .font_family(font.family.clone())
                                .font_weight(weight)
                                .text_size(px(span.size * zoom))
                                .line_height(px(line_height * zoom))
                                .text_color(super::overlay::color(span.color))
                                .when(span.font.italic, |input| input.italic())
                                .into_any_element()
                        } else {
                            gpui_component::input::Input::new(&edit.input)
                                .appearance(false)
                                .size_full()
                                .relative()
                                .top(baseline_shift)
                                .px_0()
                                .py_0()
                                .font_family(font.family)
                                .font_weight(weight)
                                .text_size(px(span.size * zoom))
                                .line_height(px(line_height * zoom))
                                .text_color(super::overlay::color(span.color))
                                .when(span.font.italic, |input| input.italic())
                                .into_any_element()
                        };
                        container.child(child).into_any_element()
                    } else {
                        container
                            .w(px((edit.rect.w * zoom).max(120.)))
                            .child(gpui_component::input::Input::new(&edit.input))
                            .into_any_element()
                    }
                });
            let preview_image = self
                .text_edit
                .as_ref()
                .filter(|edit| edit.page == page && edit.preview_mode && edit.paragraph.is_none())
                .and_then(|edit| edit.preview_image.as_ref())
                .map(|preview| {
                    div()
                        .absolute()
                        .debug_selector(|| "editor-preview-image".to_string())
                        .left(px(preview.rect.x * zoom))
                        .top(px(preview.rect.y * zoom))
                        .w(px(preview.rect.w * zoom))
                        .h(px(preview.rect.h * zoom))
                        .child(img(preview.image.clone()).size_full())
                });
            let hover = self
                .hovered_span
                .as_ref()
                .filter(|hover| hover.span.page == page && self.text_edit.is_none())
                .map(|hover| {
                    let span = &hover.span;
                    let reason = hover.read_only_reason.clone();
                    let tooltip = reason.as_ref().map(|reason| {
                        let selector = format!("editor-read-only-tooltip:{reason}");
                        div()
                            .absolute()
                            .debug_selector(move || selector.clone())
                            .left(px((span.rect.x * zoom).min((page_width - 240.).max(0.))))
                            .top(px((span.rect.y * zoom - 28.).max(0.)))
                            .max_w(px(240.))
                            .px_2()
                            .py_1()
                            .text_sm()
                            .text_color(gpui::white())
                            .bg(gpui::rgb(0x303540))
                            .child(reason.clone())
                    });
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .child(
                            div()
                                .absolute()
                                .debug_selector(move || {
                                    if reason.is_some() {
                                        "editor-hover-read-only".into()
                                    } else {
                                        "editor-hover-editable".into()
                                    }
                                })
                                .left(px(span.rect.x * zoom))
                                .top(px(span.rect.y * zoom))
                                .w(px(span.rect.w * zoom))
                                .h(px(span.rect.h * zoom))
                                .bg(gpui::rgba(0x66aaff33))
                                .border_1()
                                .border_color(theme::accent())
                                .when(hover.read_only_reason.is_some(), |outline| {
                                    outline.border_dashed()
                                }),
                        )
                        .children(tooltip)
                });
            let origin_down = origin.clone();
            let origin_capture = origin.clone();
            let origin_move = origin.clone();
            let origin_up = origin.clone();
            let origin_out = origin;
            let page_element = div().id(("pdf-page", page)).debug_selector(move || format!("editor-page-{page}")).relative().flex_shrink_0()
                .w(px(page_width)).h(px(page_height)).bg(gpui::white())
                .child(img(image).w(px(page_width)).h(px(page_height)))
                .children(preview_image)
                .children(search_highlights)
                .child(overlay)
                .children(visuals)
                .children(hover)
                .children(input)
                .capture_any_mouse_down(cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    if event.button == MouseButton::Left && event.click_count == 3 && this.tool == super::Tool::EditText
                        && !this.text_edit.as_ref().is_some_and(|edit| edit.paragraph.is_some())
                    {
                        let at = super::overlay::local(event.position, origin_capture.get(), this.zoom);
                        this.begin_paragraph_at(page, at, window, cx);
                        cx.stop_propagation();
                    }
                }))
                .on_hover(cx.listener(move |this, hovered, _, cx| {
                    if !hovered && this.hovered_span.as_ref().is_some_and(|hover| hover.span.page == page) {
                        this.hovered_span = None;
                        cx.notify();
                    }
                }))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    this.page_down(page, event.position, origin_down.get(), window, cx);
                }))
                .on_mouse_move(cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                    this.page_move(page, event.position, origin_move.get(), cx);
                }))
                .on_mouse_up(MouseButton::Left, cx.listener(move |this, event: &gpui::MouseUpEvent, window, cx| {
                    this.page_up(page, event.position, origin_up.get(), window, cx);
                }))
                .on_mouse_up_out(MouseButton::Left, cx.listener(move |this, event: &gpui::MouseUpEvent, window, cx| {
                    if matches!(&this.gesture, Some(super::Gesture::Create { page: p, .. }) if *p == page)
                        || matches!(&this.gesture, Some(super::Gesture::Transform { index, .. }) if this.annotations[*index].page() == page)
                    {
                        this.page_up(page, event.position, origin_out.get(), window, cx);
                    }
                }));
            pages.push(
                div()
                    .w(px(page_width))
                    .min_w_full()
                    .flex_shrink_0()
                    .flex()
                    .justify_center()
                    .child(page_element)
                    .into_any_element(),
            );
        }
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .relative()
            .bg(theme::canvas_bg())
            .child(
                div()
                    .id("canvas-scroll")
                    .size_full()
                    .overflow_scroll()
                    .track_scroll(&self.scroll)
                    .p_6()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_6()
                    .children(pages),
            )
            .child(
                div().absolute().inset_0().child(
                    Scrollbar::new(&self.scroll)
                        .id("canvas-scrollbar")
                        .mode(ScrollbarMode::Always)
                        .viewport_from_layout(),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_postscript_family_spacing() {
        let fonts = vec![
            "Helvetica Neue".into(),
            "Helvetica".into(),
            "Courier New".into(),
            "Hiragino Sans".into(),
        ];
        assert_eq!(
            matching_family("HelveticaNeue", &fonts),
            Some("Helvetica Neue")
        );
        assert_eq!(matching_family("Helvetica", &fonts), Some("Helvetica"));
        assert_eq!(
            matching_family("CourierNewPSMT", &fonts),
            Some("Courier New")
        );
        assert_eq!(
            matching_family("HiraginoSans-W3", &fonts),
            Some("Hiragino Sans")
        );
        assert_eq!(matching_family("Missing", &fonts), None);
    }

    #[test]
    fn converts_rgba_to_bgra() {
        let image = bitmap(RenderedPage {
            width: 1,
            height: 1,
            rgba: vec![1, 2, 3, 255],
        })
        .unwrap();
        assert_eq!(image.as_bytes(0), Some(&[3, 2, 1, 255][..]));
        assert!(
            bitmap(RenderedPage {
                width: 1,
                height: 1,
                rgba: vec![]
            })
            .is_err()
        );
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn renders_sample_pages() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample.pdf");
        let doc = folio_core::PdfDocument::open(&path).unwrap();
        assert_eq!(doc.page_count(), 3);
        for page in 0..doc.page_count() {
            let image = bitmap(doc.render_page(page, 2.0).unwrap()).unwrap();
            assert!(!image.as_bytes(0).unwrap().is_empty());
        }
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn image_annotation_survives_save() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample.pdf");
        let mut document = folio_core::PdfDocument::open(&path).unwrap();
        let image = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255]));
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        document
            .apply_annotations(&[folio_core::Annotation::Image {
                page: 0,
                rect: folio_core::PdfRect::new(200., 200., 100., 100.),
                bytes: png.into_inner(),
            }])
            .unwrap();
        super::super::toolbar::with_temporary_pdf(|path| {
            document.save(path).map_err(|e| e.to_string())?;
            let reopened = folio_core::PdfDocument::open(path).map_err(|e| e.to_string())?;
            let rendered = reopened.render_page(0, 0.25).map_err(|e| e.to_string())?;
            let red = rendered
                .rgba
                .chunks_exact(4)
                .filter(|pixel| pixel[0] > 220 && pixel[1] < 40 && pixel[2] < 40)
                .count();
            if red < 50 {
                return Err(format!("Saved image not visible: {red} red pixels"));
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn transparent_image_preserves_underlying_page() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample.pdf");
        let mut document = folio_core::PdfDocument::open(&path).unwrap();
        let original = document.render_page(0, 1.).unwrap();
        let mut image = image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 255, 0, 0]));
        image.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        image.put_pixel(0, 1, image::Rgba([255, 0, 0, 255]));
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        document
            .apply_annotations(&[folio_core::Annotation::Image {
                page: 0,
                rect: folio_core::PdfRect::new(200., 200., 100., 100.),
                bytes: png.into_inner(),
            }])
            .unwrap();
        super::super::toolbar::with_temporary_pdf(|path| {
            document.save(path).map_err(|e| e.to_string())?;
            let reopened = folio_core::PdfDocument::open(path).map_err(|e| e.to_string())?;
            let rendered = reopened.render_page(0, 1.).map_err(|e| e.to_string())?;
            let offset = |x: usize, y: usize| (y * rendered.width as usize + x) * 4;
            let red = offset(215, 250);
            if rendered.rgba[red] < 220
                || rendered.rgba[red + 1] > 40
                || rendered.rgba[red + 2] > 40
            {
                return Err("Saved image is not visible at the expected page position".into());
            }
            let transparent = offset(285, 250);
            if rendered.rgba[transparent..transparent + 4]
                != original.rgba[transparent..transparent + 4]
            {
                return Err("Transparent image pixels changed the underlying page".into());
            }
            Ok(())
        })
        .unwrap();
    }
}
