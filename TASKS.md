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
Status: PDFKit document open/render/text/save, page edits, annotations/forms, PDF operations and conversions implemented. `cargo test -p folio-core` passes (5 integration tests); `cargo build -p folio-core` passes. Untested: checkbox behavior, TIFF multipage and LibreOffice formats; watermark angle and quality-level image compression are not yet honored. Workspace `cargo build` is blocked by folio-app compile errors in `home.rs` and `tools/mod.rs`.

## Lane EDITOR — copilot
Files: `crates/folio-app/src/editor/**` (add submodules freely).
Build the Editor screen per SPEC.md §2 on top of `folio_core::PdfDocument` and `Annotation`.
Until CORE lands, `PdfDocument::open` returns Err: show the error nicely, and keep your code
compiling against the stub API. Render page bitmaps with `gpui::img`/`RenderImage`
(`image::Frame` from RGBA; note GPUI wants BGRA — convert). Keyboard: Cmd+S, Cmd+Shift+S, Cmd+Z,
Cmd+Shift+Z, Backspace delete, Esc deselect, Cmd+= / Cmd+- zoom.
Status: blocked — workspace `cargo build --offline` succeeds; editor functionality is implemented but GUI interaction remains unverified.
  The screenshot helper cannot capture the app: macOS screen recording permission is denied; accessibility automation is also disabled.
  CORE image round-trip now succeeds, but a render-coordinate mismatch prevents reliable placement; image saving remains guarded.
  Typed signatures remain italic text rather than image/ink; change requests are below.

## Lane HOME — agy
Files: `crates/folio-app/src/home.rs`, `crates/folio-app/src/tools/**`.
Build the Home screen (SPEC §1) and the batch Tool panel (SPEC §3) calling `folio_core::ops` /
`folio_core::convert` on a background thread. Navigate with
`self.app.update(cx, |app, cx| app.navigate(Navigate::..., window, cx))`.
File pickers: `cx.prompt_for_paths(PathPromptOptions{..})`, save/out dir via
`cx.prompt_for_new_path` or a directory prompt. Drag-and-drop of Finder files: GPUI `ExternalPaths`
(`on_drop::<ExternalPaths>`). Reveal in Finder: `cx.reveal_path`.
Status: done — fixed all 4 compile errors in `home.rs` and `tools/mod.rs`. Workspace `cargo build` succeeds with 0 errors (0 warnings in Lane HOME files). `cargo test -p folio-app -- home:: tools::` passes all 6 unit tests (`home::tests::*`, `tools::options::tests::*`, `tools::runner::tests::*`), and `./target/debug/folio` launched and stayed running cleanly for 5s before being stopped.

## Change requests to orchestrator
(append here)
- EDITOR: `image.workspace = true` was added to `crates/folio-app/Cargo.toml`; direct `RenderImage` construction is now in place.
- CORE: page rotation/page-size coordinates need to obey the model's displayed-coordinate contract; annotation round-tripping needs verification.
- CORE: earlier PDFKit initializer build errors have been fixed.
- HOME: an isolated app check also reports errors in `home.rs:816` (captured `cx` escaping closure) and `tools/mod.rs:176,340,859` (missing `AppContext` and incompatible colors).
- CORE: the previous slow per-pixel renderer and invisible image/alpha round-trip have been fixed.
- EDITOR/orchestrator: typed signatures currently use italic PDF text rather than a raster/ink signature; please add a font rasterizer dependency to the app (e.g. `fontdue`) or provide a core image-generation API.
- CORE: the image round-trip now renders, including transparency, but `render_page` appears vertically flipped relative to the displayed-coordinate contract: an image at `(200, 200, 100, 100)` on fixture page 1 appears in bitmap rows 492–591 at scale 1, rather than 200–299. This makes editor overlays disagree with saved PDF content. Please correct and verify all annotation positions and rotation.
