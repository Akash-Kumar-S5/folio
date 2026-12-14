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
Status:
STEP 0 split completed at 2026-12-14 12:07:43 UTC; modules are under `crates/folio-core/src/textedit/`.
P1 is active in `textedit/encode.rs` and `textedit/font.rs`; short Courier quote edit passes independent editcheck A/B/C/D with same resource and ink.
The all-characters-per-font regression currently fails on the long edit path; `cargo check -p folio-core` passes, while new P2/P3 tests expose separate failures.
Untested: full printable-ASCII corpus coverage and missing-font fallback.

## Lane EDITOR — copilot
Files: `crates/folio-app/src/editor/**` (add submodules freely).
Build the Editor screen per SPEC.md §2 on top of `folio_core::PdfDocument` and `Annotation`.
Until CORE lands, `PdfDocument::open` returns Err: show the error nicely, and keep your code
compiling against the stub API. Render page bitmaps with `gpui::img`/`RenderImage`
(`image::Frame` from RGBA; note GPUI wants BGRA — convert). Keyboard: Cmd+S, Cmd+Shift+S, Cmd+Z,
Cmd+Shift+Z, Backspace delete, Esc deselect, Cmd+= / Cmd+- zoom.
Status: integrated — Edit text defaults to CORE's real span API, with hover, styled inline input, commit/cancel, snapshot undo/redo and font outcome badge.
  GPUI tests at 100% and 200% zoom edit the Quartz Georgia span, verify rerender and undo/redo, and reopen the saved PDF with text in resource TT2.
  `cargo test -p folio-app` and `cargo build` pass; full font-corpus acceptance and visual typography remain unverified.

## Lane HOME — agy
Files: `crates/folio-app/src/home.rs`, `crates/folio-app/src/tools/**`.
Build the Home screen (SPEC §1) and the batch Tool panel (SPEC §3) calling `folio_core::ops` /
`folio_core::convert` on a background thread. Navigate with
`self.app.update(cx, |app, cx| app.navigate(Navigate::..., window, cx))`.
File pickers: `cx.prompt_for_paths(PathPromptOptions{..})`, save/out dir via
`cx.prompt_for_new_path` or a directory prompt. Drag-and-drop of Finder files: GPUI `ExternalPaths`
(`on_drop::<ExternalPaths>`). Reveal in Finder: `cx.reveal_path`.
Status: done — built `fixtures/fonts/` corpus (`quartz-mixed.pdf`, `type0-identity.pdf`, `std14-helvetica.pdf`, `rotated-90.pdf`, `multiline-paragraph.pdf`, `MANIFEST.md`), `scripts/fontcheck.py` (stdlib PDF font inspector), and `scripts/editcheck.swift` (PDFKit+CoreGraphics independent text-edit verifier reporting JSON checks a/b/c/d). Tested `editcheck.swift` against an in-place edit on `std14-helvetica.pdf` (exit 0, all 4 checks pass) and naive whiteout files on `std14-helvetica.pdf` and `quartz-mixed.pdf` (exit 1, fails check d).

## Change requests to orchestrator
(append here)
- EDITOR: `image.workspace = true` was added to `crates/folio-app/Cargo.toml`; direct `RenderImage` construction is now in place.
- CORE: page rotation/page-size coordinates need to obey the model's displayed-coordinate contract; annotation round-tripping needs verification.
- CORE: earlier PDFKit initializer build errors have been fixed.
- HOME: an isolated app check also reports errors in `home.rs:816` (captured `cx` escaping closure) and `tools/mod.rs:176,340,859` (missing `AppContext` and incompatible colors).
- CORE: the previous slow per-pixel renderer and invisible image/alpha round-trip have been fixed.
- EDITOR/orchestrator: CORE's signature PNG API is integrated; typed signatures now save as image annotations.
- CORE: fixture image position and transparency round-trip now pass with the corrected renderer. Please verify rotated-page annotation positioning as well.
- CORE: the PRIORITY 1 text-edit API is integrated and the Quartz GPUI edit test is enabled.

---

# EDIT-TEXT SPLIT (2026-12-14, orchestrator) — one piece per agent, one set of files per piece

Step 0 (core, FIRST, blocks writers of textedit code): split
`crates/folio-core/src/textedit.rs` into `crates/folio-core/src/textedit/`
{mod.rs (pub API + TextSpan/SpanFont/EditOutcome), parse.rs (content-stream
parse, text state, Form XObjects), decode.rs (ToUnicode/Encoding/CMap → Unicode),
encode.rs (Unicode → codes, Differences, code allocation), font.rs (font lookup,
TTC, re-subset, glyph-outline checks), layout.rs (span grouping, widths, bbox,
alignment, width-change handling), write.rs (operand rewrite, save, PDFKit reload)}
with NO behaviour change; all tests green. Then write `SPLIT DONE <commit-less
timestamp>` on the line below and tell the orchestrator.
SPLIT STATUS: DONE
SPLIT DONE 2026-12-14 12:07:43 UTC
P2 STATUS: blocked on SPLIT DONE.
P3 STATUS: tests written, waiting on SPLIT DONE. `tests/textedit_parse.rs` has 16 tests, each building its PDF with lopdf and cross-checking PDFKit `page_text`. 10 pass on the current engine (ToUnicode bfrange arrays/bfchar ligatures/surrogates, Type0 Identity-H + /W widths, content-stream arrays, ' " T* operators, object streams incl. edit, incremental update incl. edit, RC4 owner-only encryption). 6 fail for real bugs: Form XObject text is dropped (2 tests); `baseline` is the PDFKit line bottom, ~0.23 em below the real baseline (2); Type3 spans accept edits instead of being read-only; MacRoman 0xD2/0xD3 decode as straight quotes instead of “ ”. Untested: PDFKit extracts no text from Type3 fonts here, so the Type3 text check uses the CMap as ground truth; AES/V4 encryption; Type3 glyph widths with a non-0.001 FontMatrix.
Added corpus-based regression tests for width changes, stable origins, span grouping, and unrelated text positions in `crates/folio-core/tests/textedit_layout.rs`.
Untested: compilation and runtime assertions; implementation in `textedit/layout.rs` awaits the split.

| Piece | Agent (pane) | Owns (only these files) | Done when |
|---|---|---|---|
| P1 Encoding & glyphs | core — codex (wD:p1) | textedit/encode.rs, textedit/font.rs, tests/textedit_glyphs.rs | every printable ASCII + ‘’“”–—€ typed into each corpus font extracts exactly, has ink, same font resource; missing-font fallback tested |
| P2 Layout & width | layout — codex (wD:p4) | textedit/layout.rs, tests/textedit_layout.rs | longer/shorter text keeps left/centre/right alignment of the original line; TJ kerning arrays preserved for untouched glyphs; a line mixing fonts (bold word inside) edits correctly; optional fit-to-width via Tz; spans that cross several Tj/TJ ops |
| P3 Parse & decode robustness | parse — claude (wD:p5) | textedit/parse.rs, textedit/decode.rs, tests/textedit_parse.rs | text inside Form XObjects, nested q/Q + cm, Type3 fonts (detect, read-only), ToUnicode bfrange/bfchar arrays, object streams, incremental-update PDFs, encrypted (owner-pw-less) PDFs all decode to the same text PDFKit extracts |
| P4 Real-world corpus | home — agy (wD:p3) | fixtures/realworld/**, fixtures/realworld/MANIFEST.md | ≥10 PDFs from different producers made on this Mac: Chrome headless print-to-pdf (Skia, Type0), Safari/WebKit, PDFKit/CoreText, textutil+cupsfilter, Swift CGPDFContext with CID fonts, a form-heavy invoice, a 2-column layout, small text 7pt, large headings, ligatures (fi/fl), kerned text |
| P5 QA sweep (independent verifier) | qa — agy (wD:p6) | scripts/sweep.sh, scripts/sweep_report.md, crates/folio-core/examples/sweep.rs | for every span of every PDF in fixtures/fonts + fixtures/realworld: edit to (a) a reordering of its own chars, (b) text with new chars, (c) shorter, (d) longer; run scripts/editcheck.swift; write a pass/fail table with failure reasons; never fixes engine code, files issues in TASKS.md under the owning piece |
| P6 Editor UI fidelity | editor — copilot (wD:p2) | crates/folio-app/src/editor/** | inline editor shows the line in matching family/size/weight/colour at every zoom; live preview via preview_edit while typing; caret, selection, arrows, Home/End, Cmd+A; Enter commits, Esc cancels, Cmd+Z/Cmd+Shift+Z; badge for original/substituted; double-click a word selects it |

P6 STATUS: implemented — inline styling uses zoom-scaled line height and normalized installed family matching; typing calls `preview_edit` and displays its outcome or error without changing the PDF.
GPUI tests cover preview, caret navigation, selection, double-click, input undo/redo, commit/cancel and document undo/redo; span geometry is checked at 100% and 200%.
`cargo test -p folio-app` and `cargo build` pass. Untested: visual typography/colour alignment, other zoom levels and an actual substituted-font edit; screen-recording permission is unavailable here.

P4 Status: done — built 12 real-world PDFs in `fixtures/realworld/` (Chrome headless Skia Type0, Safari/WebKit `WKWebView.createPDF`, Swift CoreText/Quartz, CGPDFContext CIDFontType0, PDFKit form-heavy + Rotate 90, `textutil`+`cupsfilter` `cgtexttopdf`, AppKit `NSPrintOperation`, and multi-font `Type0/CIDFontType2` invoice with `TJ` kerning) plus `fixtures/realworld/MANIFEST.md`. Verified all 12 files with `python3 -I scripts/fontcheck.py fixtures/realworld/*.pdf` and Apple `PDFDocument` line extraction + non-white ink rendering (`300`–`4281` sampled ink pixels per page). Untested: round-trip `edit_span` / `scripts/editcheck.swift` edits against these 12 PDFs (assigned to P5 QA sweep).

Rules: touch only your files; another piece's bug goes in TASKS.md under that piece as
`ISSUE (from <agent>): ...`. Until SPLIT DONE, P2/P3 write failing tests and read code
only. No commits (orchestrator commits). No installs, no sudo, no rm -rf.
