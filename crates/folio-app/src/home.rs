//! LANE HOME (agy). Home screen: hero, drop zone, open button, recent files, tools grid.
use crate::app::FolioApp;
use gpui::{Context, IntoElement, ParentElement, Render, Styled, WeakEntity, Window, div};

pub struct HomeView {
    pub app: WeakEntity<FolioApp>,
}

impl HomeView {
    pub fn new(app: WeakEntity<FolioApp>, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self { app }
    }
}

impl Render for HomeView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().items_center().justify_center().child("Home (lane HOME)")
    }
}
