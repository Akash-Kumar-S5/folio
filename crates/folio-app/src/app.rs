//! Root view and navigation. OWNED BY THE ORCHESTRATOR.
//! Screens get a `WeakEntity<FolioApp>` and call `FolioApp::navigate`.
use crate::{catalog::ToolKind, editor::EditorView, home::HomeView, theme, tools::ToolView};
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, WeakEntity, Window, div};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum Navigate {
    Home,
    /// Open a PDF in the editor. `sign_mode` starts with the signature tool selected.
    OpenEditor { path: PathBuf, sign_mode: bool },
    /// Open a batch tool panel, optionally pre-filled with files (e.g. dropped on its card).
    OpenTool { kind: ToolKind, files: Vec<PathBuf> },
}

pub enum Screen {
    Home(Entity<HomeView>),
    Editor(Entity<EditorView>),
    Tool(Entity<ToolView>),
}

pub struct FolioApp {
    screen: Screen,
}

impl FolioApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let weak = cx.entity().downgrade();
        // `folio file.pdf` opens the editor; `folio --sign file.pdf` opens it in sign mode.
        let args: Vec<String> = std::env::args().skip(1).collect();
        let sign_mode = args.iter().any(|a| a == "--sign");
        if let Some(path) = args.iter().find(|a| !a.starts_with("--")).map(PathBuf::from) {
            if path.is_file() {
                let editor = cx.new(|cx| EditorView::new(weak, path, sign_mode, window, cx));
                return Self { screen: Screen::Editor(editor) };
            }
        }
        let home = cx.new(|cx| HomeView::new(weak, window, cx));
        Self { screen: Screen::Home(home) }
    }

    pub fn navigate(&mut self, to: Navigate, window: &mut Window, cx: &mut Context<Self>) {
        let weak: WeakEntity<FolioApp> = cx.entity().downgrade();
        self.screen = match to {
            Navigate::Home => Screen::Home(cx.new(|cx| HomeView::new(weak, window, cx))),
            Navigate::OpenEditor { path, sign_mode } => {
                Screen::Editor(cx.new(|cx| EditorView::new(weak, path, sign_mode, window, cx)))
            }
            Navigate::OpenTool { kind, files } => {
                if kind.opens_editor() {
                    if let Some(path) = files.into_iter().next() {
                        let sign_mode = kind == ToolKind::Sign;
                        Screen::Editor(cx.new(|cx| EditorView::new(weak, path, sign_mode, window, cx)))
                    } else {
                        Screen::Tool(cx.new(|cx| ToolView::new(weak, kind, vec![], window, cx)))
                    }
                } else {
                    Screen::Tool(cx.new(|cx| ToolView::new(weak, kind, files, window, cx)))
                }
            }
        };
        cx.notify();
    }
}

impl Render for FolioApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.screen {
            Screen::Home(v) => v.clone().into_any_element(),
            Screen::Editor(v) => v.clone().into_any_element(),
            Screen::Tool(v) => v.clone().into_any_element(),
        };
        div().size_full().bg(theme::bg()).text_color(theme::ink()).child(body)
    }
}
