# Folio — native macOS PDF editor (Rust + GPUI)

Folio is an original desktop PDF editor and converter for macOS. Its feature set is modelled on
common online PDF editors (studied: a web "edit PDF online" landing page offering edit text,
signatures, form creation and a 16-tool grid). Folio has its own name, palette and layout. Never copy
another product's name, logo, text, images or code.

## Stack
- Rust 2024, cargo workspace. Toolchain: `export PATH=/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH`
- UI: GPUI (`gpui-pre` 0.3.16, imported as `gpui`) + `gpui-component` 0.13 (buttons, inputs, dialogs...)
  + `gpui-pre-platform` (imported as `gpui_platform`). Sources to read for API:
  `~/.cargo/registry/src/index.crates.io-*/gpui-pre-0.3.16/` (examples/ is very useful) and
  `.../gpui-component-0.13.0/src/`, `.../gpui-base-0.13.0/src/`.
- Engine: Apple PDFKit through `objc2-pdf-kit` (render, text, annotations, page ops, save) plus
  pure-Rust helpers where better (`lopdf`, `docx-rs`, `image`). macOS only.

## Crates
- `crates/folio-core` — engine. Public API in `src/{model,document,ops,convert}.rs` is the contract.
- `crates/folio-app` — the GPUI app, binary `folio`.

## Screens
1. **Home**: hero ("Edit any PDF, right on your Mac"), big drop zone (drop a PDF or click
   "Open PDF" → file picker) → opens Editor. Below: tools grid of all 16 `ToolKind`s grouped
   Edit / Convert / Organize; clicking a card opens that tool; dropping files on a card opens the tool
   pre-filled. Recent files list (store in `~/Library/Application Support/Folio/recent.json`).
2. **Editor** (Edit PDF, Sign PDF):
   - Top toolbar: Back/Home, file name, tool modes, zoom −/+ / fit, Undo, Redo, Save, Save As.
   - Tool modes: Select/Move · Edit Text (click an existing text line → whiteout + editable text box
     pre-filled with the old text) · Add Text · Sign (dialog: draw with mouse, or type name in a
     script-like font → place as image/ink, resizable) · Highlight · Draw (freehand ink) · Rectangle ·
     Ellipse · Line · Whiteout · Image (pick PNG/JPG) · Form field (text box / checkbox) .
   - Left sidebar: page thumbnails; click to jump; buttons to rotate, delete, insert blank, move up/down.
   - Centre: scrollable pages on a dark canvas, rendered by `PdfDocument::render_page` at zoom×2
     for crispness, annotations overlaid in GPUI; select → move (drag) → resize (corner handle) →
     delete (Backspace). Properties strip for selection: colour, font size, stroke width.
   - Save = `apply_annotations` then `save` (Save As via save dialog; default `<name>-edited.pdf`).
     Unsaved-changes guard when leaving.
3. **Tool panel** (all other tools): title + blurb, file list (add via picker or drop; reorder for
   Merge), tool options (split mode/ranges; rotate angle; compress level; watermark text/size/opacity/
   angle; image scale for PDF→images), output location (default: next to the first input), Run button,
   progress, result list with "Reveal in Finder" and "Open in Folio" (for PDFs). Work runs on a
   background thread (`cx.background_spawn`), never blocking the UI.

## Rules for all lanes
- Only edit files your lane owns (TASKS.md). Shared files (`model.rs`, `app.rs`, `main.rs`,
  `theme.rs`, `catalog.rs`, Cargo workspace) are orchestrator-owned: request changes in TASKS.md.
- `cargo build` must pass before you report done. Run `cargo test -p folio-core` for engine work.
- Use `fixtures/sample.pdf` (3 pages) for testing. Write scratch outputs to `target/tmp/`.
- No network calls at runtime. No telemetry. No accounts. Nothing leaves the Mac.
- Do not commit, push, or touch git. Do not install global tools. Do not run `sudo` or `rm -rf`.
- When finished or blocked, update your lane's Status line in TASKS.md with a 3–5 line summary.

## Verified gotchas (orchestrator)
- `gpui-pre-platform` needs feature `font-kit` or NO text renders on macOS (fixed in Cargo.toml).
- GPUI opens a hidden 500x500 helper window; screenshot the main window, not the first one.
- Screenshot helper for agents: `scripts/shot.sh <binary> <out.png> [secs]`.

---

# PRIORITY 1 — True in-place "Edit text" (set 2026-12-14, overrides all other work)

The only feature that matters now: click existing text in a PDF, change it, save,
and the new text is drawn **in the same font, size, colour and position** as the
original. No whiteout-plus-overlay. Everything else is frozen except bug fixes.

## How it works (research summary)

PDF text lives in page content streams as `BT … Tf … Tm/Td … Tj/TJ … ET`. Strings
are font-specific *codes*, not Unicode. To edit in the original font:

1. **Parse** the page content stream (lopdf), tracking graphics/text state
   (`q/Q`, `cm`, `Tf`, `Tm`, `Td`, `TD`, `T*`, `Tc`, `Tw`, `Tz`, `TL`, `Ts`, `rg/g/k`).
2. **Decode** each `Tj`/`TJ` string to Unicode via the font's `/ToUnicode` CMap,
   else its `/Encoding` (+`/Differences`), else StandardEncoding/WinAnsi. Compute
   glyph widths from `/Widths` (or `/W` for CID fonts) → exact span bbox.
3. **Group** consecutive show-ops on one baseline with the same font into a
   `TextSpan` (a line or run the user clicks).
4. **Re-encode** the new text into the *same font's* codes (reverse ToUnicode /
   encoding) and rewrite the operands in place. Remove the old ops' text, keep
   the `Tf`, matrix and colour. If the new text is wider than the old, keep the
   left origin (no reflow in v1); optionally offer "fit to original width" (`Tz`).
5. **Missing glyphs** (embedded *subset* font lacks a character):
   a. Re-subset: find the full font on this Mac by BaseFont name minus the
      `ABCDEF+` prefix (CoreText lookup by PostScript name, then family+style),
      and rebuild the subset with old ∪ new glyphs keeping existing GIDs
      (harumi `replace_text_resubset` does this for CIDFontType2/Identity; do
      the equivalent for simple TrueType by adding the glyph and a code via
      `/Differences` + `/Widths`).
   b. If the full font is not installed: draw only the missing characters with
      the closest installed font (same family → same classification
      serif/sans/mono → weight/italic match) and report `substituted_chars`.
   Never write a code whose glyph has no outline (check the glyph, not
   `/Widths`) — that produces empty boxes.
6. **Non-embedded / standard-14 fonts**: any WinAnsi character works; just
   re-encode.
7. Save with lopdf (incremental or full), then reload the PDFKit document from
   the bytes so rendering, thumbnails and search stay in sync.

Licences: harumi is MIT OR Apache-2.0 (lopdf 0.48, same as ours) — allowed as a
dependency or as reference. Never copy code from the reference website.

## Core API (folio-core/src/textedit.rs)

```rust
pub struct TextSpan {
    pub id: SpanId,               // stable within one load: (page, stream idx, first op idx)
    pub page: usize,
    pub text: String,
    pub rect: PdfRect,            // displayed top-left points, same contract as annotations
    pub baseline: f32,
    pub font: SpanFont,
    pub size: f32,                // effective size (Tf size × matrix scale)
    pub color: Color,
}
pub struct SpanFont {
    pub resource: String,         // e.g. "F1"
    pub base_font: String,        // "ABCDEF+Georgia-Bold"
    pub family: String,           // "Georgia"
    pub bold: bool, pub italic: bool, pub monospace: bool, pub serif: bool,
    pub kind: FontKind,           // Type1 | TrueType | Type0Cid | Type3 | Std14
    pub embedded: bool, pub subset: bool,
}
pub struct EditOutcome {
    pub font_preserved: bool,     // true if every char drawn in the original font
    pub resubset: bool,           // glyphs were added from the installed full font
    pub substituted_chars: Vec<char>,
    pub substitute_font: Option<String>,
}
impl PdfDocument {
    pub fn text_spans(&self, page: usize) -> Result<Vec<TextSpan>>;
    pub fn span_at(&self, page: usize, x: f32, y: f32) -> Result<Option<TextSpan>>;
    pub fn edit_span(&mut self, id: &SpanId, new_text: &str) -> Result<EditOutcome>;
    pub fn preview_edit(&self, id: &SpanId, new_text: &str) -> Result<EditOutcome>; // no mutation
}
```

## Acceptance (the only definition of done)

On the corpus in `fixtures/fonts/` (embedded subset TrueType, Type0/CID
Identity-H, standard-14 non-embedded, a Word-style and a Quartz-style PDF, a
bold and an italic line, a coloured line, a rotated page):

- Editing a line with characters already in the subset → re-opened file's
  content stream uses the **same font resource** for the span; extracted text
  equals the new text; rendering differs from the original only inside the
  span's rect (pixel diff outside rect ≈ 0).
- Editing with characters NOT in the subset → font_preserved = true when the
  full font is installed (re-subset), else substituted chars reported; no
  tofu boxes (rendered glyphs have ink).
- Other text on the page and other pages unchanged (text extraction equal).
- Editor UI: Edit text mode highlights spans on hover, click opens an inline
  editor over the span drawn in the matching family/size/weight/colour, Enter
  commits, Esc cancels, Cmd+Z undoes; the page re-renders from the edited PDF.
