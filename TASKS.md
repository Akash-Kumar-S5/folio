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
P2 STATUS: superseded — see ENGINE STATUS below (claude owns P1/P2/P3/P8 since the Codex agents ran out of quota).
FIXED (engine/claude): fit_width is opt-in via `EditOptions`. ISSUE (from P3/P8): `mod.rs:362` calls `rewrite_span_in_place(..., true)`, so every edit gets fit-to-width. `write.rs:402` then scales `Tz` to the old `span.rect.w`, and any shorter replacement is stretched horizontally (on multiline-paragraph.pdf, "paragraph." renders 448pt wide instead of ~65pt). The SPEC makes fit-to-width optional ("optionally offer"). Please default it to false and expose it as an option (e.g. `edit_span_with(id, text, EditOptions { fit_width })`); paragraph re-wrap needs it off. Failing test: `tests/textedit_paragraph.rs::rewrapped_short_lines_are_not_stretched`. Cause found by reading the code; not tested with the flag flipped.
ISSUE (from P1): `replace_simple_font_codes` searches for one contiguous repeated placeholder byte run. HelveticaNeue-Bold `/TT5` and HelveticaNeue-Italic `/TT7` split text across separate `Tj` operators / marked-content spaces, so the 12-character placeholder is not found (0 matches). The sweep’s existing-glyph replacements also fail page-text equality for those resources. Please match the edited text run across its affected operators while preserving unrelated strings.
P1 STATUS: added an end-to-end Courier test for all printable ASCII + ‘ ’ “ ” – — €; exact extracted text and per-glyph ink pass. The straight-quote regression passes editcheck A/B/C/D, and encoding-map unit tests pass. Full-corpus test remains blocked on the TT5/TT7 placeholder rewrite issue above.
P1 HANDOFF:
- Works: Courier printable ASCII + MacRoman symbols round-trip with per-character ink; straight quotes pass A/B/C/D; CoreText resolves installed Helvetica Neue Bold/Italic glyphs; missing-font fallback uses a real installed face and renders ink. Targeted P1 tests pass.
- Failing: `cargo test -p folio-core --test textedit printable_ascii_and_mac_roman_symbols_render_in_every_corpus_font` fails at TT5 with `placeholder text was not unique for font TT5 (0 matches for 102 characters)`. Sweep TT5/TT7 `b_new_chars` fails similarly (0 matches for 12 characters); their existing-glyph cases also fail text equality. Cause is P2 `write.rs` matching one repeated placeholder run while those spans are split across multiple `Tj` operations and marked-content spaces.
- Touched: `textedit/encode.rs`, `textedit/font.rs`, `tests/textedit_glyphs.rs`, `TASKS.md`; earlier pre-ownership `textedit/write.rs` work is now P2-owned.
- Next: (1) have P2 match edited placeholders across affected show-ops; (2) rerun the all-characters test and TT5/TT7 sweep cases, fixing any remaining code collisions; (3) verify per-glyph ink and resource identity across all corpus fonts, then update this status.
P3 STATUS: done — 16/16 `tests/textedit_parse.rs` pass. parse.rs has a content-stream lexer (operator byte offsets match harumi's SpanId) and an interpreter (q/Q, cm, Tm/Td/TD/T*/'/", Tc/Tw/Tz/TL/Ts, fill colour, Form XObjects with /Matrix and own /Resources nested to depth 12, state carried across a /Contents array). decode.rs adds FontDecoder (lopdf ToUnicode/Encoding/Differences/MacRoman; /Widths, /W+/DW, Type3 FontMatrix). `refine_spans` sets true baselines (rotation 0), fixes per-code decoding when char counts agree, and adds read-only Form XObject spans (SpanId.stream_index >= 1<<24); `ensure_editable` refuses Type3 and Form spans. Needed two one-line hooks in mod.rs (`refine_spans` in text_spans, `ensure_editable` in prepare_edit). Other suites: textedit.rs `printable_ascii_and_mac_roman_symbols...` (P1) and textedit_layout.rs `centred_and_right_aligned...` (P2) fail identically with my code disabled. Untested: editing Form XObject text (refused for now); baseline on rotated pages (unchanged); AES/V4 encryption; Type0 with non-Identity CMaps (assumed 2-byte codes); Std14 widths inside forms (0.556 em estimate, so form-span rect widths are approximate). 17/17 now, incl. the std14 hyphen regression.
ENGINE STATUS (claude; owns textedit/** incl. mod.rs, write.rs, encode.rs, font.rs, layout.rs since 2026-12-14): `cargo test -p folio-core` fully green: 72 pass, 1 ignored (`review_corpus_integrity`). Changes:
- (1) `EditOptions { fit_width }` (Default = off) with `edit_span_with`/`preview_edit_with`; `edit_span`/`preview_edit` keep natural width. Without fit_width, centred and right-aligned lines keep their anchor (`layout.rs::detect_alignment`: neighbour edges first, then position on page; shift via a leading TJ adjustment; unrotated pages and horizontal text only).
- (2) TT5/TT7: `write.rs::rewrite_span_in_place` now rewrites exactly the span's own show ops (selected via the interpreter's records from SpanId, matched across split Tj/TJ and marked content with whitespace ignored). Simple fonts with added glyphs encode codes directly (`encode.rs::encode_simple_font_text`) instead of a placeholder search; `replace_simple_font_codes` is gone. Widths come from the font's /Widths, or harumi's measured run plus PDFKit's rect for std14. The all-characters corpus test passes. Its rotated-90 failure was a fixture issue: Quartz clips to `0 0 612 792 re W n`, so `wide_font_fixture` now widens that clip as well.
- (3) Paragraph hard line breaks (P6 issue) are done.
- (4) Performance: `textedit/cache.rs` caches one harumi parse (`as_lopdf()` serves our interpreter) plus per-page spans in `PdfDocument`. An in-place edit invalidates only that page; resubset and substitute edits clear everything. Text colours are computed once per stream instead of once per fragment. Release perf: text-150p spans average 6.3 ms/page (p95 4.4), mixed-40p 4.9 (p95 3.0), and edit+save is 18–32 ms. The first call per document still takes 95–495 ms (PDFKit warm-up plus one parse).
- (5) P9 S2 (repeated strings get the nearest PDFKit run, each run used once) and S3 (explicit `/Rotate 0` wins over the parent) are fixed; both review tests pass.
- Untested: anchor keeping on rotated pages (left only); Tw-justified lines; std14 widths inside Form XObjects. `review_pdf_inputs` encrypted test failed once in a full run, then passed 18/18 in isolation; cause unknown.
P8 STATUS (paragraph editing, claude/parse): 9/9 `tests/textedit_paragraph.rs` pass (fit_width fixed; hard line breaks added). New `textedit/paragraph.rs`: `paragraphs(page)` groups lines with the same font/size/colour, a regular leading and a shared left, centre or right edge (two-column safe). `edit_paragraph(id, text)` re-wraps to the column with the font's /Widths (wrapping the original text reproduces the PDF's own line breaks), edits kept lines with `edit_span`, blanks removed lines' show ops, and adds lines as a copy of the last line's text state moved by the leading (placeholder = its codes reversed, then `edit_span`). It rolls back to the original bytes on any error. Also `wrap_paragraph_text`. Verified on multiline-paragraph.pdf: same line count, +2 lines, −3 lines, save/reopen; font resource, size, left edge and 19pt leading kept; heading untouched. Rendered by eye: right font and spacing, but shorter lines are stretched (the P2 issue). Hooks in mod.rs for core: `mod paragraph;` + `pub use paragraph::{Paragraph, ParagraphAlign, ParagraphId, ParagraphOutcome};`. Untested: centre/right paragraphs (added lines copy the last line's x, so alignment follows whatever edit_span does); new glyphs not in the subset (widths fall back to the average); rotated pages; justified text (Tw); paragraphs with a hanging first line.
FIXED (engine/claude): `edit_paragraph` and `wrap_paragraph_text` treat `\n` (and `\r\n`) as hard breaks. Each hard line wraps on its own, an empty hard line stays a blank line one leading step tall, and trailing blank lines are dropped. Tests: `explicit_newlines_are_hard_line_breaks`, `empty_hard_line_leaves_a_blank_line_at_the_leading`. P6 can allow these commits now. ISSUE (from P6): `textedit/paragraph.rs` `Measure::wrap` uses `split_whitespace`, so `edit_paragraph` silently discards explicit newlines entered in the multiline editor. Please preserve explicit line breaks, including consecutive breaks, when rewrapping. The editor currently refuses to commit text containing them to prevent data loss.
Added corpus and lopdf-fixture coverage for centre/right anchors, untouched TJ text, mixed fonts, multi-op spans, width changes, and Tz retention in `crates/folio-core/tests/textedit_layout.rs`.
Run: 7 passed, 2 failed: centre anchor moves 33.31pt; untouched TJ array is flattened (3 elements become 1).
Fit-width coverage currently verifies existing 50% Tz affects edited width; optional Tz insertion is not exposed by the edit API.
The required fixes are in textedit/mod.rs and write.rs, outside P2's assigned textedit/layout.rs; no layout module implementation can reach those paths without caller changes.
HANDOFF — P2
- Works: selected show ops are rewritten in the original content stream; untouched TJ arrays/kerning survive; center/right anchors fit via inserted/restored Tz. `textedit_layout`: 9/9 pass.
- Full-suite failure: `cargo test -p folio-core --test textedit` → `printable_ascii_and_mac_roman_symbols_render_in_every_corpus_font`; TT5 simple-font replacement reports `placeholder text was not unique ... (0 matches for 102 characters)`, likely the P1 simple-font code replacement path.
- Files touched: `textedit/write.rs`, `textedit/mod.rs` (no API signature changes), `tests/textedit_layout.rs`, `TASKS.md`.
- Next: (1) ask P1 to fix/report TT5 placeholder mapping; (2) rerun `cargo test -p folio-core --test textedit_layout` and the failing corpus test; (3) rerun `cargo test -p folio-core` and update P2 status.

| Piece | Agent (pane) | Owns (only these files) | Done when |
|---|---|---|---|
| P1 Encoding & glyphs | core — codex (wD:p1) | textedit/encode.rs, textedit/font.rs (NOT write.rs), tests/textedit_glyphs.rs | every printable ASCII + ‘’“”–—€ typed into each corpus font extracts exactly, has ink, same font resource; missing-font fallback tested |
| P2 Layout & width | layout — codex (wD:p4) | textedit/layout.rs, textedit/write.rs, wiring in mod.rs, tests/textedit_layout.rs | longer/shorter text keeps left/centre/right alignment of the original line; TJ kerning arrays preserved for untouched glyphs; a line mixing fonts (bold word inside) edits correctly; optional fit-to-width via Tz; spans that cross several Tj/TJ ops |
| P3 Parse & decode robustness | parse — claude (wD:p5) | textedit/parse.rs, textedit/decode.rs, tests/textedit_parse.rs | text inside Form XObjects, nested q/Q + cm, Type3 fonts (detect, read-only), ToUnicode bfrange/bfchar arrays, object streams, incremental-update PDFs, encrypted (owner-pw-less) PDFs all decode to the same text PDFKit extracts |
| P4 Real-world corpus | home — agy (wD:p3) | fixtures/realworld/**, fixtures/realworld/MANIFEST.md | ≥10 PDFs from different producers made on this Mac: Chrome headless print-to-pdf (Skia, Type0), Safari/WebKit, PDFKit/CoreText, textutil+cupsfilter, Swift CGPDFContext with CID fonts, a form-heavy invoice, a 2-column layout, small text 7pt, large headings, ligatures (fi/fl), kerned text |
| P5 QA sweep (independent verifier) | qa — agy (wD:p6) | scripts/sweep.sh, scripts/sweep_report.md, crates/folio-core/examples/sweep.rs | for every span of every PDF in fixtures/fonts + fixtures/realworld: edit to (a) a reordering of its own chars, (b) text with new chars, (c) shorter, (d) longer; run scripts/editcheck.swift; write a pass/fail table with failure reasons; never fixes engine code, files issues in TASKS.md under the owning piece |
| P6 Editor UI fidelity | editor — copilot (wD:p2) | crates/folio-app/src/editor/** | inline editor shows the line in matching family/size/weight/colour at every zoom; live preview via preview_edit while typing; caret, selection, arrows, Home/End, Cmd+A; Enter commits, Esc cancels, Cmd+Z/Cmd+Shift+Z; badge for original/substituted; double-click a word selects it |

P6 STATUS: P6c blocked pending green build — `cargo build` currently fails in `main.rs:45`: `App` has no `on_open_urls` method; `main.rs` is outside P6's lane.
P6c needs a public CORE read-only reason for Type3, Form XObject, and other unsupported spans; requested under P3 below. Hover badges and GPUI sweep not yet started.
Save/Save As preserve edited font resources and stage annotations atomically; the GPUI sweep is 42/51, with all 17 previous Save As failures fixed and nine CORE failures still filed under P2.
P10 hooks ready: `EditorView::is_dirty()`, `EditorView::path()`, `EditorView::save_to_current_path(cx) -> Result<(), String>`, and GPUI `cx.observe(&editor, ...)` for state/path changes. The editor updates its native title and preserves `<path>.bak` before first overwrite.
Before the concurrent `main.rs` change, `cargo test -p folio-app` passed 38 tests, with 1 ignored; `cargo test -p folio-core` previously failed `review_duplicate_span_rect` (already filed under P2).
Untested: spans after the first three, complex existing AcroForms/annotation combinations, visual typography/alignment, and paragraph explicit-newline round-trip (blocked on P8).
ISSUE (from P10): please expose app-shell hooks for unsaved-close handling (`is_dirty` and save-to-current-path with a result), update the native window title when path/dirty state changes (`name` / `name •`), and keep `<path>.bak` before the first overwrite save. P10 needs these for Cmd+W and native close/quit Save/Don't Save/Cancel prompts.
P10 STATUS: complete — Home presents “Open a PDF to edit” with More tools collapsed. Bundle registers PDF Editor handling and a generated Folio.icns; Application::on_open_urls queues cold-launch URLs and opens PDFs in Edit text mode. Cmd+O, Cmd+S, Cmd+Shift+S, Cmd+W, Cmd+Q, native close prompts, dirty title tracking, atomic save/first-save backup wired through P10 hooks. Verified: cargo test -p folio-app (39 passed, 1 ignored), cargo check, bundle build, plist lint, icon type, and cold LaunchServices open -a with fixtures/fonts/quartz-mixed.pdf. Screenshot unverified: scripts/shot.sh reached the app window, but screencapture reported “could not create image from window”.
ISSUE (from P6, owner layout): `cargo build` and `cargo test -p folio-app` fail in `main.rs:45` because `&mut gpui::App` has no `on_open_urls` method. GPUI exposes `on_open_urls` on the application builder instead (`gpui-pre/src/app.rs:364`).
`cargo test -p folio-app`: 37 passed, 1 ignored, including GPUI checks for hidden/revealed tools, PDF drop navigation, and Cmd+O.
Blocked: Cmd+W/native close Save/Don't Save/Cancel, edited title marker, and first-save `.bak` depend on P6's requested hooks.

P6 UI sweep: `cargo test -p folio-app realworld_and_fonts_ui_sweep -- --ignored --nocapture`.
Each case independently opens the original, clicks span 0/1/2, replaces it with two reversed existing non-space characters, uses the Save As dialog, then reopens and checks page text and resource. P=pass; E=CORE commit/text failure. Outputs are `target/tmp/ui-sweep/<name>.pdf` (last saved case per file); full per-case log: `target/tmp/ui-sweep/results.log`.

| PDF | span 0 | span 1 | span 2 |
|---|---|---|---|
| fonts/multiline-paragraph.pdf | P | P | P |
| fonts/quartz-mixed.pdf | P | P | P |
| fonts/rotated-90.pdf | P | P | P |
| fonts/std14-helvetica.pdf | P | P | P |
| fonts/type0-identity.pdf | P | P | P |
| realworld/01-chrome-article.pdf | P | P | P |
| realworld/02-chrome-two-column.pdf | E | P | P |
| realworld/03-chrome-ligatures-kerning.pdf | P | P | P |
| realworld/04-chrome-invoice-form.pdf | E | E | E |
| realworld/05-webkit-report.pdf | P | P | P |
| realworld/06-webkit-two-column.pdf | P | P | P |
| realworld/07-coretext-kerned-ligatures.pdf | P | P | E |
| realworld/08-coretext-cid-cjk.pdf | E | E | E |
| realworld/09-pdfkit-contract-rotated.pdf | P | P | E |
| realworld/10-textutil-cupsfilter.pdf | P | P | P |
| realworld/11-appkit-print-op.pdf | P | P | P |
| realworld/12-cid2-type0-invoice.pdf | P | P | P |

RESOLVED (P6, editor Save As): all 17 formerly renamed-resource cases pass after saving edited bytes directly and preserving original page contents/resources when staging annotations.

P4 Status: done — built 12 real-world PDFs in `fixtures/realworld/` (Chrome headless Skia Type0, Safari/WebKit `WKWebView.createPDF`, Swift CoreText/Quartz, CGPDFContext CIDFontType0, PDFKit form-heavy + Rotate 90, `textutil`+`cupsfilter` `cgtexttopdf`, AppKit `NSPrintOperation`, and multi-font `Type0/CIDFontType2` invoice with `TJ` kerning) plus `fixtures/realworld/MANIFEST.md`. Verified all 12 files with `python3 -I scripts/fontcheck.py fixtures/realworld/*.pdf` and Apple `PDFDocument` line extraction + non-white ink rendering (`300`–`4281` sampled ink pixels per page). Untested: round-trip `edit_span` / `scripts/editcheck.swift` edits against these 12 PDFs (assigned to P5 QA sweep).

P5 STATUS: done — built `crates/folio-core/examples/sweep.rs`, `scripts/sweep.sh`, and `scripts/sweep_report.md` running 4 edit cases (`a_reorder`, `b_new_chars`, `c_shorter`, `d_longer`) through `scripts/editcheck.swift` across all 17 PDFs (5 `fixtures/fonts/` + 12 `fixtures/realworld/`, 221 spans, 884 cases). Results: `fixtures/fonts/` = 82 PASS / 14 FAIL / 0 SKIP (96 cases); full 17-PDF sweep = 379 PASS / 308 FAIL / 197 SKIP (884 cases, skips mostly whitespace-only spans in `10-textutil-cupsfilter.pdf`). Filed all failures as ISSUEs below. Untested: multi-edit sequences on the same document, UI editor fidelity (P6), and re-running after P1/P2/P3 fixes land.

P7 STATUS: done — generated `fixtures/big/text-150p.pdf` (150 pages, 722 KB, 4,350 spans via Swift CoreText/CGPDFContext) and `fixtures/big/mixed-40p.pdf` (40 pages, 313 KB, 751 spans via Chrome headless Skia Type0), plus `crates/folio-core/examples/perf.rs`. Release `--example perf`: `text-150p.pdf` open `77.12 ms`, `text_spans` mean `518.05 ms/page` (min `357.29`, p95 `769.83`, max `1040.55`, total `77.71 s`, MISSES `<30 ms`), `edit_span` p1/p75/p150 `422.95 / 632.68 / 751.41 ms`, save `7.50 ms`, reload `1.25 ms` (edit+save `430.45–758.91 ms`, MISSES `<300 ms`). `mixed-40p.pdf`: open `0.99 ms`, `text_spans` mean `70.01 ms/page` (MISSES `<30 ms`), `edit+save` `69.59–72.35 ms`. Untested: edits requiring re-subsetting (`resubset=true`) on 150p/40p files and debug-mode render timings.

P9 STATUS: extended review complete (read-only for `textedit/**`). Added tests for malformed/truncated and bad-xref inputs, object-stream and empty-user-password encrypted edit/save/reload, q/Q + BT/ET balance, untouched TJ preservation, and a full fixtures/fonts + fixtures/realworld span sweep. Input robustness 3/3 and the minimal stream-integrity test pass. The full ignored sweep ran: successful edits saved/reloaded with balanced graphics/text state and preserved non-show state; the aggregate fails on known edit errors (including read-only form/empty spans and the tracked multi-op/font issues). The earlier duplicate-rectangle and explicit `/Rotate 0` tests still fail as expected. No source edits. Untested: malformed content-stream fuzzing and AES/V4 encryption.

### Issues filed by P5 (qa)

#### Under P1 Encoding & glyphs
- ISSUE (from qa): `fixtures/fonts/quartz-mixed.pdf` p0 s4 (`/TT5 AAAAAF+HelveticaNeue-Bold`) and p0 s7 (`/TT7 AAAAAH+HelveticaNeue-Italic`) fail all 4 cases: `b_new_chars` errors with `edit_span: placeholder text was not unique for font TT5 (0 matches for 12 characters)` / `font TT7 (0 matches for 12 characters)`, while `a_reorder`, `c_shorter`, `d_longer` return `Ok(font_preserved=true)` without modifying the content stream (PDFKit text stays unchanged). Same `placeholder text was not unique (0 matches)` error also hits `fixtures/realworld/08-coretext-cid-cjk.pdf` p0 s0 (`TT1`), `09-pdfkit-contract-rotated.pdf` p0 s2/s3 (`TT3`), and `10-textutil-cupsfilter.pdf` p0 s0..s3 (`TT1`, `9277 matches for 12 characters`).
- ISSUE (from qa): `fixtures/fonts/std14-helvetica.pdf` p0 s0 (`/F1 Helvetica`) and p0 s2 (`/F2 Helvetica-Bold`) fail Check D on `a_reorder`, `c_shorter`, `d_longer` (6 cases): verified `after.pdf` keeps text on `/F1`/`/F2` in the content stream as hex strings, but ASCII `'-'` (`U+002D`) is encoded as `0xAD` (WinAnsi soft hyphen `sfthyphen`) instead of `0x2D` (`hyphen`), so `editcheck.swift` `decodePdfBytes` decodes `\u{00AD}` instead of `'-'` and fails to match.
  - FIXED (P3, 2026-12-14): the engine was at fault, not the checker. harumi's `replace_text_preserve_font` writes `-` as 0xAD, which PDFKit and editcheck read as U+00AD. New `textedit/std14.rs::fix_winansi_hyphens` rewrites 0xAD→0x2D in that font's show strings for simple WinAnsi fonts (skipped if the user typed U+00AD or Differences remap 0x2D/0xAD). Wired by one line in mod.rs after `repair_stream_lengths`, because the bytes come from harumi in prepare_edit, not encode.rs. Verified: te_probe + editcheck pass A/B/C/D on all 6 reported cases (s0/s2 × reorder/shorter/longer) plus all 4 spans with ASCII and `Café “quoted” – €5`. Regression test: `textedit_parse.rs::winansi_edit_keeps_ascii_hyphen_as_0x2d`.
- ISSUE (from qa): `fixtures/realworld/12-cid2-type0-invoice.pdf` p0 s0..s8 (`b_new_chars`): `edit_span` returns `Ok(font_preserved=true, resubset=true)` on `/F1`, `/F2`, `/F3`, yet spans 1..8 leave PDFKit text completely unchanged (Check A/B/C/D fail) and span 0 changes 5,285 pixels outside the span bbox (Check A/B fail).
- ISSUE (from qa): `fixtures/realworld/01-chrome-article.pdf` p0 s0 (`F4`) and `02-chrome-two-column.pdf` p0 s1 (`F4`) fail `d_longer` with `char ' ' not found in font 'F4' ToUnicode mapping; font may be subsetted`; `09-pdfkit-contract-rotated.pdf` p0 s5 (`TT6`, `ToUnicode=True`) fails `b_new_chars`/`d_longer` with `char 'x' not found in font 'TT6' ToUnicode mapping`.
- ISSUE (from qa): CFF / Type1 / synthetic-name fonts error instead of substituting an installed fallback font: `04-chrome-invoice-form.pdf` (`AAAAAB..F+font0000000030d011ef`) errors with `missing required glyphs and no suitable installed font was found`; `08-coretext-cid-cjk.pdf` p0 s1 (`HiraginoSans-W3`, `Type0/CIDFontType0`) errors with `CFF fonts are not supported by subsetter`, and p0 s2 (`PingFangSC-Regular`, `Type1`) errors with `required table glyf not found` (plus `a_reorder`/`c_shorter` on `/C2` lose ink in Check C).
- ISSUE (from qa): Ligature/glyph ink drops in `09-pdfkit-contract-rotated.pdf` p1 s2 (`/TT8`, `"fi"` -> `"if"`/`"f"` Check C missing ink `["f"]`) and `03-chrome-ligatures-kerning.pdf` p0 s0 (`"WAFFLE OFFICE PROFILE"`, `d_longer` Check C missing ink `["F", "L"]`).
- FIXED (engine/claude): edit+save takes 18–28 ms on text-150p in release. - ISSUE (from P7): `edit_span` + `save` on `fixtures/big/text-150p.pdf` takes `430.45 ms` (p1), `640.18 ms` (p75), and `758.91 ms` (p150) in `--release` (target `< 300 ms`). `save()` itself is `7.50 ms`, while `prepare_edit` + `write.rs` (`materialize_identity_cid_maps`, `harumi::Document::save_to_bytes`, and `repair_stream_lengths` calling `lopdf::Document::load_mem` + scanning all 150 pages/streams + `pdf.save_to`) re-parse and re-serialize the entire 150-page PDF multiple times, scaling linearly with page number.

#### Under P2 Layout & width
- FIXED (engine/claude): nearest unused PDFKit run per span. - ISSUE (from P9 engine review, S2): `textedit/mod.rs:209` matches each extracted span to the first PDFKit run with equal text only. Two identical strings at different positions therefore receive the same first-run rectangle; `tests/review_duplicate_span_rect.rs::duplicate_text_spans_keep_their_own_rectangles` fails (both boxes start at x=72 although the second string starts at x=320). This gives the editor incorrect hit targets and feeds incorrect geometry into edit alignment.
- ISSUE (from P6, owner parse): GPUI preview/commit fails for `02-chrome-two-column.pdf` s0 and `04-chrome-invoice-form.pdf` s2 with ambiguous identical occurrences; `04` s0/s1, `08-coretext-cid-cjk.pdf` s0/s2 and `09-pdfkit-contract-rotated.pdf` s2 report that the replacement show operation cannot be located; `08` s1 cannot map the Japanese line to show operations. `07-coretext-kerned-ligatures.pdf` s2 returns success but in-memory and saved page text both lack replacement `IW`. Exact errors are in `target/tmp/ui-sweep/results.log`.
- ISSUE (from qa): `edit_span` matches by text string across the page rather than targeting `SpanId (page, stream_index, first_op_index)`, failing with `the selected text is ambiguous (N identical occurrences)` on `01-chrome-article.pdf` (`' or'`), `02-chrome-two-column.pdf` (`'T'`), `03-chrome-ligatures-kerning.pdf` (`'T'`, `'Y'`), and `04-chrome-invoice-form.pdf` (`'1'`, `'2'`, `'4'`, `'$450.00'`), and failing with `the selected text could not be matched in its content stream` on `11-appkit-print-op.pdf` p0 s5 (`TT5`).
- ISSUE (from qa): Spans split across multiple `BT..ET` / `/Span << /ActualText ( ) >> BDC` ops (`quartz-mixed.pdf` TT5/TT7, `05-webkit-report.pdf` TT3, `08-coretext-cid-cjk.pdf` TT1, `09-pdfkit-contract-rotated.pdf` TT3) and silent no-op edits (`04-chrome-invoice-form.pdf` s1/s4, `05-webkit-report.pdf` s2/s5, `06-webkit-two-column.pdf` s6, `07-coretext-kerned-ligatures.pdf` s0, `08-coretext-cid-cjk.pdf` s0, `09-pdfkit-contract-rotated.pdf` s2/s3, `10-textutil-cupsfilter.pdf` s0..s2) return `Ok` without updating page text; `01-chrome-article.pdf` p0 s7 (`d_longer`) also had `preview_edit != edit_span outcome`.
- ISSUE (from qa): `text_spans` emits whitespace-only spans (`''` / spaces) in `04-chrome-invoice-form.pdf` (s6, s7) and `10-textutil-cupsfilter.pdf` (58 spans), which fail `b_new_chars` with `could not be re-subset uniquely (0 matches)`.
- ISSUE (from qa): Longer/new text overflows or clips adjacent pixels/ink in `01-chrome-article.pdf` (`p0 s3/s5/s10..s14`, `p1 s1`), `02-chrome-two-column.pdf` (`p0 s3/s5/s9/s14`), `03-chrome-ligatures-kerning.pdf` (`p0 s2`), `05-webkit-report.pdf` (`p0 s2`), `09-pdfkit-contract-rotated.pdf` (`p1 s2`), and `10-textutil-cupsfilter.pdf` (`p0 s0..s2`) (Check B `13..144` changed pixels outside bbox and/or Check C missing ink on trailing chars).

#### Under P3 Parse & decode robustness
- ISSUE (from P6c): please expose a public, lightweight span editability API with a user-displayable read-only reason (e.g. `PdfDocument::span_read_only_reason(&SpanId) -> Result<Option<String>>`) covering Type3, Form XObject and other unsupported spans. `ensure_editable` and `FORM_STREAM_BASE` are private; `preview_edit` performs a full rewrite and can fail for text-specific reasons, so it is not a reliable or efficient hover capability query.
- FIXED (engine/claude): the nearest /Rotate wins, including an explicit 0. - ISSUE (from P9 engine review, S3): `textedit/parse.rs:164` uses `rotation == 0` to mean “not found yet”, so explicit `/Rotate 0` on a page is treated as absent and an inherited parent `/Rotate 90` wins. `tests/review_page_rotation_override.rs::explicit_page_rotate_zero_overrides_parent_rotation` fails: the explicit-zero page's span baseline is 94.76 instead of 92.00 for the same unrotated page. This also feeds the wrong rotation into edit layout decisions.
- ISSUE (from qa): `text_spans` decoded text diverges from PDFKit `page.string` (newlines inserted mid-heading, dropped spaces on wide kerning, or ligature mismatch) on `01-chrome-article.pdf` p0 s0/p1 s0 (`'Folio\nArchitecture\nOverview'`), `02-chrome-two-column.pdf` p0 s1 (`'wo-Column\nQuarterly\nBrief'`), `03-chrome-ligatures-kerning.pdf` p0 s12 (`'TRACKED SECTION SUBTITLE WITH EXTRA SPAC'`), `04-chrome-invoice-form.pdf` p0 s0 (`'INVOICE\n#FOL-2026-014'`), `07-coretext-kerned-ligatures.pdf` p0 s2 (`'WIDE KERNED SUBTITLE'`), `08-coretext-cid-cjk.pdf` p0 s2 (`PingFangSC-Regular`), and `09-pdfkit-contract-rotated.pdf` p0 s5 (`'ffl'`), causing Check A/D `old text not found in before.pdf`.
- FIXED (engine/claude): spans average 6.3 ms/page on text-150p and 4.9 ms/page on mixed-40p (release); only the first call per document is slow. - ISSUE (from P7): `text_spans(page)` misses the `< 30 ms/page` target on both large fixtures in `--release`: `text-150p.pdf` averages `518.05 ms/page` (`357.29 ms` min, `769.83 ms` p95, `1040.55 ms` max, `77.71 s` total for 150 pages) and `mixed-40p.pdf` averages `70.01 ms/page` (`41.75 ms` min, `90.19 ms` p95, `170.40 ms` max). Root causes: `text_spans` clones `textedit_source_bytes` and parses the entire document from scratch in both `lopdf::Document::load_mem` and `harumi::Document::from_bytes` per page call, and `parse.rs::source_text_color` re-decompresses and re-tokenizes the page content stream from offset 0 for every `TextFragment`.

Rules: touch only your files; another piece's bug goes in TASKS.md under that piece as
`ISSUE (from <agent>): ...`. Until SPLIT DONE, P2/P3 write failing tests and read code
only. No commits (orchestrator commits). No installs, no sudo, no rm -rf.
