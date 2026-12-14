use super::{EditorView, Tool};
use crate::{app::Navigate, theme};
use folio_core::{Annotation, Color};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, PromptLevel,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

pub(super) fn with_temporary_pdf<T>(
    f: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
    with_temporary_pdf_in(&std::env::temp_dir(), f)
}

fn save_destination(path: &Path, current: &Path) -> Result<PathBuf, String> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            std::fs::canonicalize(path).map_err(|error| {
                format!(
                    "Could not resolve save destination {}: {error}",
                    path.display()
                )
            })
        }
        Ok(_) => Ok(path.to_path_buf()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound && path != current => {
            Ok(path.to_path_buf())
        }
        Err(error) => Err(format!(
            "Could not access save destination {}: {error}",
            path.display()
        )),
    }
}

fn with_temporary_pdf_in<T>(
    parent: &Path,
    f: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
    use std::os::unix::fs::DirBuilderExt;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = parent.join(format!(
        ".folio-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&dir)
        .map_err(|e| format!("Could not create temporary directory: {e}"))?;
    let path = dir.join("document.pdf");
    let result = f(&path);
    let cleanup = if path.exists() {
        std::fs::remove_file(&path)
    } else {
        Ok(())
    }
    .and_then(|_| std::fs::remove_dir(&dir));
    match (result, cleanup) {
        (_, Err(e)) => Err(format!(
            "Could not remove temporary PDF in {}: {e}",
            dir.display()
        )),
        (result, Ok(())) => result,
    }
}

impl EditorView {
    pub(super) fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let name = self
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let enabled = self.document.is_some();
        div()
            .w_full()
            .flex()
            .flex_col()
            .bg(theme::surface())
            .child(
                div()
                    .h(px(48.))
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        Button::new("home")
                            .label("Home")
                            .ghost()
                            .on_click(cx.listener(|this, _, window, cx| this.home(window, cx))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .px_2()
                            .child(format!("{name}{}", if self.dirty { " •" } else { "" })),
                    )
                    .child(
                        Button::new("minus")
                            .label("−")
                            .ghost()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.zoom = (this.zoom - 0.1).max(0.25);
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .w(px(52.))
                            .text_center()
                            .child(format!("{:.0}%", self.zoom * 100.)),
                    )
                    .child(Button::new("plus").label("+").ghost().on_click(cx.listener(
                        |this, _, _, cx| {
                            this.zoom = (this.zoom + 0.1).min(3.0);
                            cx.notify();
                        },
                    )))
                    .child(
                        Button::new("fit")
                            .label("Fit")
                            .ghost()
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(size) = this
                                    .document
                                    .as_ref()
                                    .and_then(|d| d.page_size(this.page).ok())
                                {
                                    let viewport = window.viewport_size();
                                    let width =
                                        (f32::from(viewport.width) - 228.).max(1.) / size.width;
                                    let height =
                                        (f32::from(viewport.height) - 180.).max(1.) / size.height;
                                    this.zoom = width.min(height).clamp(0.25, 3.0);
                                }

                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("undo")
                            .label("Undo")
                            .ghost()
                            .disabled(self.undo.is_empty() || self.text_edit.is_some())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.undo();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("redo")
                            .label("Redo")
                            .ghost()
                            .disabled(self.redo.is_empty() || self.text_edit.is_some())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.redo();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("save")
                            .label("Save")
                            .primary()
                            .disabled(!enabled)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let _ = this.save_to_current_path(cx);
                            })),
                    )
                    .child(
                        Button::new("save-as")
                            .label("Save As")
                            .ghost()
                            .disabled(!enabled)
                            .on_click(cx.listener(|this, _, window, cx| this.save_as(window, cx))),
                    ),
            )
            .child(
                div()
                    .id("modes")
                    .overflow_x_scroll()
                    .flex()
                    .gap_1()
                    .px_2()
                    .pb_2()
                    .child(
                        Button::new("paragraph-mode")
                            .label("Paragraph")
                            .debug_selector(|| "editor-paragraph-mode".to_string())
                            .small()
                            .disabled(
                                !enabled || self.tool != Tool::EditText || self.text_edit.is_some(),
                            )
                            .when(self.paragraph_mode, |b| b.primary())
                            .when(!self.paragraph_mode, |b| b.ghost())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.paragraph_mode = !this.paragraph_mode;
                                this.hovered_span = None;
                                cx.notify();
                            })),
                    )
                    .children(Tool::ALL.into_iter().map(|tool| {
                        Button::new(tool.label())
                            .label(tool.label())
                            .debug_selector(move || format!("editor-tool-{}", tool.label()))
                            .small()
                            .disabled(!enabled)
                            .when(self.tool == tool, |b| b.primary())
                            .when(self.tool != tool, |b| b.ghost())
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if tool == Tool::Image {
                                    this.pick_image(window, cx);
                                } else if tool == Tool::Sign {
                                    this.open_signature(window, cx);
                                } else {
                                    this.tool = tool;
                                    this.selected = None;
                                    this.hovered_span = None;
                                    cx.notify();
                                }
                            }))
                    })),
            )
    }

    pub(super) fn properties(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .h(px(38.))
            .px_3()
            .flex()
            .items_center()
            .gap_2()
            .bg(theme::surface_alt())
            .child("Colour")
            .children(
                [
                    (Color::BLACK, "Black"),
                    (Color::BLUE, "Blue"),
                    (Color::RED, "Red"),
                    (Color::YELLOW, "Yellow"),
                ]
                .into_iter()
                .map(|(color, label)| {
                    Button::new(label)
                        .label(label)
                        .small()
                        .ghost()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.color = color;
                            if let Some(i) = this.selected {
                                this.checkpoint();
                                super::state::set_color(&mut this.annotations[i], color);
                            }
                            cx.notify();
                        }))
                }),
            )
            .child(
                Button::new("font-down")
                    .label("A−")
                    .small()
                    .ghost()
                    .on_click(cx.listener(|this, _, _, cx| this.adjust_font(-1., cx))),
            )
            .child(format!("{:.0} pt", self.font_size))
            .child(
                Button::new("font-up")
                    .label("A+")
                    .small()
                    .ghost()
                    .on_click(cx.listener(|this, _, _, cx| this.adjust_font(1., cx))),
            )
            .child(
                Button::new("stroke-down")
                    .label("Stroke −")
                    .small()
                    .ghost()
                    .on_click(cx.listener(|this, _, _, cx| this.adjust_stroke(-0.5, cx))),
            )
            .child(format!("{:.1}", self.stroke_width))
            .child(
                Button::new("stroke-up")
                    .label("+")
                    .small()
                    .ghost()
                    .on_click(cx.listener(|this, _, _, cx| this.adjust_stroke(0.5, cx))),
            )
    }

    fn adjust_font(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.font_size = (self.font_size + delta).clamp(4., 144.);
        if let Some(i) = self.selected {
            if matches!(self.annotations[i], Annotation::Text { .. }) {
                self.checkpoint();
                if let Annotation::Text { font_size, .. } = &mut self.annotations[i] {
                    *font_size = self.font_size;
                }
            }
        }
        cx.notify();
    }

    fn adjust_stroke(&mut self, delta: f32, cx: &mut Context<Self>) {
        self.stroke_width = (self.stroke_width + delta).clamp(0.5, 20.);
        if let Some(i) = self.selected {
            if matches!(
                self.annotations[i],
                Annotation::Rect { .. }
                    | Annotation::Ellipse { .. }
                    | Annotation::Line { .. }
                    | Annotation::Ink { .. }
            ) {
                self.checkpoint();
                match &mut self.annotations[i] {
                    Annotation::Rect { width, .. }
                    | Annotation::Ellipse { width, .. }
                    | Annotation::Line { width, .. }
                    | Annotation::Ink { width, .. } => *width = self.stroke_width,
                    _ => {}
                }
            }
        }
        cx.notify();
    }

    fn home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_dirty() {
            let _ = self
                .app
                .update(cx, |app, cx| app.navigate(Navigate::Home, window, cx));
            return;
        }
        let answer = window.prompt(
            PromptLevel::Warning,
            "Discard unsaved changes?",
            Some("Your edits will be lost."),
            &["Discard", "Cancel"],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if matches!(answer.await, Ok(0)) {
                let _ = this.update_in(cx, |this, window, cx| {
                    let _ = this
                        .app
                        .update(cx, |app, cx| app.navigate(Navigate::Home, window, cx));
                });
            }
        })
        .detach();
    }

    pub(super) fn save_as(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.document.is_none() {
            return;
        }
        let name = self.path.file_stem().unwrap_or_default().to_string_lossy();
        let suggested = format!("{name}-edited.pdf");
        let parent = self.path.parent().unwrap_or(std::path::Path::new("."));
        let answer = cx.prompt_for_new_path(parent, Some(&suggested));
        cx.spawn_in(window, async move |this, cx| match answer.await {
            Ok(Ok(Some(path))) => {
                let _ = this.update_in(cx, |this, _, cx| {
                    let _ = this.save_to(path, cx);
                });
            }
            Ok(Ok(None)) => {}
            Ok(Err(e)) => {
                let _ = this.update_in(cx, |this, _, cx| {
                    this.error = Some(format!("Save dialog failed: {e}"));
                    cx.notify();
                });
            }
            Err(e) => {
                let _ = this.update_in(cx, |this, _, cx| {
                    this.error = Some(format!("Save dialog failed: {e}"));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn save_to_current_path(&mut self, cx: &mut Context<Self>) -> Result<(), String> {
        self.save_to(self.path.clone(), cx)
    }

    pub(super) fn save_to(&mut self, path: PathBuf, cx: &mut Context<Self>) -> Result<(), String> {
        let result = if self.text_edit.is_some()
            || self.signature.is_some()
            || self.pending_signature.is_some()
            || self.gesture.is_some()
            || self.image_bytes.is_some()
        {
            Err("Finish or cancel the current edit before saving.".into())
        } else if let Some(document) = self.document.as_ref() {
            save_destination(&path, &self.path).and_then(|destination| {
            let parent = destination
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            with_temporary_pdf_in(parent, |output| {
                use std::os::unix::fs::PermissionsExt;
                let (permissions, existing) = match std::fs::metadata(&destination) {
                    Ok(metadata) => {
                        if !metadata.is_file() {
                            return Err(format!(
                                "Save destination is not a regular file: {}",
                                path.display()
                            ));
                        }
                        if metadata.permissions().mode() & 0o222 == 0 {
                            return Err(format!(
                                "Save destination is read-only: {}",
                                path.display()
                            ));
                        }
                        std::fs::OpenOptions::new()
                            .write(true)
                            .open(&destination)
                            .map_err(|error| {
                                format!(
                                    "Save destination is not writable: {}: {error}",
                                    path.display()
                                )
                            })?;
                        (metadata.permissions(), true)
                    }
                    Err(e)
                        if e.kind() == std::io::ErrorKind::NotFound
                            && path != self.path
                            && destination == path =>
                    {
                        (std::fs::Permissions::from_mode(0o600), false)
                    }
                    Err(e) => return Err(e.to_string()),
                };
                document
                    .save_with_annotations(output, &self.annotations)
                    .map_err(|e| e.to_string())?;
                std::fs::set_permissions(output, permissions.clone()).map_err(|e| e.to_string())?;
                if existing {
                    use std::os::unix::fs::OpenOptionsExt;
                    let mut backup_name = path.as_os_str().to_os_string();
                    backup_name.push(".bak");
                    let backup = PathBuf::from(backup_name);
                    match std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .mode(0o600)
                        .open(&backup)
                    {
                        Ok(mut backup_file) => {
                            let copied = (|| -> Result<(), String> {
                                let mut source =
                                    std::fs::File::open(&destination).map_err(|e| e.to_string())?;
                                std::io::copy(&mut source, &mut backup_file)
                                    .map_err(|e| e.to_string())?;
                                backup_file
                                    .set_permissions(permissions)
                                    .map_err(|e| e.to_string())?;
                                backup_file.sync_all().map_err(|e| e.to_string())
                            })();
                            if let Err(error) = copied {
                                return match std::fs::remove_file(&backup) {
                                    Ok(()) => Err(format!("Could not create backup: {error}")),
                                    Err(cleanup) => Err(format!(
                                        "Could not create backup: {error}; could not remove incomplete backup: {cleanup}"
                                    )),
                                };
                            }
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                            if !std::fs::symlink_metadata(&backup)
                                .map_err(|e| e.to_string())?
                                .file_type()
                                .is_file()
                            {
                                return Err(format!(
                                    "Backup path is not a regular file: {}",
                                    backup.display()
                                ));
                            }
                        }
                        Err(error) => {
                            return Err(format!(
                                "Could not create backup {}: {error}",
                                backup.display()
                            ));
                        }
                    }
                }
                std::fs::rename(output, &destination).map_err(|e| e.to_string())
            })
            })
        } else {
            Err("No document open".into())
        };
        match &result {
            Ok(()) => {
                self.path = path;
                self.dirty = false;
                self.error = None;
            }
            Err(error) => self.error = Some(format!("Could not save PDF: {error}")),
        }
        cx.notify();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temporary_pdf_is_removed() {
        let mut saved_path = None;
        with_temporary_pdf(|path| {
            std::fs::write(path, b"example").map_err(|e| e.to_string())?;
            saved_path = Some(path.to_path_buf());
            Ok(())
        })
        .unwrap();
        assert!(!saved_path.unwrap().exists());
    }
}
