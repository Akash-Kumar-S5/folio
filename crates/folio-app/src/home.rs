//! App start screen: open a PDF to edit, with recents and secondary tools.
use crate::{
    app::{FolioApp, Navigate},
    catalog::{ToolGroup, ToolKind},
    theme,
};
use gpui::{
    Context, ExternalPaths, InteractiveElement, IntoElement, MouseButton, ParentElement,
    PathPromptOptions, Render, SharedString, StatefulInteractiveElement, Styled, Task, WeakEntity,
    Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    Disableable as _, Sizable as _,
    alert::Alert,
    button::{Button, ButtonVariants as _},
    scroll::ScrollableElement as _,
};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_RECENT: usize = 12;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecentEntry {
    pub path: PathBuf,
    pub opened_at: u64,
}

impl RecentEntry {
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .and_then(|n| n.to_str())
            .map(ToString::to_string)
            .unwrap_or_else(|| self.path.display().to_string())
    }

    pub fn parent_display(&self) -> String {
        let Some(parent) = self.path.parent() else {
            return String::new();
        };
        let raw = parent.display().to_string();
        if let Some(home) = std::env::var_os("HOME") {
            let home_str = PathBuf::from(home).display().to_string();
            if let Some(rest) = raw.strip_prefix(&home_str) {
                return if rest.is_empty() {
                    "~".to_string()
                } else {
                    format!("~{rest}")
                };
            }
        }
        raw
    }
}

pub(crate) fn recent_json_path() -> Option<PathBuf> {
    #[cfg(test)]
    if let Some(override_path) = test_recent_override().lock().ok().and_then(|g| g.clone()) {
        return Some(override_path);
    }
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("Folio")
            .join("recent.json")
    })
}

#[cfg(test)]
fn test_recent_override() -> &'static std::sync::Mutex<Option<PathBuf>> {
    static OVERRIDE: std::sync::OnceLock<std::sync::Mutex<Option<PathBuf>>> =
        std::sync::OnceLock::new();
    OVERRIDE.get_or_init(|| std::sync::Mutex::new(None))
}

pub(crate) fn load_recent_files() -> Vec<RecentEntry> {
    let Some(path) = recent_json_path() else {
        return Vec::new();
    };
    let Ok(contents) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    parse_recent_json(&contents)
}

pub(crate) fn save_recent_files(entries: &[RecentEntry]) -> std::io::Result<()> {
    let Some(path) = recent_json_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serialize_recent_json(entries);
    fs::write(path, json)
}

pub(crate) fn record_recent_file(file: &Path) {
    let mut entries = load_recent_files();
    let canonical = fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    entries.retain(|entry| entry.path != canonical && entry.path != file);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    entries.insert(
        0,
        RecentEntry {
            path: canonical,
            opened_at: now,
        },
    );
    entries.truncate(MAX_RECENT);
    let _ = save_recent_files(&entries);
}

fn serialize_recent_json(entries: &[RecentEntry]) -> String {
    let mut out = String::from("[\n");
    for (idx, entry) in entries.iter().enumerate() {
        let escaped = escape_json_str(&entry.path.to_string_lossy());
        out.push_str(&format!(
            "  {{\"path\": \"{}\", \"opened_at\": {}}}",
            escaped, entry.opened_at
        ));
        if idx + 1 < entries.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("]\n");
    out
}

fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Minimal, dependency-free JSON parser for `recent.json`.
/// Accepts either `[{"path": "...", "opened_at": 123}, ...]` or `["...", ...]`.
fn parse_recent_json(input: &str) -> Vec<RecentEntry> {
    let bytes = input.as_bytes();
    let mut i = skip_ws(bytes, 0);
    if i >= bytes.len() || bytes[i] != b'[' {
        return Vec::new();
    }
    i += 1;
    let mut out = Vec::new();
    loop {
        i = skip_ws(bytes, i);
        if i >= bytes.len() || bytes[i] == b']' {
            break;
        }
        if bytes[i] == b',' {
            i += 1;
            continue;
        }
        if bytes[i] == b'"' {
            if let Some((s, next)) = parse_json_string(bytes, i) {
                if !s.is_empty() {
                    out.push(RecentEntry {
                        path: PathBuf::from(s),
                        opened_at: 0,
                    });
                }
                i = next;
            } else {
                break;
            }
        } else if bytes[i] == b'{' {
            if let Some((entry, next)) = parse_recent_object(bytes, i) {
                out.push(entry);
                i = next;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    out.truncate(MAX_RECENT);
    out
}

fn parse_recent_object(bytes: &[u8], start: usize) -> Option<(RecentEntry, usize)> {
    let mut i = start + 1;
    let mut path: Option<String> = None;
    let mut opened_at: u64 = 0;

    loop {
        i = skip_ws(bytes, i);
        if i >= bytes.len() {
            return None;
        }
        if bytes[i] == b'}' {
            i += 1;
            break;
        }
        if bytes[i] == b',' {
            i += 1;
            continue;
        }
        if bytes[i] != b'"' {
            return None;
        }
        let (key, next) = parse_json_string(bytes, i)?;
        i = skip_ws(bytes, next);
        if i >= bytes.len() || bytes[i] != b':' {
            return None;
        }
        i = skip_ws(bytes, i + 1);
        if i >= bytes.len() {
            return None;
        }
        if bytes[i] == b'"' {
            let (val, next_val) = parse_json_string(bytes, i)?;
            if key == "path" {
                path = Some(val);
            }
            i = next_val;
        } else if bytes[i].is_ascii_digit() {
            let mut end = i;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if key == "opened_at" {
                if let Ok(s) = std::str::from_utf8(&bytes[i..end]) {
                    opened_at = s.parse().unwrap_or(0);
                }
            }
            i = end;
        } else {
            // Skip unknown literal (true/false/null) until ',' or '}'
            while i < bytes.len() && bytes[i] != b',' && bytes[i] != b'}' {
                i += 1;
            }
        }
    }

    let path = path.filter(|p| !p.is_empty())?;
    Some((
        RecentEntry {
            path: PathBuf::from(path),
            opened_at,
        },
        i,
    ))
}

fn parse_json_string(bytes: &[u8], start: usize) -> Option<(String, usize)> {
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut i = start + 1;
    let mut out = String::new();
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Some((out, i + 1)),
            b'\\' => {
                i += 1;
                if i >= bytes.len() {
                    return None;
                }
                match bytes[i] {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if i + 4 >= bytes.len() {
                            return None;
                        }
                        let hex = std::str::from_utf8(&bytes[i + 1..i + 5]).ok()?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                        i += 4;
                    }
                    other => out.push(other as char),
                }
                i += 1;
            }
            _ => {
                let s = std::str::from_utf8(&bytes[i..]).ok()?;
                let ch = s.chars().next()?;
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    None
}

fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn filter_accepted_files(paths: &[PathBuf], accepted_exts: &[&str]) -> Vec<PathBuf> {
    paths
        .iter()
        .filter(|path| {
            if !path.is_file() {
                return false;
            }
            let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
                return false;
            };
            let ext_lower = ext.to_ascii_lowercase();
            accepted_exts.iter().any(|allowed| *allowed == ext_lower)
        })
        .cloned()
        .collect()
}

pub struct HomeView {
    pub app: WeakEntity<FolioApp>,
    recent: Vec<RecentEntry>,
    banner_error: Option<SharedString>,
    picker_task: Option<Task<()>>,
    show_more_tools: bool,
}

impl HomeView {
    pub fn new(app: WeakEntity<FolioApp>, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            app,
            recent: load_recent_files(),
            banner_error: None,
            picker_task: None,
            show_more_tools: false,
        }
    }

    fn open_pdf_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.banner_error = None;
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Open PDF".into()),
        });
        self.picker_task = Some(cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update_in(cx, |view, window, cx| {
                view.open_pdf_in_editor(path, false, window, cx);
            });
        }));
    }

    fn open_pdf_in_editor(
        &mut self,
        path: PathBuf,
        sign_mode: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !path.exists() {
            self.banner_error = Some(format!("File not found: {}", path.display()).into());
            cx.notify();
            return;
        }
        let is_pdf = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
        if !is_pdf {
            self.banner_error = Some("Please choose a PDF file to edit.".into());
            cx.notify();
            return;
        }
        self.banner_error = None;
        record_recent_file(&path);
        self.recent = load_recent_files();
        let _ = self.app.update(cx, |app, cx| {
            app.navigate(Navigate::OpenEditor { path, sign_mode }, window, cx);
        });
    }

    fn handle_hero_drop(
        &mut self,
        paths: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pdfs = filter_accepted_files(paths.paths(), &["pdf"]);
        if let Some(first) = pdfs.into_iter().next() {
            self.open_pdf_in_editor(first, false, window, cx);
        } else {
            self.banner_error = Some("Drop a PDF file here to edit it.".into());
            cx.notify();
        }
    }

    fn open_tool(&mut self, kind: ToolKind, window: &mut Window, cx: &mut Context<Self>) {
        self.banner_error = None;
        let _ = self.app.update(cx, |app, cx| {
            app.navigate(
                Navigate::OpenTool {
                    kind,
                    files: Vec::new(),
                },
                window,
                cx,
            );
        });
    }

    fn handle_tool_drop(
        &mut self,
        kind: ToolKind,
        paths: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut accepted = filter_accepted_files(paths.paths(), kind.accepts());
        if accepted.is_empty() {
            let exts = kind.accepts().join(", ");
            self.banner_error = Some(format!("{} accepts: .{exts}", kind.title()).into());
            cx.notify();
            return;
        }
        if !kind.multi_input() {
            accepted.truncate(1);
        }
        if kind.opens_editor() {
            if let Some(first) = accepted.first() {
                record_recent_file(first);
                self.recent = load_recent_files();
            }
        }
        self.banner_error = None;
        let _ = self.app.update(cx, |app, cx| {
            app.navigate(
                Navigate::OpenTool {
                    kind,
                    files: accepted,
                },
                window,
                cx,
            );
        });
    }

    fn remove_recent(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.recent.len() {
            self.recent.remove(idx);
            let _ = save_recent_files(&self.recent);
            cx.notify();
        }
    }

    fn clear_recent(&mut self, cx: &mut Context<Self>) {
        self.recent.clear();
        let _ = save_recent_files(&self.recent);
        cx.notify();
    }

    /// System / Light / Dark segmented switch. System (the default) follows macOS.
    fn render_appearance_switch(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = theme::pref();
        div()
            .id("appearance-switch")
            .debug_selector(|| "appearance-switch".into())
            .flex()
            .items_center()
            .p(px(2.))
            .gap(px(2.))
            .rounded_full()
            .bg(theme::surface_alt())
            .border_1()
            .border_color(theme::border())
            .children(theme::AppearancePref::ALL.into_iter().map(|pref| {
                let selected = pref == current;
                div()
                    .id(SharedString::from(format!("appearance-{}", pref.label())))
                    .px_2p5()
                    .py(px(3.))
                    .rounded_full()
                    .text_xs()
                    .cursor_pointer()
                    .when(selected, |el| {
                        el.bg(theme::surface())
                            .text_color(theme::ink())
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                    })
                    .when(!selected, |el| {
                        el.text_color(theme::ink_muted())
                            .hover(|style| style.text_color(theme::ink()))
                    })
                    .on_click(cx.listener(move |_, _, window, cx| {
                        theme::set_pref(pref, window, cx);
                        cx.notify();
                    }))
                    .child(pref.label())
            }))
    }

    fn render_hero(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .child(
                                div()
                                    .w(px(30.))
                                    .h(px(30.))
                                    .rounded(px(8.))
                                    .bg(theme::accent())
                                    .text_color(gpui::white())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .child("F"),
                            )
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme::ink())
                                    .child("Folio"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(self.render_appearance_switch(cx))
                            .child(
                                div()
                                    .px_3()
                                    .py_1()
                                    .rounded_full()
                                    .bg(theme::surface_alt())
                                    .border_1()
                                    .border_color(theme::border())
                                    .text_xs()
                                    .text_color(theme::ink_muted())
                                    .child("PDF editing on your Mac"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .text_3xl()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::ink())
                            .child("Open a PDF to edit"),
                    )
                    .child(
                        div()
                            .text_base()
                            .text_color(theme::ink_muted())
                            .child(
                                "Drop a PDF below or choose one from your files. Your document stays on this Mac.",
                            ),
                    ),
            )
            .child(
                div()
                    .id("hero-drop-zone")
                    .debug_selector(|| "hero-drop-zone".into())
                    .w_full()
                    .py_8()
                    .px_6()
                    .rounded(px(theme::RADIUS + 4.0))
                    .bg(theme::surface())
                    .border_2()
                    .border_dashed()
                    .border_color(theme::border())
                    .hover(|s| s.border_color(theme::accent()))
                    .drag_over::<ExternalPaths>(|s, _, _, _| {
                        s.border_color(theme::accent()).bg(theme::accent_soft())
                    })
                    .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                        this.handle_hero_drop(paths, window, cx);
                    }))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(
                        div()
                            .w(px(48.))
                            .h(px(48.))
                            .rounded_full()
                            .bg(theme::accent_soft())
                            .text_color(theme::accent())
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xl()
                            .font_weight(gpui::FontWeight::BOLD)
                            .child("↓"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme::ink())
                                    .child("Drop a PDF here to start editing"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(theme::ink_muted())
                                    .child("Open it directly in Edit text mode"),
                            ),
                    )
                    .child(
                        div()
                            .id("open-pdf-btn")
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
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_pdf_picker(window, cx);
                            }))
                            .child("Open"),
                    ),
            )
    }

    fn render_recent(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2p5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme::ink_muted())
                            .child("RECENT FILES"),
                    )
                    .when(!self.recent.is_empty(), |this| {
                        this.child(
                            Button::new("clear-recent")
                                .label("Clear")
                                .ghost()
                                .xsmall()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_recent(cx);
                                })),
                        )
                    }),
            )
            .child(if self.recent.is_empty() {
                div()
                    .px_4()
                    .py_3()
                    .rounded(px(theme::RADIUS))
                    .bg(theme::surface_alt())
                    .border_1()
                    .border_color(theme::border())
                    .text_sm()
                    .text_color(theme::ink_muted())
                    .child("No recent PDFs yet. Open or drop a PDF above to get started.")
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .rounded(px(theme::RADIUS))
                    .bg(theme::surface())
                    .border_1()
                    .border_color(theme::border())
                    .overflow_hidden()
                    .children(self.recent.iter().enumerate().map(|(idx, entry)| {
                        let exists = entry.path.exists();
                        let path_for_open = entry.path.clone();
                        let path_for_reveal = entry.path.clone();
                        div()
                            .id(("recent-row", idx))
                            .px_3p5()
                            .py_2()
                            .when(idx > 0, |this| {
                                this.border_t_1().border_color(theme::border())
                            })
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .hover(|s| s.bg(theme::surface_alt()))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_pdf_in_editor(path_for_open.clone(), false, window, cx);
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .min_w_0()
                                    .flex_1()
                                    .child(
                                        div()
                                            .px_1p5()
                                            .py_0p5()
                                            .rounded(px(5.))
                                            .bg(theme::accent_soft())
                                            .text_color(theme::accent())
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .child("PDF"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .min_w_0()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .text_color(if exists {
                                                        theme::ink()
                                                    } else {
                                                        theme::ink_muted()
                                                    })
                                                    .truncate()
                                                    .child(entry.name()),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme::ink_muted())
                                                    .truncate()
                                                    .child(entry.parent_display()),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .when(!exists, |this| {
                                        this.child(
                                            div()
                                                .px_2()
                                                .py_0p5()
                                                .rounded(px(5.))
                                                .bg(theme::surface_alt())
                                                .text_xs()
                                                .text_color(theme::danger())
                                                .child("Missing"),
                                        )
                                    })
                                    .child(
                                        Button::new(("recent-reveal", idx))
                                            .label("Reveal")
                                            .ghost()
                                            .xsmall()
                                            .disabled(!exists)
                                            .on_click(move |_, _, cx| {
                                                cx.reveal_path(&path_for_reveal);
                                            }),
                                    )
                                    .child(
                                        Button::new(("recent-remove", idx))
                                            .label("×")
                                            .ghost()
                                            .xsmall()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.remove_recent(idx, cx);
                                            })),
                                    ),
                            )
                    }))
                    .into_any_element()
            })
    }

    fn render_tool_group(
        &self,
        title: &'static str,
        group: ToolGroup,
        cols: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tools: Vec<ToolKind> = ToolKind::ALL
            .iter()
            .copied()
            .filter(|t| t.group() == group)
            .collect();

        let mut cards = Vec::with_capacity(tools.len());
        for kind in tools {
            cards.push(self.render_tool_card(kind, cx));
        }

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme::ink_muted())
                    .child(title),
            )
            .child(div().grid().grid_cols(cols as u16).gap_3().children(cards))
    }

    fn render_tool_card(&self, kind: ToolKind, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let accepts_label = {
            let exts = kind
                .accepts()
                .iter()
                .take(3)
                .map(|e| e.to_ascii_uppercase())
                .collect::<Vec<_>>()
                .join(" · ");
            if kind.accepts().len() > 3 {
                format!("{exts} +")
            } else {
                exts
            }
        };

        div()
            .id(("tool-card", kind as usize))
            .debug_selector(move || format!("tool-card-{}", kind as usize).into())
            .p_4()
            .rounded(px(theme::RADIUS))
            .bg(theme::surface())
            .border_1()
            .border_color(theme::border())
            .cursor_pointer()
            .hover(|s| s.border_color(theme::accent()).bg(theme::surface()))
            .drag_over::<ExternalPaths>(|s, _, _, _| {
                s.border_color(theme::accent()).bg(theme::accent_soft())
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_tool(kind, window, cx);
            }))
            .on_drop(cx.listener(move |this, paths: &ExternalPaths, window, cx| {
                this.handle_tool_drop(kind, paths, window, cx);
            }))
            .flex()
            .flex_col()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .w(px(36.))
                            .h(px(36.))
                            .rounded(px(8.))
                            .bg(theme::accent_soft())
                            .text_color(theme::accent())
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_base()
                            .font_weight(gpui::FontWeight::BOLD)
                            .child(kind.glyph()),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .rounded(px(6.))
                            .bg(theme::surface_alt())
                            .text_xs()
                            .text_color(theme::ink_muted())
                            .child(accepts_label),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_base()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme::ink())
                            .child(kind.title()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::ink_muted())
                            .child(kind.blurb()),
                    ),
            )
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport_w: f32 = window.viewport_size().width.into();
        let cols = if viewport_w < 680.0 {
            1
        } else if viewport_w < 980.0 {
            2
        } else {
            3
        };

        div().size_full().bg(theme::bg()).flex().flex_col().child(
            div().flex_1().min_h_0().child(
                div()
                    .id("home-scroll")
                    .size_full()
                    .overflow_y_scrollbar()
                    .child(
                        div()
                            .w_full()
                            .max_w(px(1080.))
                            .mx_auto()
                            .px_8()
                            .py_7()
                            .flex()
                            .flex_col()
                            .gap_7()
                            .child(self.render_hero(cx))
                            .when_some(self.banner_error.clone(), |this, err| {
                                this.child(Alert::error("home-error", err).on_close(cx.listener(
                                    |view, _, _, cx| {
                                        view.banner_error = None;
                                        cx.notify();
                                    },
                                )))
                            })
                            .child(self.render_recent(cx))
                            .child(
                                div()
                                    .id("more-tools-link")
                                    .debug_selector(|| "more-tools-link".into())
                                    .py_2()
                                    .text_sm()
                                    .text_color(theme::accent())
                                    .cursor_pointer()
                                    .hover(|style| style.opacity(0.78))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_more_tools = !this.show_more_tools;
                                        cx.notify();
                                    }))
                                    .child(if self.show_more_tools {
                                        "Hide more tools ↑"
                                    } else {
                                        "More tools ↓"
                                    }),
                            )
                            .when(self.show_more_tools, |this| {
                                this.child(self.render_tool_group(
                                    "EDIT & SIGN",
                                    ToolGroup::Edit,
                                    cols,
                                    cx,
                                ))
                                .child(self.render_tool_group(
                                    "CONVERT",
                                    ToolGroup::Convert,
                                    cols,
                                    cx,
                                ))
                                .child(self.render_tool_group(
                                    "ORGANIZE & OPTIMIZE",
                                    ToolGroup::Organize,
                                    cols,
                                    cx,
                                ))
                            }),
                    ),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_json_roundtrip() {
        let entries = vec![
            RecentEntry {
                path: PathBuf::from("/Users/test/Documents/My \"File\".pdf"),
                opened_at: 1730000000,
            },
            RecentEntry {
                path: PathBuf::from("/tmp/sample\\copy.pdf"),
                opened_at: 1730000100,
            },
        ];
        let json = serialize_recent_json(&entries);
        let parsed = parse_recent_json(&json);
        assert_eq!(parsed, entries);
    }

    #[test]
    fn recent_json_parses_string_array() {
        let raw = r#"["/tmp/a.pdf", "/tmp/b.pdf"]"#;
        let parsed = parse_recent_json(raw);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].path, PathBuf::from("/tmp/a.pdf"));
        assert_eq!(parsed[1].path, PathBuf::from("/tmp/b.pdf"));
    }

    #[gpui::test]
    fn hero_drop_pdf_navigates_to_editor(cx: &mut gpui::TestAppContext) {
        use gpui::{AppContext as _, FileDropEvent, Modifiers};
        use gpui_component::Root;

        let tmp_dir =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/folio-home-tests");
        let _ = fs::create_dir_all(&tmp_dir);
        let recent_override = tmp_dir.join("recent.json");
        let _ = fs::remove_file(&recent_override);
        *test_recent_override().lock().unwrap() = Some(recent_override.clone());

        let sample_pdf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/sample.pdf")
            .canonicalize()
            .expect("fixtures/sample.pdf exists");

        cx.update(gpui_component::init);

        let (_, cx) = cx.add_window_view(|window, cx| {
            let app = cx.new(|cx| FolioApp::new(window, cx));
            Root::new(app, window, cx)
        });

        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("tool-card-0").is_none());
        let more_tools = cx
            .debug_bounds("more-tools-link")
            .expect("More tools link should be visible");
        cx.simulate_click(more_tools.center(), Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            cx.debug_bounds("tool-card-0").is_some(),
            "More tools should reveal the secondary tool cards"
        );
        let drop_bounds = cx
            .debug_bounds("hero-drop-zone")
            .expect("HomeView hero-drop-zone should be rendered");
        let drop_pos = drop_bounds.center();

        let mut dropped_paths = ExternalPaths::default();
        dropped_paths.0.push(sample_pdf.clone());

        cx.simulate_event(FileDropEvent::Entered {
            position: drop_pos,
            paths: dropped_paths,
        });
        cx.simulate_event(FileDropEvent::Submit { position: drop_pos });
        cx.simulate_event(FileDropEvent::Ended);
        cx.run_until_parked();

        cx.update(|window, cx| window.draw(cx).clear(cx));

        assert!(
            cx.debug_bounds("hero-drop-zone").is_none(),
            "dropping a PDF on HomeView should navigate away from Home to Editor"
        );
        cx.update(|window, cx| {
            assert!(
                window.focused(cx).is_some(),
                "EditorView should focus its handle after Home navigates to OpenEditor"
            );
        });

        let entries = load_recent_files();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, sample_pdf);
        cx.simulate_keystrokes("cmd-o");
        assert!(
            cx.did_prompt_for_paths(),
            "Cmd+O should open the PDF picker"
        );
        *test_recent_override().lock().unwrap() = None;
    }
}
