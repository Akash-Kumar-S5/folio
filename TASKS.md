# Folio task lanes

Orchestrator: Claude (Morph). Read SPEC.md first.

## Lane CORE — codex
Files: `crates/folio-core/**` except `src/model.rs` (read-only; request changes below).
Implement every function in `document.rs`, `ops.rs`, `convert.rs` with PDFKit via objc2
(`objc2-pdf-kit`, `objc2-foundation`, `objc2-app-kit`, `objc2-core-graphics` as needed) and
`lopdf`/`docx-rs`/`image` where simpler. Notes:
- render_page: draw PDFPage into a CGBitmapContext (white background) at `scale`, return RGBA.
- text_runs: per-line bounds via PDFSelection (`selectionForEntireDocument`/`page.selectionForRect`
  → `selectionsByLine`), converted to top-left origin points.
- apply_annotations: map each `Annotation` to PDFAnnotation (FreeText, Square, Circle, Line, Ink,
  Highlight, Widget for form fields; Whiteout = filled Square no border; Image = stamp annotation
  with appearance stream or draw into page via lopdf — your call, it must survive save and reopen
  in Preview).
- compress: PDFKit write options (optimize images for screen / JPEG quality by level) or lopdf
  re-compression; report sizes.
- office_to_pdf: `textutil -convert html` then `cupsfilter` (both in macOS); pptx/xlsx via `soffice`
  if on PATH or in /Applications/LibreOffice.app, else Unsupported("Install LibreOffice ...").
- Integration tests in `crates/folio-core/tests/` against `fixtures/sample.pdf` for each function.
Status: Implemented PDFKit document open/render/text/save, displayed top-left coordinates for rotated pages, page edits, annotations/forms (including alpha-preserving image round-trip), PDF operations, level-based JPEG image compression, rotated watermarks, conversions, and transparent typed-signature PNG rendering. The bitmap renderer uses one CoreGraphics draw/copy and the upside-down regression is covered. `cargo test -p folio-core` passes (6 integration tests). Untested: checkbox behavior, TIFF multipage and LibreOffice formats.

## Lane EDITOR — copilot
Files: `crates/folio-app/src/editor/**` (add submodules freely).
Build the Editor screen per SPEC.md §2 on top of `folio_core::PdfDocument` and `Annotation`.
Until CORE lands, `PdfDocument::open` returns Err: show the error nicely, and keep your code
compiling against the stub API. Render page bitmaps with `gpui::img`/`RenderImage`
(`image::Frame` from RGBA; note GPUI wants BGRA — convert). Keyboard: Cmd+S, Cmd+Shift+S, Cmd+Z,
Cmd+Shift+Z, Backspace delete, Esc deselect, Cmd+= / Cmd+- zoom.
Status: blocked — PRIORITY 1 original-font editing awaits CORE's `text_spans`/`span_at`/`preview_edit`/`edit_span` API.
  Edit text is the default; hover, inline input, commit, document-snapshot undo and badge are scaffolded against an explicit local unavailable stub.
  The old Edit text whiteout/annotation path is removed; no original-font edit can succeed until CORE lands and the adapter is replaced.
  `cargo build --offline` and `cargo test -p folio-app` pass; the end-to-end GPUI edit test is ignored pending CORE.

## Lane HOME — agy
Files: `crates/folio-app/src/home.rs`, `crates/folio-app/src/tools/**`.
Build the Home screen (SPEC §1) and the batch Tool panel (SPEC §3) calling `folio_core::ops` /
`folio_core::convert` on a background thread. Navigate with
`self.app.update(cx, |app, cx| app.navigate(Navigate::..., window, cx))`.
File pickers: `cx.prompt_for_paths(PathPromptOptions{..})`, save/out dir via
`cx.prompt_for_new_path` or a directory prompt. Drag-and-drop of Finder files: GPUI `ExternalPaths`
(`on_drop::<ExternalPaths>`). Reveal in Finder: `cx.reveal_path`.
Status: done — built `fixtures/fonts/` corpus (`quartz-mixed.pdf`, `type0-identity.pdf`, `std14-helvetica.pdf`, `rotated-90.pdf`, `multiline-paragraph.pdf`) and `fixtures/fonts/MANIFEST.md`, plus stdlib-only `scripts/fontcheck.py` (supports classic xref + PDF 1.5+ XRef/ObjStm, Type0/CIDFontType2, embedded/subset/ToUnicode). Verified all 5 PDFs with `python3 -I scripts/fontcheck.py fixtures/fonts/*.pdf` and Apple PDFKit rendering/line extraction.

## Change requests to orchestrator
(append here)
- EDITOR: `image.workspace = true` was added to `crates/folio-app/Cargo.toml`; direct `RenderImage` construction is now in place.
- CORE: page rotation/page-size coordinates need to obey the model's displayed-coordinate contract; annotation round-tripping needs verification.
- CORE: earlier PDFKit initializer build errors have been fixed.
- HOME: an isolated app check also reports errors in `home.rs:816` (captured `cx` escaping closure) and `tools/mod.rs:176,340,859` (missing `AppContext` and incompatible colors).
- CORE: the previous slow per-pixel renderer and invisible image/alpha round-trip have been fixed.
- EDITOR/orchestrator: CORE's signature PNG API is integrated; typed signatures now save as image annotations.
- CORE: fixture image position and transparency round-trip now pass with the corrected renderer. Please verify rotated-page annotation positioning as well.
- CORE: please notify EDITOR when `textedit.rs` and the PRIORITY 1 API land so the temporary `editor/textedit.rs` stub can be replaced and the ignored GPUI test enabled.
