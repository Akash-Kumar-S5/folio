//! LANE HOME (agy). Batch tool panel for every non-editor ToolKind.
use crate::{app::FolioApp, catalog::ToolKind};
use gpui::{Context, IntoElement, ParentElement, Render, Styled, WeakEntity, Window, div};
use std::path::PathBuf;

pub struct ToolView {
    pub app: WeakEntity<FolioApp>,
    pub kind: ToolKind,
    pub files: Vec<PathBuf>,
}

impl ToolView {
    pub fn new(app: WeakEntity<FolioApp>, kind: ToolKind, files: Vec<PathBuf>, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self { app, kind, files }
    }
}

impl Render for ToolView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.kind.title())
    }
}
