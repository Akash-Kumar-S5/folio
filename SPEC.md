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
