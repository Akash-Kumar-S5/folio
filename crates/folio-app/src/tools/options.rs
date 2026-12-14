//! Tool-specific options state and validation parsers.
use crate::{catalog::ToolKind, theme};
use folio_core::{Color, CompressLevel, ImageFormat, PageRange, SplitMode, WatermarkSpec};
use gpui::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
    input::{Input, InputState},
    radio::Radio,
    slider::{Slider, SliderState},
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitModeChoice {
    EveryPage,
    EveryN,
    Ranges,
}

#[derive(Clone, Debug)]
pub enum ToolJobParams {
    Split(SplitMode),
    Merge,
    Rotate {
        degrees: i32,
        pages: Option<Vec<usize>>,
    },
    Compress(CompressLevel),
    Watermark(WatermarkSpec),
    PdfToImages {
        format: ImageFormat,
        scale: f32,
    },
    ImagesToPdf,
    PdfToDocx,
    OfficeToPdf,
}

pub struct ToolOptions {
    // Split
    pub split_choice: SplitModeChoice,
    pub split_every_n: Entity<InputState>,
    pub split_ranges: Entity<InputState>,

    // Rotate
    pub rotate_degrees: i32,
    pub rotate_all_pages: bool,
    pub rotate_pages: Entity<InputState>,

    // Compress
    pub compress_level: CompressLevel,

    // Watermark
    pub watermark_text: Entity<InputState>,
    pub watermark_size: Entity<InputState>,
    pub watermark_opacity: Entity<SliderState>,
    pub watermark_angle: Entity<InputState>,
    pub watermark_color: Color,

    // PDF -> Images
    pub image_scale: f32,
}

impl ToolOptions {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        let split_every_n = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Pages per file (e.g. 2)")
                .default_value("2")
        });
        let split_ranges = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("e.g. 1-3, 4-6, 7")
                .default_value("1-2")
        });
        let rotate_pages = cx.new(|cx| InputState::new(window, cx).placeholder("e.g. 1, 3-5"));
        let watermark_text = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Watermark text")
                .default_value("CONFIDENTIAL")
        });
        let watermark_size = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("64")
                .default_value("64")
        });
        let watermark_opacity = cx.new(|_| {
            SliderState::new()
                .min(0.05)
                .max(1.0)
                .step(0.05)
                .default_value(0.20)
        });
        let watermark_angle = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("45")
                .default_value("45")
        });

        Self {
            split_choice: SplitModeChoice::EveryPage,
            split_every_n,
            split_ranges,
            rotate_degrees: 90,
            rotate_all_pages: true,
            rotate_pages,
            compress_level: CompressLevel::Medium,
            watermark_text,
            watermark_size,
            watermark_opacity,
            watermark_angle,
            watermark_color: Color::RED,
            image_scale: 2.0,
        }
    }

    pub fn has_options(kind: ToolKind) -> bool {
        matches!(
            kind,
            ToolKind::Split
                | ToolKind::Rotate
                | ToolKind::Compress
                | ToolKind::Watermark
                | ToolKind::PdfToJpg
                | ToolKind::PdfToPng
        )
    }

    pub fn build_params(
        &self,
        kind: ToolKind,
        known_page_count: Option<usize>,
        cx: &App,
    ) -> Result<ToolJobParams, String> {
        match kind {
            ToolKind::Split => {
                let mode = match self.split_choice {
                    SplitModeChoice::EveryPage => SplitMode::EveryPage,
                    SplitModeChoice::EveryN => {
                        let raw = self.split_every_n.read(cx).value().to_string();
                        let n: usize = raw.trim().parse().map_err(|_| {
                            "Enter a positive whole number for pages per file.".to_string()
                        })?;
                        if n == 0 {
                            return Err("Pages per file must be at least 1.".into());
                        }
                        SplitMode::EveryN(n)
                    }
                    SplitModeChoice::Ranges => {
                        let raw = self.split_ranges.read(cx).value().to_string();
                        let ranges = parse_page_ranges(&raw, known_page_count)?;
                        SplitMode::Ranges(ranges)
                    }
                };
                Ok(ToolJobParams::Split(mode))
            }
            ToolKind::Merge => Ok(ToolJobParams::Merge),
            ToolKind::Rotate => {
                let pages = if self.rotate_all_pages {
                    None
                } else {
                    let raw = self.rotate_pages.read(cx).value().to_string();
                    Some(parse_page_list(&raw, known_page_count)?)
                };
                Ok(ToolJobParams::Rotate {
                    degrees: self.rotate_degrees,
                    pages,
                })
            }
            ToolKind::Compress => Ok(ToolJobParams::Compress(self.compress_level)),
            ToolKind::Watermark => {
                let text = self.watermark_text.read(cx).value().to_string();
                if text.trim().is_empty() {
                    return Err("Watermark text cannot be empty.".into());
                }
                let size_raw = self.watermark_size.read(cx).value().to_string();
                let font_size: f32 = size_raw
                    .trim()
                    .parse()
                    .map_err(|_| "Font size must be a number (e.g. 64).".to_string())?;
                if !(6.0..=300.0).contains(&font_size) {
                    return Err("Font size must be between 6 and 300 pt.".into());
                }
                let angle_raw = self.watermark_angle.read(cx).value().to_string();
                let angle_deg: f32 = angle_raw
                    .trim()
                    .parse()
                    .map_err(|_| "Angle must be a number in degrees (e.g. 45).".to_string())?;
                let opacity = self
                    .watermark_opacity
                    .read(cx)
                    .value()
                    .end()
                    .clamp(0.05, 1.0);
                Ok(ToolJobParams::Watermark(WatermarkSpec {
                    text,
                    font_size,
                    opacity,
                    angle_deg,
                    color: self.watermark_color,
                }))
            }
            ToolKind::PdfToJpg => Ok(ToolJobParams::PdfToImages {
                format: ImageFormat::Jpeg,
                scale: self.image_scale,
            }),
            ToolKind::PdfToPng => Ok(ToolJobParams::PdfToImages {
                format: ImageFormat::Png,
                scale: self.image_scale,
            }),
            ToolKind::JpgToPdf | ToolKind::PngToPdf | ToolKind::TiffToPdf => {
                Ok(ToolJobParams::ImagesToPdf)
            }
            ToolKind::PdfToWord => Ok(ToolJobParams::PdfToDocx),
            ToolKind::WordToPdf | ToolKind::PptxToPdf | ToolKind::ExcelToPdf => {
                Ok(ToolJobParams::OfficeToPdf)
            }
            ToolKind::EditPdf | ToolKind::Sign => {
                Err("Edit and Sign open directly in the Editor.".into())
            }
        }
    }
}

pub fn render_options_panel<V: 'static>(
    kind: ToolKind,
    opts: &ToolOptions,
    get_opts: fn(&mut V) -> &mut ToolOptions,
    cx: &mut Context<V>,
) -> Option<impl IntoElement> {
    if !ToolOptions::has_options(kind) {
        return None;
    }

    let content = match kind {
        ToolKind::Split => render_split_options(opts, get_opts, cx).into_any_element(),
        ToolKind::Rotate => render_rotate_options(opts, get_opts, cx).into_any_element(),
        ToolKind::Compress => render_compress_options(opts, get_opts, cx).into_any_element(),
        ToolKind::Watermark => render_watermark_options(opts, get_opts, cx).into_any_element(),
        ToolKind::PdfToJpg | ToolKind::PdfToPng => {
            render_image_scale_options(opts, get_opts, cx).into_any_element()
        }
        _ => return None,
    };

    Some(
        div()
            .p_4()
            .rounded(px(theme::RADIUS))
            .bg(theme::surface())
            .border_1()
            .border_color(theme::border())
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme::ink_muted())
                    .child("OPTIONS"),
            )
            .child(content),
    )
}

fn render_split_options<V: 'static>(
    opts: &ToolOptions,
    get_opts: fn(&mut V) -> &mut ToolOptions,
    cx: &mut Context<V>,
) -> impl IntoElement {
    let choice = opts.split_choice;
    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .child(
            Radio::new("split-every-page")
                .label("Every page (one PDF per page)")
                .checked(choice == SplitModeChoice::EveryPage)
                .on_change(cx.listener(move |view, _, _, cx| {
                    get_opts(view).split_choice = SplitModeChoice::EveryPage;
                    cx.notify();
                })),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(
                    Radio::new("split-every-n")
                        .label("Fixed batch size (every N pages)")
                        .checked(choice == SplitModeChoice::EveryN)
                        .on_change(cx.listener(move |view, _, _, cx| {
                            get_opts(view).split_choice = SplitModeChoice::EveryN;
                            cx.notify();
                        })),
                )
                .when(choice == SplitModeChoice::EveryN, |this| {
                    this.child(
                        div()
                            .pl_6()
                            .w(px(220.))
                            .child(Input::new(&opts.split_every_n).small()),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(
                    Radio::new("split-ranges")
                        .label("Custom page ranges (e.g. 1-3, 4-6, 7)")
                        .checked(choice == SplitModeChoice::Ranges)
                        .on_change(cx.listener(move |view, _, _, cx| {
                            get_opts(view).split_choice = SplitModeChoice::Ranges;
                            cx.notify();
                        })),
                )
                .when(choice == SplitModeChoice::Ranges, |this| {
                    this.child(
                        div()
                            .pl_6()
                            .w(px(320.))
                            .child(Input::new(&opts.split_ranges).small()),
                    )
                }),
        )
}

fn render_rotate_options<V: 'static>(
    opts: &ToolOptions,
    get_opts: fn(&mut V) -> &mut ToolOptions,
    cx: &mut Context<V>,
) -> impl IntoElement {
    let angles = [
        (90, "90° Clockwise"),
        (180, "180°"),
        (270, "270° (90° CCW)"),
    ];
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme::ink())
                        .child("Rotation angle"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .children(angles.into_iter().map(|(deg, label)| {
                            let selected = opts.rotate_degrees == deg;
                            option_chip(
                                ("rot-deg", deg as usize),
                                label,
                                selected,
                                cx.listener(move |view, _, _, cx| {
                                    get_opts(view).rotate_degrees = deg;
                                    cx.notify();
                                }),
                            )
                        })),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    Radio::new("rot-all")
                        .label("All pages")
                        .checked(opts.rotate_all_pages)
                        .on_change(cx.listener(move |view, _, _, cx| {
                            get_opts(view).rotate_all_pages = true;
                            cx.notify();
                        })),
                )
                .child(
                    Radio::new("rot-some")
                        .label("Specific pages (e.g. 1, 3-5)")
                        .checked(!opts.rotate_all_pages)
                        .on_change(cx.listener(move |view, _, _, cx| {
                            get_opts(view).rotate_all_pages = false;
                            cx.notify();
                        })),
                )
                .when(!opts.rotate_all_pages, |this| {
                    this.child(
                        div()
                            .pl_6()
                            .w(px(280.))
                            .child(Input::new(&opts.rotate_pages).small()),
                    )
                }),
        )
}

fn render_compress_options<V: 'static>(
    opts: &ToolOptions,
    get_opts: fn(&mut V) -> &mut ToolOptions,
    cx: &mut Context<V>,
) -> impl IntoElement {
    let levels = [
        (CompressLevel::Low, "Low compression · Best quality"),
        (CompressLevel::Medium, "Medium · Balanced size & quality"),
        (CompressLevel::High, "High compression · Smallest file"),
    ];
    div()
        .flex()
        .flex_col()
        .gap_2()
        .children(levels.into_iter().enumerate().map(|(idx, (level, label))| {
            Radio::new(("compress-level", idx))
                .label(label)
                .checked(opts.compress_level == level)
                .on_change(cx.listener(move |view, _, _, cx| {
                    get_opts(view).compress_level = level;
                    cx.notify();
                }))
        }))
}

fn render_watermark_options<V: 'static>(
    opts: &ToolOptions,
    get_opts: fn(&mut V) -> &mut ToolOptions,
    cx: &mut Context<V>,
) -> impl IntoElement {
    let opacity_pct = (opts.watermark_opacity.read(cx).value().end() * 100.0).round() as i32;
    let colors: [(Color, &str, u32); 5] = [
        (Color::RED, "Red", 0xDC2626),
        (Color::BLACK, "Black", 0x1F2328),
        (Color::BLUE, "Blue", 0x2563EB),
        (Color::rgb(15, 118, 110), "Teal", 0x0F766E),
        (Color::rgb(107, 111, 118), "Gray", 0x6B6F76),
    ];

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme::ink())
                        .child("Stamp text"),
                )
                .child(Input::new(&opts.watermark_text).small()),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_4()
                .child(
                    div()
                        .w(px(140.))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(theme::ink_muted())
                                .child("Font size (pt)"),
                        )
                        .child(Input::new(&opts.watermark_size).small()),
                )
                .child(
                    div()
                        .w(px(140.))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(theme::ink_muted())
                                .child("Angle (deg)"),
                        )
                        .child(Input::new(&opts.watermark_angle).small()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(200.))
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(theme::ink_muted())
                                .child(format!("Opacity: {opacity_pct}%")),
                        )
                        .child(Slider::new(&opts.watermark_opacity)),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme::ink_muted())
                        .child("Color:"),
                )
                .children(
                    colors
                        .into_iter()
                        .enumerate()
                        .map(|(idx, (col, name, hex))| {
                            let active = opts.watermark_color == col;
                            div()
                                .id(("wm-color", idx))
                                .px_2p5()
                                .py_1()
                                .rounded(px(6.))
                                .border_1()
                                .border_color(if active {
                                    theme::accent()
                                } else {
                                    theme::border()
                                })
                                .bg(if active {
                                    theme::accent_soft()
                                } else {
                                    theme::surface()
                                })
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .on_click(cx.listener(move |view, _, _, cx| {
                                    get_opts(view).watermark_color = col;
                                    cx.notify();
                                }))
                                .child(div().w(px(10.)).h(px(10.)).rounded_full().bg(rgb(hex)))
                                .child(div().text_xs().text_color(theme::ink()).child(name))
                        }),
                ),
        )
}

fn render_image_scale_options<V: 'static>(
    opts: &ToolOptions,
    get_opts: fn(&mut V) -> &mut ToolOptions,
    cx: &mut Context<V>,
) -> impl IntoElement {
    let scales = [
        (1.0_f32, "1× (72 DPI)"),
        (2.0_f32, "2× (144 DPI · Crisp)"),
        (3.0_f32, "3× (216 DPI · Print)"),
        (4.0_f32, "4× (288 DPI)"),
    ];
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(theme::ink())
                .child("Render scale"),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(scales.into_iter().enumerate().map(|(idx, (scale, label))| {
                    let selected = (opts.image_scale - scale).abs() < 0.01;
                    option_chip(
                        ("img-scale", idx),
                        label,
                        selected,
                        cx.listener(move |view, _, _, cx| {
                            get_opts(view).image_scale = scale;
                            cx.notify();
                        }),
                    )
                })),
        )
}

fn option_chip(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    selected: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let btn = Button::new(id).label(label).small().on_click(on_click);
    if selected {
        btn.primary()
    } else {
        btn.secondary()
    }
}

/// Parses 1-based inclusive page ranges like `"1-3, 5, 7-9"` into 0-based `PageRange`s.
pub fn parse_page_ranges(spec: &str, max_pages: Option<usize>) -> Result<Vec<PageRange>, String> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Err("Enter at least one page range (e.g. 1-3, 4-6).".into());
    }
    let mut ranges = Vec::new();
    for raw_part in trimmed.split(',') {
        let part = raw_part.trim();
        if part.is_empty() {
            return Err("Empty range between commas.".into());
        }
        let (start_1, end_1) = if let Some((left, right)) = part.split_once('-') {
            let a: usize = left
                .trim()
                .parse()
                .map_err(|_| format!("Invalid page number in '{part}'."))?;
            let b: usize = right
                .trim()
                .parse()
                .map_err(|_| format!("Invalid page number in '{part}'."))?;
            if a == 0 || b == 0 {
                return Err("Page numbers start at 1.".into());
            }
            if b < a {
                return Err(format!("Range '{part}' ends before it starts."));
            }
            (a, b)
        } else {
            let p: usize = part
                .parse()
                .map_err(|_| format!("Invalid page number '{part}'."))?;
            if p == 0 {
                return Err("Page numbers start at 1.".into());
            }
            (p, p)
        };

        if let Some(limit) = max_pages {
            if end_1 > limit {
                return Err(format!(
                    "Page {end_1} exceeds document page count ({limit})."
                ));
            }
        }
        ranges.push(PageRange {
            start: start_1 - 1,
            end: end_1 - 1,
        });
    }
    Ok(ranges)
}

/// Parses 1-based pages/ranges like `"1, 3-5"` into sorted, deduplicated 0-based page indices.
pub fn parse_page_list(spec: &str, max_pages: Option<usize>) -> Result<Vec<usize>, String> {
    let ranges = parse_page_ranges(spec, max_pages)?;
    let mut set = BTreeSet::new();
    for r in ranges {
        for p in r.start..=r.end {
            set.insert(p);
        }
    }
    Ok(set.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ranges_valid() {
        let r = parse_page_ranges("1-3, 5, 7-8", Some(10)).unwrap();
        assert_eq!(
            r,
            vec![
                PageRange { start: 0, end: 2 },
                PageRange { start: 4, end: 4 },
                PageRange { start: 6, end: 7 },
            ]
        );
    }

    #[test]
    fn parse_ranges_rejects_zero_and_out_of_bounds() {
        assert!(parse_page_ranges("0-2", None).is_err());
        assert!(parse_page_ranges("4-2", None).is_err());
        assert!(parse_page_ranges("1-5", Some(3)).is_err());
    }

    #[test]
    fn parse_page_list_dedupes_and_sorts() {
        let pages = parse_page_list("5, 1-3, 2", Some(6)).unwrap();
        assert_eq!(pages, vec![0, 1, 2, 4]);
    }
}
