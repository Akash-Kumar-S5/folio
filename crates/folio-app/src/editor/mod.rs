//! LANE EDITOR (copilot). The PDF editor screen. Split into submodules under editor/ as you like.
use crate::app::FolioApp;
use gpui::{Context, IntoElement, ParentElement, Render, Styled, WeakEntity, Window, div};
use std::path::PathBuf;

pub struct EditorView {
    pub app: WeakEntity<FolioApp>,
    pub path: PathBuf,
    pub sign_mode: bool,
}

impl EditorView {
    pub fn new(app: WeakEntity<FolioApp>, path: PathBuf, sign_mode: bool, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self { app, path, sign_mode }
    }
}

impl Render for EditorView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(format!("Editor: {}", self.path.display()))
    }
}
