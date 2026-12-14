use super::{EditorView, state};
use crate::theme;
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, img, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    scroll::{Scrollbar, ScrollbarMode},
};

#[derive(Clone, Copy)]
enum Operation {
    Rotate,
    Delete,
    Insert,
    Up,
    Down,
}

impl EditorView {
    pub(super) fn sidebar(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let count = self.document.as_ref().map_or(0, |d| d.page_count());
        let mut thumbnails = Vec::new();
        for page in 0..count {
            let size = self.document.as_ref().unwrap().page_size(page);
            let thumbnail = match (size, self.page_image(page, 0.25)) {
                (Ok(size), Ok(image)) => img(image)
                    .w(px(size.width * 0.2))
                    .h(px(size.height * 0.2))
                    .into_any_element(),
                (_, Err(error)) => div()
                    .text_color(theme::danger())
                    .child(error)
                    .into_any_element(),
                (Err(error), _) => div()
                    .text_color(theme::danger())
                    .child(error.to_string())
                    .into_any_element(),
            };
            thumbnails.push(
                div()
                    .id(("thumb", page))
                    .debug_selector(move || format!("editor-thumbnail-{page}"))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .p_2()
                    .gap_1()
                    .border_1()
                    .border_color(if self.page == page {
                        theme::accent()
                    } else {
                        theme::border()
                    })
                    .bg(theme::surface())
                    .child(thumbnail)
                    .child(format!("{}", page + 1))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        this.scroll.scroll_to_item(page);
                        cx.notify();
                    })),
            );
        }
        let button = |id, label, op, disabled| {
            Button::new(id)
                .label(label)
                .small()
                .ghost()
                .disabled(disabled)
                .on_click(cx.listener(move |this, _, _, cx| this.page_op(op, cx)))
        };
        div()
            .w(px(180.))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .relative()
            .bg(theme::surface_alt())
            .child(
                div()
                    .id("thumb-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.sidebar_scroll)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_2()
                    .child(div().flex_shrink_0().child("Pages"))
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .gap_1()
                            .child(button("rotate", "Rotate", Operation::Rotate, count == 0))
                            .child(button("delete", "Delete", Operation::Delete, count <= 1)),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .gap_1()
                            .child(button(
                                "insert",
                                "+ Blank",
                                Operation::Insert,
                                self.document.is_none(),
                            ))
                            .child(button(
                                "up",
                                "↑",
                                Operation::Up,
                                count == 0 || self.page == 0,
                            ))
                            .child(button(
                                "down",
                                "↓",
                                Operation::Down,
                                count == 0 || self.page + 1 >= count,
                            )),
                    )
                    .children(thumbnails),
            )
            .child(
                div().absolute().inset_0().child(
                    Scrollbar::vertical(&self.sidebar_scroll)
                        .id("sidebar-scrollbar")
                        .mode(ScrollbarMode::Always)
                        .viewport_from_layout(),
                ),
            )
    }

    fn page_op(&mut self, op: Operation, cx: &mut Context<Self>) {
        if self.text_edit.is_some() {
            self.error = Some("Finish or cancel the current text edit first.".into());
            cx.notify();
            return;
        }
        let page = self.page;
        let page_height = if matches!(op, Operation::Rotate) {
            match self
                .document
                .as_ref()
                .and_then(|doc| doc.page_size(page).ok())
            {
                Some(size) => size.height,
                None => {
                    self.error = Some("Could not read the page dimensions before rotating.".into());
                    cx.notify();
                    return;
                }
            }
        } else {
            0.0
        };
        let previous = match self.document_history() {
            Ok(value) => value,
            Err(error) => {
                self.error = Some(format!("Could not record page history: {error}"));
                cx.notify();
                return;
            }
        };
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let result = match op {
            Operation::Rotate => doc.rotate_page(page, 90),
            Operation::Delete => doc.delete_page(page),
            Operation::Insert => doc.insert_blank_page(page + 1),
            Operation::Up => doc.move_page(page, page - 1),
            Operation::Down => doc.move_page(page, page + 1),
        };
        if let Err(error) = result {
            self.error = Some(format!("Page operation failed: {error}"));
            cx.notify();
            return;
        }
        self.search_highlights.clear();
        self.active_search_highlight = None;
        match op {
            Operation::Delete => {
                self.annotations.retain(|a| a.page() != page);
                for a in &mut self.annotations {
                    if a.page() > page {
                        state::set_page(a, a.page() - 1);
                    }
                }
                self.page = page.min(doc.page_count().saturating_sub(1));
            }
            Operation::Insert => {
                for a in &mut self.annotations {
                    if a.page() > page {
                        state::set_page(a, a.page() + 1);
                    }
                }
                self.page += 1;
            }
            Operation::Up | Operation::Down => {
                let to = if matches!(op, Operation::Up) {
                    page - 1
                } else {
                    page + 1
                };
                for a in &mut self.annotations {
                    if a.page() == page {
                        state::set_page(a, to);
                    } else if a.page() == to {
                        state::set_page(a, page);
                    }
                }
                self.page = to;
            }
            Operation::Rotate => {
                for annotation in &mut self.annotations {
                    if annotation.page() == page {
                        state::rotate_clockwise(annotation, page_height);
                    }
                }
            }
        }
        self.cache.clear();
        self.cached_scales.clear();
        self.record_history(previous);
        self.selected = None;
        self.dirty = true;
        self.error = None;
        self.scroll.scroll_to_item(self.page);
        cx.notify();
    }
}
