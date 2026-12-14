//! Root view and navigation. OWNED BY THE ORCHESTRATOR.
//! Screens get a `WeakEntity<FolioApp>` and call `FolioApp::navigate`.
use crate::{catalog::ToolKind, editor::EditorView, home::HomeView, theme, tools::ToolView};
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    PathPromptOptions, PromptLevel, Render, Styled, Subscription, WeakEntity, Window, div,
};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Instant;

static STARTUP_AT: OnceLock<Instant> = OnceLock::new();

pub(crate) fn startup_trace(event: &str) {
    if std::env::var_os("FOLIO_STARTUP_TRACE").is_none() {
        return;
    }
    let start = STARTUP_AT.get_or_init(Instant::now);
    eprintln!(
        "[folio-startup] +{:.3}s {event}",
        start.elapsed().as_secs_f64()
    );
}

#[path = "find.rs"]
mod find;

#[derive(Clone, Debug)]
pub enum Navigate {
    Home,
    /// Open a PDF in the editor. `sign_mode` starts with the signature tool selected.
    OpenEditor {
        path: PathBuf,
        sign_mode: bool,
    },
    /// Open a batch tool panel, optionally pre-filled with files (e.g. dropped on its card).
    OpenTool {
        kind: ToolKind,
        files: Vec<PathBuf>,
    },
}

pub enum Screen {
    Home(Entity<HomeView>),
    Editor(Entity<EditorView>),
    Tool(Entity<ToolView>),
}

pub struct FolioApp {
    screen: Screen,
    window_title: String,
    editor_observer: Option<Subscription>,
    find_bar: Option<Entity<find::FindBar>>,
}

impl FolioApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        startup_trace("FolioApp::new begin");
        window.on_next_frame(|_, _| startup_trace("first window frame complete"));
        let weak = cx.entity().downgrade();
        let close_weak = weak.clone();
        window.on_window_should_close(cx, move |window, cx| {
            let _ = close_weak.update(cx, |app, cx| app.request_close(window, cx));
            false
        });
        window.set_window_title("Folio");
        // Follow the macOS light/dark appearance (or the user's saved choice) and re-theme on change.
        theme::sync(window, cx);
        cx.observe_window_appearance(window, |_, window, cx| {
            theme::sync(window, cx);
            cx.notify();
        })
        .detach();
        // `folio file.pdf` opens the editor; `folio --sign file.pdf` opens it in sign mode.
        let args: Vec<String> = std::env::args().skip(1).collect();
        if let Some(path) = args
            .iter()
            .find(|a| !a.starts_with("--"))
            .map(PathBuf::from)
        {
            if path.is_file() {
                let title = document_title(&path, false);
                window.set_window_title(&title);
                startup_trace("EditorView::new begin (argv PDF)");
                let editor = cx.new(|cx| EditorView::new(weak, path, false, window, cx));
                startup_trace("EditorView::new end (argv PDF)");
                let mut app = Self {
                    screen: Screen::Editor(editor),
                    window_title: title,
                    editor_observer: None,
                    find_bar: None,
                };
                let editor = match &app.screen {
                    Screen::Editor(editor) => Some(editor.clone()),
                    _ => None,
                };
                if let Some(editor) = editor {
                    app.track_editor(&editor, cx);
                }
                startup_trace("FolioApp::new end (editor)");
                return app;
            }
        }
        let home = cx.new(|cx| HomeView::new(weak, window, cx));
        startup_trace("FolioApp::new end (home)");
        Self {
            screen: Screen::Home(home),
            window_title: "Folio".into(),
            editor_observer: None,
            find_bar: None,
        }
    }

    fn track_editor(&mut self, editor: &Entity<EditorView>, cx: &mut Context<Self>) {
        let state = editor.read(cx);
        self.window_title = document_title(state.path(), state.is_dirty());
        self.editor_observer = Some(cx.observe(editor, |app, editor, cx| {
            let state = editor.read(cx);
            app.window_title = document_title(state.path(), state.is_dirty());
            cx.notify();
        }));
    }

    pub fn navigate(&mut self, to: Navigate, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_find_bar(cx);
        let weak: WeakEntity<FolioApp> = cx.entity().downgrade();
        self.screen = match to {
            Navigate::Home => {
                window.set_window_title("Folio");
                self.window_title = "Folio".into();
                self.editor_observer = None;
                Screen::Home(cx.new(|cx| HomeView::new(weak, window, cx)))
            }
            Navigate::OpenEditor { path, sign_mode } => {
                window.set_window_title(&document_title(&path, false));
                startup_trace("EditorView::new begin (navigation)");
                let editor = cx.new(|cx| EditorView::new(weak, path, sign_mode, window, cx));
                startup_trace("EditorView::new end (navigation)");
                self.track_editor(&editor, cx);
                Screen::Editor(editor)
            }
            Navigate::OpenTool { kind, files } => {
                self.window_title = kind.title().into();
                if kind.opens_editor() {
                    if let Some(path) = files.into_iter().next() {
                        let sign_mode = kind == ToolKind::Sign;
                        window.set_window_title(&document_title(&path, false));
                        let editor =
                            cx.new(|cx| EditorView::new(weak, path, sign_mode, window, cx));
                        self.track_editor(&editor, cx);
                        Screen::Editor(editor)
                    } else {
                        self.editor_observer = None;
                        Screen::Tool(cx.new(|cx| ToolView::new(weak, kind, vec![], window, cx)))
                    }
                } else {
                    self.editor_observer = None;
                    Screen::Tool(cx.new(|cx| ToolView::new(weak, kind, files, window, cx)))
                }
            }
        };
        cx.notify();
    }

    pub fn open_pdf(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if path.is_file()
            && path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
        {
            startup_trace("open_pdf event accepted");
            self.navigate(
                Navigate::OpenEditor {
                    path,
                    sign_mode: false,
                },
                window,
                cx,
            );
        }
    }

    fn open_pdf_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Open PDF to edit".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = answer.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            if !path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
            {
                return;
            }
            let _ = this.update_in(cx, |app, window, cx| {
                app.navigate(
                    Navigate::OpenEditor {
                        path,
                        sign_mode: false,
                    },
                    window,
                    cx,
                );
            });
        })
        .detach();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if modifiers.platform && key.eq_ignore_ascii_case("f") {
            self.open_find_bar(window, cx);
            cx.stop_propagation();
        } else if modifiers.platform && key.eq_ignore_ascii_case("o") {
            self.open_pdf_picker(window, cx);
            cx.stop_propagation();
        } else if modifiers.platform
            && (key.eq_ignore_ascii_case("w") || key.eq_ignore_ascii_case("q"))
        {
            self.request_close(window, cx);
            cx.stop_propagation();
        }
    }

    fn open_find_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Editor(editor) = &self.screen else {
            return;
        };
        let editor = editor.clone();
        if let Some(find_bar) = &self.find_bar {
            find_bar.update(cx, |bar, cx| bar.focus(window, cx));
            return;
        }
        let app = cx.entity().downgrade();
        let find_bar = cx.new(|cx| find::FindBar::new(app, editor.clone(), window, cx));
        editor.update(cx, |editor, cx| {
            editor.set_find_bar(Some(find_bar.clone().into()), cx)
        });
        self.find_bar = Some(find_bar);
        cx.notify();
    }

    fn clear_find_bar(&mut self, cx: &mut Context<Self>) {
        if self.find_bar.take().is_none() {
            return;
        }
        if let Screen::Editor(editor) = &self.screen {
            let _ = editor.update(cx, |editor, cx| {
                let _ = editor.set_search_highlights(Vec::new(), None, cx);
                editor.set_find_bar(None, cx);
            });
        }
        cx.notify();
    }

    fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = match &self.screen {
            Screen::Editor(editor) => Some(editor.clone()),
            Screen::Home(_) | Screen::Tool(_) => None,
        };
        let Some(editor) = editor else {
            window.remove_window();
            return;
        };
        if !editor.read(cx).is_dirty() {
            window.remove_window();
            return;
        }

        let answer = window.prompt(
            PromptLevel::Warning,
            "Save changes before closing?",
            Some("Your PDF has unsaved edits."),
            &["Save", "Don’t Save", "Cancel"],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let Ok(choice) = answer.await else {
                return;
            };
            match choice {
                0 => {
                    let saved = editor
                        .update_in(cx, |editor, _, cx| editor.save_to_current_path(cx).is_ok())
                        .unwrap_or(false);
                    if !saved {
                        return;
                    }
                }
                1 => {}
                _ => return,
            }
            let _ = this.update_in(cx, |_, window, _| window.remove_window());
        })
        .detach();
    }
}

pub(crate) fn document_title(path: &std::path::Path, edited: bool) -> String {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Untitled PDF");
    if edited {
        format!("{name} • — Folio")
    } else {
        format!("{name} — Folio")
    }
}

pub(crate) fn file_path_from_open_url(value: &str) -> Option<PathBuf> {
    let raw_path = if let Some(rest) = value.strip_prefix("file://") {
        rest.strip_prefix("localhost").unwrap_or(rest)
    } else if value.starts_with('/') {
        value
    } else {
        return None;
    };
    let encoded = raw_path.as_bytes();
    let mut decoded = Vec::with_capacity(encoded.len());
    let mut index = 0;
    while index < encoded.len() {
        if encoded[index] == b'%' && index + 2 < encoded.len() {
            let high = (encoded[index + 1] as char).to_digit(16)? as u8;
            let low = (encoded[index + 2] as char).to_digit(16)? as u8;
            decoded.push((high << 4) | low);
            index += 3;
        } else {
            decoded.push(encoded[index]);
            index += 1;
        }
    }
    let path = String::from_utf8(decoded).ok()?;
    let path = PathBuf::from(path);
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
        .then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_title_includes_file_name_and_edited_marker() {
        let path = PathBuf::from("/tmp/Quarterly Report.pdf");
        assert_eq!(document_title(&path, false), "Quarterly Report.pdf — Folio");
        assert_eq!(
            document_title(&path, true),
            "Quarterly Report.pdf • — Folio"
        );
    }

    #[test]
    fn open_url_decodes_pdf_path_and_rejects_other_schemes() {
        assert_eq!(
            file_path_from_open_url("file:///Users/ana/Quarterly%20Report.pdf"),
            Some(PathBuf::from("/Users/ana/Quarterly Report.pdf"))
        );
        assert_eq!(
            file_path_from_open_url("file://localhost/tmp/report%20final.PDF"),
            Some(PathBuf::from("/tmp/report final.PDF"))
        );
        assert_eq!(
            file_path_from_open_url("https://example.com/file.pdf"),
            None
        );
        assert_eq!(file_path_from_open_url("/tmp/file.txt"), None);
    }
}

impl Render for FolioApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        static FIRST_ROOT_RENDER: std::sync::atomic::AtomicBool =
            std::sync::atomic::AtomicBool::new(false);
        if FIRST_ROOT_RENDER
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::Relaxed,
                std::sync::atomic::Ordering::Relaxed,
            )
            .is_ok()
        {
            startup_trace("first root render begin");
        }
        if _window.window_title() != self.window_title {
            _window.set_window_title(&self.window_title);
        }
        let body = match &self.screen {
            Screen::Home(v) => v.clone().into_any_element(),
            Screen::Editor(v) => v.clone().into_any_element(),
            Screen::Tool(v) => v.clone().into_any_element(),
        };
        div()
            .size_full()
            .bg(theme::bg())
            .text_color(theme::ink())
            .child(body)
            .on_key_down(_cx.listener(Self::on_key_down))
    }
}
