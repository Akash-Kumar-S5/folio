//! LANE HOME (agy). Batch tool panel for every non-editor ToolKind.
pub mod options;
pub mod runner;

use crate::{
    app::{FolioApp, Navigate},
    catalog::ToolKind,
    home::record_recent_file,
    theme,
};
use gpui::{
    AppContext, Context, ExternalPaths, InteractiveElement, IntoElement, ParentElement,
    PathPromptOptions, Render, SharedString, StatefulInteractiveElement, Styled, Task, WeakEntity,
    Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    Disableable as _, Sizable as _,
    alert::Alert,
    button::{Button, ButtonVariants as _},
    progress::Progress,
    scroll::ScrollableElement as _,
};
use options::{ToolOptions, render_options_panel};
use runner::{
    ToolRunResult, default_output_for, format_bytes, is_pdf_path, outputs_to_directory,
    run_tool_blocking,
};
use std::{fs, path::PathBuf};

pub struct ToolView {
    pub app: WeakEntity<FolioApp>,
    pub kind: ToolKind,
    pub files: Vec<PathBuf>,
    options: ToolOptions,
    output_path: Option<PathBuf>,
    custom_output: bool,
    known_page_count: Option<usize>,
    running: bool,
    error: Option<SharedString>,
    result: Option<ToolRunResult>,
    picker_task: Option<Task<()>>,
    job_task: Option<Task<()>>,
    page_count_task: Option<Task<()>>,
}

impl ToolView {
    pub fn new(
        app: WeakEntity<FolioApp>,
        kind: ToolKind,
        files: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let options = ToolOptions::new(window, cx);
        if kind == ToolKind::Watermark {
            cx.subscribe(&options.watermark_opacity, |_, _, _, cx| cx.notify())
                .detach();
        }
        let mut view = Self {
            app,
            kind,
            files: Vec::new(),
            options,
            output_path: None,
            custom_output: false,
            known_page_count: None,
            running: false,
            error: None,
            result: None,
            picker_task: None,
            job_task: None,
            page_count_task: None,
        };
        if !files.is_empty() {
            view.add_files(files, window, cx);
        }
        view
    }

    fn go_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.job_task = None;
        self.picker_task = None;
        self.page_count_task = None;
        let _ = self.app.update(cx, |app, cx| {
            app.navigate(Navigate::Home, window, cx);
        });
    }

    fn add_files(&mut self, incoming: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        let accepted_exts = self.kind.accepts();
        let mut valid = Vec::new();
        let mut rejected = 0usize;

        for path in incoming {
            if !path.is_file() {
                rejected += 1;
                continue;
            }
            let ext_ok = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|ext| {
                    let lower = ext.to_ascii_lowercase();
                    accepted_exts.iter().any(|allowed| *allowed == lower)
                });
            if ext_ok {
                valid.push(path);
            } else {
                rejected += 1;
            }
        }

        if valid.is_empty() {
            if rejected > 0 {
                let exts = accepted_exts.join(", ");
                self.error = Some(
                    format!("{} accepts: .{exts}", self.kind.title()).into(),
                );
                cx.notify();
            }
            return;
        }

        if self.kind.opens_editor() {
            if let Some(path) = valid.into_iter().next() {
                record_recent_file(&path);
                let sign_mode = self.kind == ToolKind::Sign;
                let _ = self.app.update(cx, |app, cx| {
                    app.navigate(Navigate::OpenEditor { path, sign_mode }, window, cx);
                });
            }
            return;
        }

        self.error = if rejected > 0 {
            Some(
                format!(
                    "Skipped {rejected} unsupported file(s). Accepted: .{}",
                    accepted_exts.join(", .")
                )
                .into(),
            )
        } else {
            None
        };
        self.result = None;

        if self.kind.multi_input() {
            for p in valid {
                if !self.files.contains(&p) {
                    self.files.push(p);
                }
            }
        } else {
            self.files = vec![valid.into_iter().next().unwrap()];
        }

        if !self.custom_output {
            self.output_path = default_output_for(self.kind, &self.files);
        }

        self.refresh_page_count(cx);
        cx.notify();
    }

    fn refresh_page_count(&mut self, cx: &mut Context<Self>) {
        self.known_page_count = None;
        if !matches!(self.kind, ToolKind::Split | ToolKind::Rotate) {
            return;
        }
        let Some(first) = self.files.first().cloned() else {
            return;
        };
        self.page_count_task = Some(cx.spawn(async move |this, cx| {
            let count = cx
                .background_spawn(async move { folio_core::ops::page_count(&first).ok() })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.known_page_count = count;
                cx.notify();
            });
        }));
    }

    fn pick_input_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: self.kind.multi_input(),
            prompt: Some(format!("Select files for {}", self.kind.title()).into()),
        });
        self.picker_task = Some(cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let _ = this.update_in(cx, |view, window, cx| {
                view.add_files(paths, window, cx);
            });
        }));
    }

    fn pick_output_location(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if outputs_to_directory(self.kind) {
            let rx = cx.prompt_for_paths(PathPromptOptions {
                files: false,
                directories: true,
                multiple: false,
                prompt: Some("Choose output folder".into()),
            });
            self.picker_task = Some(cx.spawn_in(window, async move |this, cx| {
                let Ok(Ok(Some(paths))) = rx.await else {
                    return;
                };
                let Some(dir) = paths.into_iter().next() else {
                    return;
                };
                let _ = this.update(cx, |view, cx| {
                    view.output_path = Some(dir);
                    view.custom_output = true;
                    cx.notify();
                });
            }));
        } else {
            let current = self
                .output_path
                .clone()
                .or_else(|| default_output_for(self.kind, &self.files));
            let dir = current
                .as_ref()
                .and_then(|p| p.parent())
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("."));
            let suggested = current
                .as_ref()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .map(ToString::to_string);

            let rx = cx.prompt_for_new_path(&dir, suggested.as_deref());
            self.picker_task = Some(cx.spawn_in(window, async move |this, cx| {
                let Ok(Ok(Some(path))) = rx.await else {
                    return;
                };
                let _ = this.update(cx, |view, cx| {
                    view.output_path = Some(path);
                    view.custom_output = true;
                    cx.notify();
                });
            }));
        }
    }

    fn move_file(&mut self, idx: usize, delta: isize, cx: &mut Context<Self>) {
        let new_idx = idx as isize + delta;
        if new_idx < 0 || new_idx >= self.files.len() as isize {
            return;
        }
        self.files.swap(idx, new_idx as usize);
        if !self.custom_output {
            self.output_path = default_output_for(self.kind, &self.files);
        }
        self.result = None;
        cx.notify();
    }

    fn remove_file(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.files.len() {
            self.files.remove(idx);
            self.result = None;
            if self.files.is_empty() {
                self.known_page_count = None;
                if !self.custom_output {
                    self.output_path = None;
                }
            } else if !self.custom_output {
                self.output_path = default_output_for(self.kind, &self.files);
            }
            self.refresh_page_count(cx);
            cx.notify();
        }
    }

    fn clear_files(&mut self, cx: &mut Context<Self>) {
        self.files.clear();
        self.known_page_count = None;
        self.result = None;
        self.error = None;
        if !self.custom_output {
            self.output_path = None;
        }
        cx.notify();
    }

    #[cfg(test)]
    pub(crate) fn set_output_path_for_test(&mut self, path: PathBuf) {
        self.output_path = Some(path);
        self.custom_output = true;
    }

    #[cfg(test)]
    pub(crate) fn options_mut(&mut self) -> &mut ToolOptions {
        &mut self.options
    }

    #[cfg(test)]
    pub(crate) fn result(&self) -> Option<&ToolRunResult> {
        self.result.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn error(&self) -> Option<&SharedString> {
        self.error.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn is_running(&self) -> bool {
        self.running
    }

    pub(crate) fn run_tool(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.running {
            return;
        }
        if self.files.is_empty() {
            self.error = Some("Add at least one input file first.".into());
            cx.notify();
            return;
        }
        if self.kind == ToolKind::Merge && self.files.len() < 2 {
            self.error = Some("Add at least 2 PDF files to merge.".into());
            cx.notify();
            return;
        }

        let params = match self
            .options
            .build_params(self.kind, self.known_page_count, cx)
        {
            Ok(p) => p,
            Err(msg) => {
                self.error = Some(msg.into());
                cx.notify();
                return;
            }
        };

        let Some(output) = self
            .output_path
            .clone()
            .or_else(|| default_output_for(self.kind, &self.files))
        else {
            self.error = Some("Choose an output location.".into());
            cx.notify();
            return;
        };

        let inputs = self.files.clone();
        self.running = true;
        self.error = None;
        self.result = None;
        cx.notify();

        self.job_task = Some(cx.spawn_in(window, async move |this, cx| {
            let outcome = cx
                .background_spawn(async move { run_tool_blocking(params, inputs, output) })
                .await;

            let _ = this.update(cx, |view, cx| {
                view.running = false;
                match outcome {
                    Ok(res) => {
                        view.result = Some(res);
                        view.error = None;
                    }
                    Err(err) => {
                        view.error = Some(err.into());
                    }
                }
                cx.notify();
            });
        }));
    }

    fn open_pdf_in_folio(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        record_recent_file(&path);
        let _ = self.app.update(cx, |app, cx| {
            app.navigate(
                Navigate::OpenEditor {
                    path,
                    sign_mode: false,
                },
                window,
                cx,
            );
        });
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .h(px(theme::TOOLBAR_H + 8.0))
            .px_6()
            .bg(theme::surface_alt())
            .border_b_1()
            .border_color(theme::border())
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        Button::new("back-home")
                            .label("← Home")
                            .secondary()
                            .small()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.go_home(window, cx);
                            })),
                    )
                    .child(
                        div()
                            .w(px(32.))
                            .h(px(32.))
                            .rounded(px(8.))
                            .bg(theme::accent_soft())
                            .text_color(theme::accent())
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_base()
                            .font_weight(gpui::FontWeight::BOLD)
                            .child(self.kind.glyph()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme::ink())
                                    .child(self.kind.title()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme::ink_muted())
                                    .child(self.kind.blurb()),
                            ),
                    ),
            )
            .child(
                div()
                    .px_2p5()
                    .py_1()
                    .rounded(px(6.))
                    .bg(theme::surface())
                    .border_1()
                    .border_color(theme::border())
                    .text_xs()
                    .text_color(theme::ink_muted())
                    .child(format!(
                        "Accepts: .{}",
                        self.kind.accepts().join(", .")
                    )),
            )
    }

    fn render_editor_handoff(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let verb = if self.kind == ToolKind::Sign {
            "sign"
        } else {
            "edit"
        };
        div()
            .p_8()
            .rounded(px(theme::RADIUS + 2.0))
            .bg(theme::surface())
            .border_2()
            .border_dashed()
            .border_color(theme::border())
            .drag_over::<ExternalPaths>(|s, _, _, _| {
                s.border_color(theme::accent()).bg(theme::accent_soft())
            })
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.add_files(paths.paths().to_vec(), window, cx);
            }))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .child(
                div()
                    .text_lg()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme::ink())
                    .child(format!("Choose a PDF to {verb}")),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme::ink_muted())
                    .child("Drop a .pdf file here or pick one from Finder to open the Editor."),
            )
            .child(
                div()
                    .id("editor-handoff-pick")
                    .mt_1()
                    .px_5()
                    .py_2p5()
                    .rounded(px(theme::RADIUS))
                    .bg(theme::accent())
                    .text_color(gpui::white())
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.9))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.pick_input_files(window, cx);
                    }))
                    .child("Choose PDF"),
            )
    }

    fn render_file_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let multi = self.kind.multi_input();
        let add_label = if multi {
            "+ Add files"
        } else if self.files.is_empty() {
            "Choose file"
        } else {
            "Replace file"
        };
        let exts = self.kind.accepts().join(", .");

        div()
            .id("tool-files-panel")
            .p_4()
            .rounded(px(theme::RADIUS))
            .bg(theme::surface())
            .border_1()
            .border_color(theme::border())
            .drag_over::<ExternalPaths>(|s, _, _, _| {
                s.border_color(theme::accent()).bg(theme::accent_soft())
            })
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.add_files(paths.paths().to_vec(), window, cx);
            }))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme::ink_muted())
                                    .child(if multi { "INPUT FILES" } else { "INPUT FILE" }),
                            )
                            .when_some(self.known_page_count, |this, pages| {
                                this.child(
                                    div()
                                        .px_2()
                                        .py_0p5()
                                        .rounded(px(5.))
                                        .bg(theme::accent_soft())
                                        .text_xs()
                                        .text_color(theme::accent())
                                        .child(format!(
                                            "{pages} {}",
                                            if pages == 1 { "page" } else { "pages" }
                                        )),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(!self.files.is_empty(), |this| {
                                this.child(
                                    Button::new("clear-files")
                                        .label("Clear")
                                        .ghost()
                                        .xsmall()
                                        .disabled(self.running)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.clear_files(cx);
                                        })),
                                )
                            })
                            .child(
                                Button::new("add-files")
                                    .label(add_label)
                                    .secondary()
                                    .small()
                                    .disabled(self.running)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.pick_input_files(window, cx);
                                    })),
                            ),
                    ),
            )
            .child(if self.files.is_empty() {
                div()
                    .py_6()
                    .px_4()
                    .rounded(px(theme::RADIUS - 2.0))
                    .border_1()
                    .border_dashed()
                    .border_color(theme::border())
                    .bg(theme::bg())
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(theme::ink())
                            .child(if multi {
                                "Drop files here or click \"+ Add files\""
                            } else {
                                "Drop a file here or click \"Choose file\""
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::ink_muted())
                            .child(format!("Supported: .{exts}")),
                    )
                    .into_any_element()
            } else {
                let len = self.files.len();
                div()
                    .flex()
                    .flex_col()
                    .rounded(px(theme::RADIUS - 2.0))
                    .border_1()
                    .border_color(theme::border())
                    .overflow_hidden()
                    .children(self.files.iter().enumerate().map(|(idx, path)| {
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .map(ToString::to_string)
                            .unwrap_or_else(|| path.display().to_string());
                        let size_str = fs::metadata(path)
                            .map(|m| format_bytes(m.len()))
                            .unwrap_or_else(|_| "—".to_string());
                        let parent_str = path
                            .parent()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default();

                        div()
                            .id(("input-row", idx))
                            .px_3()
                            .py_2()
                            .when(idx > 0, |this| {
                                this.border_t_1().border_color(theme::border())
                            })
                            .bg(theme::bg())
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .min_w_0()
                                    .flex_1()
                                    .when(multi, |this| {
                                        this.child(
                                            div()
                                                .w(px(22.))
                                                .h(px(22.))
                                                .rounded(px(5.))
                                                .bg(theme::surface_alt())
                                                .text_xs()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(theme::ink_muted())
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(format!("{}", idx + 1)),
                                        )
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .min_w_0()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .text_color(theme::ink())
                                                    .truncate()
                                                    .child(name),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme::ink_muted())
                                                    .truncate()
                                                    .child(format!("{size_str} · {parent_str}")),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .when(multi, |this| {
                                        this.child(
                                            Button::new(("move-up", idx))
                                                .label("↑")
                                                .ghost()
                                                .xsmall()
                                                .disabled(self.running || idx == 0)
                                                .on_click(cx.listener(move |view, _, _, cx| {
                                                    view.move_file(idx, -1, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new(("move-down", idx))
                                                .label("↓")
                                                .ghost()
                                                .xsmall()
                                                .disabled(self.running || idx + 1 >= len)
                                                .on_click(cx.listener(move |view, _, _, cx| {
                                                    view.move_file(idx, 1, cx);
                                                })),
                                        )
                                    })
                                    .child(
                                        Button::new(("remove-file", idx))
                                            .label("×")
                                            .ghost()
                                            .xsmall()
                                            .disabled(self.running)
                                            .on_click(cx.listener(move |view, _, _, cx| {
                                                view.remove_file(idx, cx);
                                            })),
                                    ),
                            )
                    }))
                    .into_any_element()
            })
            .when(self.kind == ToolKind::Merge && self.files.len() == 1, |this| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(theme::ink_muted())
                        .child("Add at least one more PDF to merge. Use ↑ / ↓ to set page order."),
                )
            })
    }

    fn render_output_section(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_dir = outputs_to_directory(self.kind);
        let display_path = self
            .output_path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Defaults to the same folder as your first input file".into());

        div()
            .p_4()
            .rounded(px(theme::RADIUS))
            .bg(theme::surface())
            .border_1()
            .border_color(theme::border())
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme::ink_muted())
                            .child(if is_dir {
                                "OUTPUT FOLDER"
                            } else {
                                "OUTPUT FILE"
                            }),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(if self.output_path.is_some() {
                                theme::ink()
                            } else {
                                theme::ink_muted()
                            })
                            .truncate()
                            .child(display_path),
                    ),
            )
            .child(
                Button::new("change-output")
                    .label("Change…")
                    .secondary()
                    .small()
                    .disabled(self.running)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.pick_output_location(window, cx);
                    })),
            )
    }

    fn render_run_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let can_run = !self.running
            && !self.files.is_empty()
            && !(self.kind == ToolKind::Merge && self.files.len() < 2);

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::ink_muted())
                            .child("Runs locally on a background thread without blocking the UI."),
                    )
                    .child(
                        div()
                            .id("run-tool-btn")
                            .debug_selector(|| "run-tool-btn".into())
                            .px_5()
                            .py_2p5()
                            .rounded(px(theme::RADIUS))
                            .bg(if can_run {
                                theme::accent()
                            } else {
                                theme::surface_alt()
                            })
                            .text_color(if can_run {
                                gpui::white()
                            } else {
                                theme::ink_muted().into()
                            })
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .when(can_run, |this| {
                                this.cursor_pointer()
                                    .hover(|s| s.opacity(0.9))
                                    .on_click(cx.listener(|view, _, window, cx| {
                                        view.run_tool(window, cx);
                                    }))
                            })
                            .child(if self.running {
                                "Working…".to_string()
                            } else {
                                format!("Run {}", self.kind.title())
                            }),
                    ),
            )
            .when(self.running, |this| {
                this.child(
                    div()
                        .p_3()
                        .rounded(px(theme::RADIUS))
                        .bg(theme::surface())
                        .border_1()
                        .border_color(theme::border())
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme::ink_muted())
                                .child(format!("Processing {}…", self.kind.title())),
                        )
                        .child(Progress::new("tool-progress").loading(true).small()),
                )
            })
    }

    fn render_results(&self, res: &ToolRunResult, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Alert::success("tool-success", res.summary.clone()))
            .when(!res.outputs.is_empty(), |this| {
                this.child(
                    div()
                        .rounded(px(theme::RADIUS))
                        .bg(theme::surface())
                        .border_1()
                        .border_color(theme::border())
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .children(res.outputs.iter().enumerate().map(|(idx, path)| {
                            let name = path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .map(ToString::to_string)
                                .unwrap_or_else(|| path.display().to_string());
                            let size_str = fs::metadata(path)
                                .map(|m| format_bytes(m.len()))
                                .unwrap_or_default();
                            let parent_str = path
                                .parent()
                                .map(|p| p.display().to_string())
                                .unwrap_or_default();
                            let subtitle = if size_str.is_empty() {
                                parent_str
                            } else {
                                format!("{size_str} · {parent_str}")
                            };
                            let reveal_path = path.clone();
                            let open_path = path.clone();
                            let is_pdf = is_pdf_path(path);

                            div()
                                .id(("result-row", idx))
                                .px_4()
                                .py_2p5()
                                .when(idx > 0, |row| {
                                    row.border_t_1().border_color(theme::border())
                                })
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .min_w_0()
                                        .flex_1()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(theme::ink())
                                                .truncate()
                                                .child(name),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme::ink_muted())
                                                .truncate()
                                                .child(subtitle),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            Button::new(("reveal-out", idx))
                                                .label("Reveal in Finder")
                                                .secondary()
                                                .small()
                                                .on_click(move |_, _, cx| {
                                                    cx.reveal_path(&reveal_path);
                                                }),
                                        )
                                        .when(is_pdf, |actions| {
                                            actions.child(
                                                Button::new(("open-out", idx))
                                                    .label("Open in Folio")
                                                    .primary()
                                                    .small()
                                                    .on_click(cx.listener(
                                                        move |view, _, window, cx| {
                                                            view.open_pdf_in_folio(
                                                                open_path.clone(),
                                                                window,
                                                                cx,
                                                            );
                                                        },
                                                    )),
                                            )
                                        }),
                                )
                        })),
                )
            })
    }
}

impl Render for ToolView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(theme::bg())
            .flex()
            .flex_col()
            .child(self.render_header(cx))
            .child(
                div().flex_1().min_h_0().child(
                    div()
                        .id("tool-scroll")
                        .size_full()
                        .overflow_y_scrollbar()
                        .child(
                            div()
                                .w_full()
                                .max_w(px(820.))
                                .mx_auto()
                                .px_8()
                                .py_6()
                                .flex()
                                .flex_col()
                                .gap_4()
                                .when(self.kind.opens_editor(), |this| {
                                    this.child(self.render_editor_handoff(cx))
                                })
                                .when(!self.kind.opens_editor(), |this| {
                                    this.child(self.render_file_list(cx))
                                        .when_some(
                                            render_options_panel(
                                                self.kind,
                                                &self.options,
                                                |v: &mut Self| &mut v.options,
                                                cx,
                                            ),
                                            |this, panel| this.child(panel),
                                        )
                                        .child(self.render_output_section(cx))
                                        .child(self.render_run_bar(cx))
                                })
                                .when_some(self.error.clone(), |this, err| {
                                    this.child(Alert::error("tool-error", err).on_close(
                                        cx.listener(|view, _, _, cx| {
                                            view.error = None;
                                            cx.notify();
                                        }),
                                    ))
                                })
                                .when_some(self.result.as_ref(), |this, res| {
                                    this.child(self.render_results(res, cx))
                                }),
                        ),
                ),
            )
    }
}

#[cfg(test)]
mod tests;
