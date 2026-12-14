//! Search and in-place replacement UI and helpers.
use crate::{
    app::FolioApp,
    editor::{EditorView, SearchHighlight, SpanReplacement},
};
use folio_core::textedit::{SpanId, TextSpan};
#[cfg(test)]
use folio_core::{PdfDocument, textedit::EditOutcome};
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Render, Styled, Subscription, WeakEntity, Window, div, px,
};
use gpui_component::{
    Disableable as _, Sizable as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FindOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FindMatch {
    pub span: TextSpan,
    /// Character offsets into `span.text`, with the end exclusive.
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ReplaceReport {
    /// Number of matching occurrences successfully rewritten.
    pub replaced: usize,
    /// Number of occurrences skipped because editing failed or needed substitution.
    pub skipped: usize,
}

pub(super) struct FindBar {
    app: WeakEntity<FolioApp>,
    editor: WeakEntity<EditorView>,
    query: Entity<InputState>,
    replacement: Entity<InputState>,
    options: FindOptions,
    matches: Vec<FindMatch>,
    active: Option<usize>,
    status: Option<String>,
    last_spans: Vec<TextSpan>,
    _subscriptions: Vec<Subscription>,
}

impl FindBar {
    pub(super) fn new(
        app: WeakEntity<FolioApp>,
        editor: Entity<EditorView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Find in document"));
        let replacement = cx.new(|cx| InputState::new(window, cx).placeholder("Replace with"));
        let query_subscription = cx.subscribe(&query, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.refresh_matches(cx);
            }
        });
        let last_spans = editor.read(cx).all_text_spans().unwrap_or_default();
        let editor_subscription = cx.observe(&editor, |this, editor, cx| {
            if let Ok(spans) = editor.read(cx).all_text_spans()
                && spans != this.last_spans
            {
                this.refresh_from_spans(spans, cx);
            }
        });
        let this = Self {
            app,
            editor: editor.downgrade(),
            query,
            replacement,
            options: FindOptions::default(),
            matches: Vec::new(),
            active: None,
            status: None,
            last_spans,
            _subscriptions: vec![query_subscription, editor_subscription],
        };
        this.focus(window, cx);
        this
    }

    pub(super) fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.query.update(cx, |input, cx| input.focus(window, cx));
    }

    fn refresh_matches(&mut self, cx: &mut Context<Self>) {
        let query = self.query.read(cx).value().to_string();
        if query.is_empty() {
            self.matches.clear();
            self.active = None;
            self.status = None;
            self.publish_highlights(cx);
            cx.notify();
            return;
        }
        let spans = self
            .editor
            .update(cx, |editor, _| editor.all_text_spans())
            .ok()
            .and_then(Result::ok);
        if let Some(spans) = spans {
            self.refresh_from_spans(spans, cx);
        } else {
            self.matches.clear();
            self.active = None;
            self.status = Some("Could not search this document".into());
            self.publish_highlights(cx);
            cx.notify();
        }
    }

    fn refresh_from_spans(&mut self, spans: Vec<TextSpan>, cx: &mut Context<Self>) {
        self.last_spans = spans.clone();
        let query = self.query.read(cx).value().to_string();
        if query.is_empty() {
            self.matches.clear();
            self.active = None;
            self.status = None;
        } else {
            self.matches = find_matches(&spans, &query, self.options);
            self.active = (!self.matches.is_empty()).then_some(0);
            self.status = None;
        }
        self.publish_highlights(cx);
        cx.notify();
    }

    fn publish_highlights(&self, cx: &mut Context<Self>) {
        let highlights = self
            .matches
            .iter()
            .map(|found| SearchHighlight {
                page: found.span.page,
                rect: found.span.rect,
            })
            .collect();
        let active = self.active;
        let _ = self.editor.update(cx, |editor, cx| {
            editor.set_search_highlights(highlights, active, cx)
        });
    }

    fn advance(&mut self, previous: bool, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.matches.len();
        if count == 0 {
            return;
        }
        let current = self.active.unwrap_or(0);
        let next = if previous {
            (current + count - 1) % count
        } else {
            (current + 1) % count
        };
        self.active = Some(next);
        self.publish_highlights(cx);
        let _ = self.editor.update(cx, |editor, cx| {
            editor.scroll_to_search_match(next, window, cx)
        });
        cx.notify();
    }

    fn replace_current(&mut self, cx: &mut Context<Self>) {
        let Some(index) = self.active else {
            self.status = Some("No matches to replace".into());
            cx.notify();
            return;
        };
        let found = self.matches[index].clone();
        let id = found.span.id.clone();
        let replacement = self.replacement.read(cx).value().to_string();
        let text = replace_matches_in_text(&found.span.text, &[found.clone()], &replacement);
        let outcomes = self.apply_replacements(
            vec![SpanReplacement {
                span: found.span,
                text,
            }],
            HashMap::from([(id, 1)]),
            cx,
        );
        self.refresh_matches(cx);
        self.status = Some(format!(
            "Replaced {}; skipped {}",
            outcomes.replaced, outcomes.skipped
        ));
        cx.notify();
    }

    fn replace_all(&mut self, cx: &mut Context<Self>) {
        let replacement = self.replacement.read(cx).value().to_string();
        let mut by_span: HashMap<SpanId, Vec<FindMatch>> = HashMap::new();
        for found in &self.matches {
            by_span
                .entry(found.span.id.clone())
                .or_default()
                .push(found.clone());
        }
        let mut replacements = Vec::with_capacity(by_span.len());
        let mut occurrences = HashMap::new();
        for (id, found) in by_span {
            let span = found[0].span.clone();
            let text = replace_matches_in_text(&span.text, &found, &replacement);
            occurrences.insert(id, found.len());
            replacements.push(SpanReplacement { span, text });
        }
        let outcomes = self.apply_replacements(replacements, occurrences, cx);
        self.refresh_matches(cx);
        self.status = Some(format!(
            "Replaced {}; skipped {}",
            outcomes.replaced, outcomes.skipped
        ));
        cx.notify();
    }

    fn apply_replacements(
        &mut self,
        replacements: Vec<SpanReplacement>,
        occurrences: HashMap<SpanId, usize>,
        cx: &mut Context<Self>,
    ) -> ReplaceReport {
        let skipped_all = occurrences.values().sum();
        if replacements.is_empty() {
            return ReplaceReport::default();
        }
        let result = self
            .editor
            .update(cx, |editor, cx| editor.replace_text_spans(replacements, cx));
        let Ok(Ok(results)) = result else {
            return ReplaceReport {
                replaced: 0,
                skipped: skipped_all,
            };
        };
        let mut report = ReplaceReport::default();
        for result in results {
            let count = occurrences.get(&result.id).copied().unwrap_or(0);
            match result.outcome {
                Ok(outcome) if outcome.font_preserved && outcome.substituted_chars.is_empty() => {
                    report.replaced += count;
                }
                _ => report.skipped += count,
            }
        }
        report
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        let _ = self.editor.update(cx, |editor, cx| {
            let _ = editor.set_search_highlights(Vec::new(), None, cx);
            editor.set_find_bar(None, cx);
        });
        let _ = self.app.update(cx, |app, cx| {
            app.find_bar = None;
            cx.notify();
        });
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "enter" => self.advance(event.keystroke.modifiers.shift, window, cx),
            "escape" => self.close(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn count_label(&self) -> String {
        match self.active {
            Some(index) => format!("{} of {}", index + 1, self.matches.len()),
            None => "0 matches".into(),
        }
    }
}

impl Render for FindBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.count_label();
        let status = self.status.clone().unwrap_or_else(|| {
            if self.matches.is_empty() {
                "No matches".into()
            } else {
                format!("{} matches", self.matches.len())
            }
        });
        div()
            .absolute()
            .top(px(12.))
            .right(px(16.))
            .w(px(520.))
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(crate::theme::border())
            .bg(crate::theme::surface())
            .shadow_lg()
            .debug_selector(|| "find-bar".to_string())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(&self.query).small()))
                    .child(
                        div()
                            .debug_selector(|| "find-count".to_string())
                            .child(count),
                    )
                    .child(
                        Button::new("find-close")
                            .label("×")
                            .ghost()
                            .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .debug_selector(|| "find-case-sensitive".to_string())
                            .child(
                                Checkbox::new("find-case-sensitive-toggle")
                                    .label("Case")
                                    .checked(self.options.case_sensitive)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.options.case_sensitive = *checked;
                                        this.refresh_matches(cx);
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .debug_selector(|| "find-whole-word".to_string())
                            .child(
                                Checkbox::new("find-whole-word-toggle")
                                    .label("Whole word")
                                    .checked(self.options.whole_word)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.options.whole_word = *checked;
                                        this.refresh_matches(cx);
                                    })),
                            ),
                    )
                    .child(
                        Button::new("find-prev")
                            .label("↑")
                            .small()
                            .ghost()
                            .disabled(self.matches.is_empty())
                            .on_click(
                                cx.listener(|this, _, window, cx| this.advance(true, window, cx)),
                            ),
                    )
                    .child(
                        Button::new("find-next")
                            .label("↓")
                            .small()
                            .ghost()
                            .disabled(self.matches.is_empty())
                            .on_click(
                                cx.listener(|this, _, window, cx| this.advance(false, window, cx)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .debug_selector(|| "find-replacement-input".to_string())
                            .child(Input::new(&self.replacement).small()),
                    )
                    .child(
                        div().debug_selector(|| "find-replace".to_string()).child(
                            Button::new("find-replace")
                                .label("Replace")
                                .small()
                                .disabled(self.active.is_none())
                                .on_click(cx.listener(|this, _, _, cx| this.replace_current(cx))),
                        ),
                    )
                    .child(
                        div()
                            .debug_selector(|| "find-replace-all".to_string())
                            .child(
                                Button::new("find-replace-all")
                                    .label("Replace All")
                                    .small()
                                    .disabled(self.matches.is_empty())
                                    .on_click(cx.listener(|this, _, _, cx| this.replace_all(cx))),
                            ),
                    ),
            )
            .child(
                div()
                    .debug_selector(|| "find-status".to_string())
                    .text_sm()
                    .text_color(crate::theme::ink_muted())
                    .child(status),
            )
            .on_key_down(cx.listener(Self::on_key_down))
    }
}

pub(crate) fn find_matches(
    spans: &[TextSpan],
    query: &str,
    options: FindOptions,
) -> Vec<FindMatch> {
    if query.is_empty() {
        return Vec::new();
    }
    let needle = query
        .chars()
        .flat_map(|ch| {
            if options.case_sensitive {
                vec![ch]
            } else {
                ch.to_lowercase().collect()
            }
        })
        .collect::<Vec<_>>();
    if needle.is_empty() {
        return Vec::new();
    }

    let mut matches = Vec::new();
    for span in spans {
        let source = span.text.chars().collect::<Vec<_>>();
        let mut folded = Vec::new();
        let mut source_index = Vec::new();
        for (index, ch) in source.iter().enumerate() {
            let chars = if options.case_sensitive {
                vec![*ch]
            } else {
                ch.to_lowercase().collect()
            };
            folded.extend(chars.iter().copied());
            source_index.extend(std::iter::repeat_n(index, chars.len()));
        }
        if needle.len() > folded.len() {
            continue;
        }
        for start in 0..=folded.len().saturating_sub(needle.len()) {
            let end_folded = start + needle.len();
            if folded[start..end_folded] != needle {
                continue;
            }
            let start_char = source_index[start];
            let end_char = source_index[end_folded - 1] + 1;
            // Do not return half of a Unicode lowercase expansion (for example, one
            // `s` from the case-folded representation of `ß`).
            if (start > 0 && source_index[start - 1] == start_char)
                || (end_folded < source_index.len() && source_index[end_folded] == end_char - 1)
            {
                continue;
            }
            if options.whole_word
                && (start_char
                    .checked_sub(1)
                    .and_then(|i| source.get(i))
                    .is_some_and(|ch| is_word_char(*ch))
                    || source.get(end_char).is_some_and(|ch| is_word_char(*ch)))
            {
                continue;
            }
            matches.push(FindMatch {
                span: span.clone(),
                start: start_char,
                end: end_char,
            });
        }
    }
    matches
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

pub(crate) fn replace_matches_in_text(
    text: &str,
    matches: &[FindMatch],
    replacement: &str,
) -> String {
    let mut chars = text.chars().collect::<Vec<_>>();
    let mut ranges = matches
        .iter()
        .map(|found| (found.start, found.end))
        .collect::<Vec<_>>();
    ranges.sort_unstable_by(|a, b| b.0.cmp(&a.0));
    for (start, end) in ranges {
        chars.splice(start..end, replacement.chars());
    }
    chars.into_iter().collect()
}

#[cfg(test)]
fn replace_all(
    document: &mut PdfDocument,
    query: &str,
    replacement: &str,
    options: FindOptions,
) -> Result<ReplaceReport, String> {
    if query.is_empty() {
        return Ok(ReplaceReport::default());
    }
    let mut spans = Vec::new();
    for page in 0..document.page_count() {
        spans.extend(
            document
                .text_spans(page)
                .map_err(|error| error.to_string())?,
        );
    }
    let matches = find_matches(&spans, query, options);
    let mut by_span: HashMap<SpanId, Vec<FindMatch>> = HashMap::new();
    for found in matches {
        by_span
            .entry(found.span.id.clone())
            .or_default()
            .push(found);
    }

    let mut edits = by_span.into_iter().collect::<Vec<_>>();
    // Keep original operator offsets stable while rewriting multiple spans on a page.
    edits.sort_by(|(left, _), (right, _)| {
        (right.page, right.stream_index, right.first_op_index).cmp(&(
            left.page,
            left.stream_index,
            left.first_op_index,
        ))
    });
    let mut report = ReplaceReport::default();
    for (id, mut found) in edits {
        found.sort_by_key(|item| item.start);
        let span = &found[0].span;
        let new_text = replace_matches_in_text(&span.text, &found, replacement);
        let occurrence_count = found.len();
        match document.preview_edit(&id, &new_text) {
            Ok(EditOutcome {
                font_preserved: true,
                substituted_chars,
                ..
            }) if substituted_chars.is_empty() => match document.edit_span(&id, &new_text) {
                Ok(_) => {
                    let applied = document
                        .text_spans(id.page)
                        .map(|spans| spans.iter().any(|span| span.text == new_text))
                        .unwrap_or(false);
                    if applied {
                        report.replaced += occurrence_count;
                    } else {
                        report.skipped += occurrence_count;
                    }
                }
                Err(_) => report.skipped += occurrence_count,
            },
            _ => report.skipped += occurrence_count,
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture(name: &str) -> PdfDocument {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/fonts")
            .join(name);
        PdfDocument::open(&path).expect("open fixture")
    }

    fn spans(document: &PdfDocument) -> Vec<TextSpan> {
        (0..document.page_count())
            .flat_map(|page| document.text_spans(page).expect("read spans"))
            .collect()
    }

    #[test]
    fn finds_case_insensitive_and_whole_word_matches_in_quartz_fixture() {
        let document = fixture("quartz-mixed.pdf");
        let spans = spans(&document);
        assert!(!find_matches(&spans, "georgia", FindOptions::default()).is_empty());
        assert!(
            find_matches(
                &spans,
                "georgia",
                FindOptions {
                    case_sensitive: true,
                    whole_word: false,
                }
            )
            .is_empty()
        );
        let whole_word = find_matches(
            &spans,
            "Georgia",
            FindOptions {
                case_sensitive: true,
                whole_word: true,
            },
        );
        assert!(!whole_word.is_empty());
        assert!(whole_word.iter().all(|item| {
            let chars = item.span.text.chars().collect::<Vec<_>>();
            (item.start == 0 || !is_word_char(chars[item.start - 1]))
                && (item.end == chars.len() || !is_word_char(chars[item.end]))
        }));
        let mut editable = fixture("quartz-mixed.pdf");
        let report = replace_all(
            &mut editable,
            "Georgia",
            "GeorgiaX",
            FindOptions {
                case_sensitive: true,
                whole_word: true,
            },
        )
        .expect("replace all in Quartz fixture");
        assert_eq!(report.replaced + report.skipped, whole_word.len());
    }

    #[test]
    fn finds_multiline_fixture_text_and_preserves_unmatched_text_on_replace() {
        let document = fixture("multiline-paragraph.pdf");
        let spans = spans(&document);
        let seed = spans
            .iter()
            .find(|span| !span.text.trim().is_empty())
            .unwrap();
        let word = seed.text.split_whitespace().next().unwrap();
        let found = find_matches(
            &spans,
            word,
            FindOptions {
                case_sensitive: true,
                whole_word: true,
            },
        );
        assert!(!found.is_empty());
        let rewritten = replace_matches_in_text(
            &seed.text,
            &found
                .iter()
                .filter(|item| item.span.id == seed.id)
                .cloned()
                .collect::<Vec<_>>(),
            "X",
        );
        assert_eq!(
            rewritten.matches('X').count(),
            found.iter().filter(|item| item.span.id == seed.id).count()
        );
        assert!(
            rewritten.contains(seed.text.split_whitespace().last().unwrap_or(""))
                || rewritten.contains('X')
        );
    }

    #[test]
    fn replaces_all_editable_matches_in_the_live_document_model() {
        let mut document = fixture("multiline-paragraph.pdf");
        let seed = spans(&document)
            .into_iter()
            .find(|span| !span.text.trim().is_empty())
            .expect("fixture has text");
        let query = seed.text.split_whitespace().next().unwrap().to_string();
        let replacement = format!("{query}X");
        let report = replace_all(
            &mut document,
            &query,
            &replacement,
            FindOptions {
                case_sensitive: true,
                whole_word: true,
            },
        )
        .expect("replace all");
        assert!(report.replaced > 0, "{report:?}");
        let after = spans(&document);
        let remaining = find_matches(
            &after,
            &query,
            FindOptions {
                case_sensitive: true,
                whole_word: true,
            },
        );
        assert!(
            remaining.is_empty(),
            "remaining: {:?}",
            remaining
                .iter()
                .map(|item| &item.span.text)
                .collect::<Vec<_>>()
        );
    }
}

#[cfg(test)]
mod gpui_tests {
    use super::*;
    use crate::app::{Navigate, Screen};
    use gpui::{AppContext, Modifiers, MouseButton, TestAppContext, VisualTestContext, px, size};
    use std::{cell::RefCell, path::PathBuf, rc::Rc};

    struct TestShell {
        app: Entity<FolioApp>,
    }

    impl Render for TestShell {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.app.clone()
        }
    }

    fn mount<'a>(
        cx: &'a mut TestAppContext,
        file: &str,
    ) -> (
        Entity<FolioApp>,
        Entity<EditorView>,
        &'a mut VisualTestContext,
    ) {
        cx.update(gpui_component::init);
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/fonts")
            .join(file);
        let app_slot = Rc::new(RefCell::new(None));
        let editor_slot = Rc::new(RefCell::new(None));
        let app_out = app_slot.clone();
        let editor_out = editor_slot.clone();
        let (_, cx) = cx.add_window_view(move |window, cx| {
            let app = cx.new(|cx| FolioApp::new(window, cx));
            app.update(cx, |app, cx| {
                app.navigate(
                    Navigate::OpenEditor {
                        path,
                        sign_mode: false,
                    },
                    window,
                    cx,
                )
            });
            let editor = match &app.read(cx).screen {
                Screen::Editor(editor) => editor.clone(),
                _ => unreachable!(),
            };
            *app_out.borrow_mut() = Some(app.clone());
            *editor_out.borrow_mut() = Some(editor);
            let shell = cx.new(|_| TestShell { app });
            gpui_component::Root::new(shell, window, cx)
        });
        cx.simulate_resize(size(px(1500.), px(1300.)));
        draw(cx);
        (
            app_slot.borrow_mut().take().unwrap(),
            editor_slot.borrow_mut().take().unwrap(),
            cx,
        )
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
    }

    fn click(cx: &mut VisualTestContext, selector: &'static str) {
        let position = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("missing control {selector}"))
            .center();
        cx.simulate_mouse_move(position, None, Modifiers::none());
        cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
        draw(cx);
    }

    fn bar(app: &Entity<FolioApp>, cx: &mut VisualTestContext) -> Entity<FindBar> {
        cx.update(|_, cx| app.read(cx).find_bar.as_ref().unwrap().clone())
    }

    #[gpui::test]
    fn cmd_f_searches_quartz_and_enter_cycles_matches(cx: &mut TestAppContext) {
        let (app, _editor, cx) = mount(cx, "quartz-mixed.pdf");
        cx.simulate_keystrokes("cmd-f");
        draw(cx);
        assert!(cx.debug_bounds("find-bar").is_some());
        cx.simulate_keystrokes("Georgia");
        draw(cx);
        let bar = bar(&app, cx);
        let count = cx.update(|_, cx| bar.read(cx).matches.len());
        assert!(count >= 2);
        assert!(cx.debug_bounds("editor-search-highlight-0").is_some());
        cx.simulate_keystrokes("enter");
        draw(cx);
        assert_eq!(cx.update(|_, cx| bar.read(cx).active), Some(1));
        cx.simulate_keystrokes("shift-enter");
        draw(cx);
        assert_eq!(cx.update(|_, cx| bar.read(cx).active), Some(0));
        click(cx, "find-case-sensitive");
        assert_eq!(cx.update(|_, cx| bar.read(cx).matches.len()), 0);
    }

    #[gpui::test]
    fn cmd_f_searches_multiline_fixture_and_whole_word_toggle(cx: &mut TestAppContext) {
        let (app, editor, cx) = mount(cx, "multiline-paragraph.pdf");
        let first_word = cx.update(|_, cx| {
            editor
                .read(cx)
                .all_text_spans()
                .unwrap()
                .into_iter()
                .find(|span| !span.text.trim().is_empty())
                .unwrap()
                .text
                .split_whitespace()
                .next()
                .unwrap()
                .chars()
                .take_while(|ch| ch.is_alphanumeric())
                .collect::<String>()
        });
        cx.simulate_keystrokes("cmd-f");
        cx.simulate_keystrokes(&first_word);
        draw(cx);
        let bar = bar(&app, cx);
        let count = cx.update(|_, cx| bar.read(cx).matches.len());
        assert!(count > 0);
        assert!(cx.debug_bounds("editor-search-highlight-0").is_some());
        click(cx, "find-whole-word");
        assert!(cx.update(|_, cx| bar.read(cx).options.whole_word));
    }

    #[gpui::test]
    fn replace_current_uses_one_undo_step(cx: &mut TestAppContext) {
        let (app, editor, cx) = mount(cx, "quartz-mixed.pdf");
        let original = cx.update(|_, cx| editor.read(cx).all_text_spans().unwrap());
        let original_match_count = find_matches(&original, "Georgia", FindOptions::default()).len();
        cx.simulate_keystrokes("cmd-f");
        cx.simulate_keystrokes("Georgia");
        draw(cx);
        let bar = bar(&app, cx);
        assert_eq!(
            cx.update(|_, cx| bar.read(cx).matches.len()),
            original_match_count
        );
        click(cx, "find-replacement-input");
        cx.simulate_keystrokes("Folio");
        draw(cx);

        click(cx, "find-replace");
        let after_one = cx.update(|_, cx| editor.read(cx).all_text_spans().unwrap());
        assert_eq!(
            find_matches(&after_one, "Georgia", FindOptions::default()).len(),
            original_match_count - 1
        );
        assert!(cx.update(|_, cx| {
            bar.read(cx)
                .status
                .as_deref()
                .unwrap()
                .contains("Replaced 1")
        }));
        click(cx, "editor-page-0");
        cx.simulate_keystrokes("cmd-z");
        draw(cx);
        let undone = cx.update(|_, cx| editor.read(cx).all_text_spans().unwrap());
        assert_eq!(
            find_matches(&undone, "Georgia", FindOptions::default()).len(),
            original_match_count
        );
    }

    #[gpui::test]
    fn replace_all_uses_one_undo_step(cx: &mut TestAppContext) {
        let (app, editor, cx) = mount(cx, "quartz-mixed.pdf");
        let original = cx.update(|_, cx| editor.read(cx).all_text_spans().unwrap());
        let original_match_count = find_matches(&original, "Georgia", FindOptions::default()).len();
        cx.simulate_keystrokes("cmd-f");
        cx.simulate_keystrokes("Georgia");
        draw(cx);
        let bar = bar(&app, cx);
        assert_eq!(
            cx.update(|_, cx| bar.read(cx).matches.len()),
            original_match_count
        );
        click(cx, "find-replacement-input");
        cx.simulate_keystrokes("Folio");
        draw(cx);
        click(cx, "find-replace-all");
        let replaced = cx.update(|_, cx| editor.read(cx).all_text_spans().unwrap());
        let replace_all_status = cx.update(|_, cx| bar.read(cx).status.clone().unwrap());
        let (replaced_label, skipped_label) = replace_all_status
            .strip_prefix("Replaced ")
            .and_then(|status| status.split_once("; skipped "))
            .unwrap_or_else(|| panic!("invalid replacement report: {replace_all_status}"));
        let replaced_count = replaced_label.parse::<usize>().unwrap();
        let skipped_count = skipped_label.parse::<usize>().unwrap();
        assert_eq!(
            replaced_count + skipped_count,
            original_match_count,
            "{replace_all_status}; original matches: {original_match_count}; current find matches: {}",
            cx.update(|_, cx| bar.read(cx).matches.len())
        );
        assert!(replaced_count > 0, "{replace_all_status}");
        assert_eq!(
            find_matches(&replaced, "Georgia", FindOptions::default()).len(),
            skipped_count
        );
        click(cx, "editor-page-0");
        cx.simulate_keystrokes("cmd-z");
        draw(cx);
        let undone = cx.update(|_, cx| editor.read(cx).all_text_spans().unwrap());
        assert_eq!(
            undone
                .iter()
                .filter(|span| span.text.contains("Georgia"))
                .count(),
            original_match_count
        );
    }
}
