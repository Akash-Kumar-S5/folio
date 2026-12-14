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
ENGINE STATUS, round 3 (claude, 2026-12-14 ~20:45 IST): `cargo test -p folio-core --no-fail-fast`: all engine and review tests pass. The one failure is `review_save_atomic` (document.rs save, owner P6, not textedit). Private sweep with scripts/sweep.sh logic: 540 PASS / 54 FAIL / 6 SKIP, **0 ENGINE errors** (QA report: 469/125, 21 engine errors). The 54 are checker-side, see notes. New:
- `PdfDocument::span_read_only_reason(&SpanId) -> Result<Option<String>>` (P6c): Type3, Form XObject, no visible text; Err for stale ids.
- `PdfDocument::page_rotation(page) -> Result<u16>` (P6e): nearest /Rotate incl. inheritance and explicit 0, normalised to 0/90/180/270. Test in textedit_parse.rs.
- Ambiguous identical occurrences (qa, P6 issue 435): the span is first redrawn as a placeholder run that harumi's own search finds exactly once (`write.rs::make_span_unique`), then edited. 6/6 sweep cases pass.
- "could not add the missing glyphs" (qa, 9 cases): when harumi's re-subset silently adds nothing (per-glyph Chrome runs), the edit now falls back to substituting the full installed face (outcome reports `substitute_font`), instead of erroring or reporting false success (review_proptest `$125.00`→`Z`).
- CFF/OTF substitutes (08 CJK, Hiragino/PingFang): harumi only embeds glyf fonts, so a glyf TrueType face covering the new text is chosen (`font.rs::truetype_substitute`); re-subset is skipped for CFF faces.
- `09` TT6 symbolic font without /Encoding (`ffl` ligature): expansion is skipped (its codes go through the subset's own cmap), so the edit substitutes Helvetica Neue. Tried giving it a glyph-name /Encoding: CoreGraphics drew the wrong glyphs, so reverted. Simple-font expansion also no longer skips characters that existed only inside a ligature, and appends ToUnicode entries for new codes.
- Re-subset of a font shared across pages (Chrome maps its space glyph to U+000A): harumi lost or renumbered that mapping, randomly. Now harumi gets a copy with control mappings read as spaces, and `restore_resubset_unicode` puts every pre-existing glyph's original ToUnicode text back. `text_spans` shows control characters as spaces (raw text kept in the cache for edits). review_proptest passes.
- Span grouping: Chrome kerned glyphs (`T`+`wo-Column`, `AR T`) no longer split a line: the overlap tolerance is 0.3 em, and a word-sized gap with no space glyph adds a space.
- Earlier review items, all with passing review tests: WinAnsi codes from the font's /Encoding (encode.rs:72), inherited /Resources (encode.rs:82), stale /ActualText refreshed or removed (write.rs:353), `'`/`"` keep their T*/Tw/Tc (write.rs:481), /Contents coalesced only on the edited page (write.rs:54).
- Encrypted `review_pdf_inputs` "flake": not a flake. The single failure was the `EncryptionState::try_from(..).unwrap()` at review_pdf_inputs.rs:63, in a draft before the reviewer added the trailer /ID (RC4 V2 needs it). The current file passed 300 sequential and 240 parallel runs. No shared temp path is involved.
- Untested: rotated pages with centre/right alignment, AES, substitution quality on inline mid-word spans (longer text overlaps the next run; no reflow).
- ISSUE (from engine, owner P9 reviewer): `review_corpus_integrity` (ignored) fails on `quartz-mixed.pdf` "Helvetica Neue Bold section label.": the edit removes the stale `/ActualText` from a `BDC` that covered only a removed show op, which the S2 review asked for. The corpus test's in-order matcher treats the changed BDC operands as missing and then reports the next `Tm` as "lost or reordered". Please compare BDC property dicts without `/ActualText`. Its earlier "untouched TJ array lost" check also needs to allow spans that own several show ops.
- Note for qa: in the sweep, the remaining A/D "old text not found in before.pdf" results are editcheck matching limits: ligature glyphs (`ﬄ`), short or duplicated text (` or`, `4`) matched at another occurrence, and per-glyph Chrome text. `D: font resource changed to /HR0` is an expected, reported substitution for the uninstalled Chrome fonts `font0000000030d011ef`.

ENGINE STATUS, round 2 (claude; owns textedit/** incl. mod.rs, write.rs, encode.rs, font.rs, layout.rs since 2026-12-14): `cargo test -p folio-core` fully green: 72 pass, 1 ignored (`review_corpus_integrity`). Changes:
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

P6 STATUS: P6f multi-edit corpus sweep in progress; P6e 180-degree rotation detection remains blocked on the CORE rotation API.
Horizontal scaling is not implemented: GPUI has no transform for an interactive Input subtree, so a paint-only scale would misalign caret, selection, hit-testing and IME. A framework-level solution is requested below.
P6d verification: measured every span at 1x/2x, including individual lines for six multiline spans; unchanged normalized input no longer rewrites the PDF.
Untested: actual Type3/Form XObject hover interaction and screenshots (screen-recording permission unavailable).
FIXED (P11/layout): its find/replace GPUI regression now passes in the full app unit suite.
ISSUE (from P6, owner QA): `tests/review_save_paths.rs::close_dirty_state_includes_an_active_annotation_gesture` clicks a blank page in the default Edit text tool and never starts a gesture; select Rectangle first, then mouse-down. The editor's own GPUI regression selects Rectangle and verifies dirty/save/cancel successfully.
FIXED (engine round 3: `PdfDocument::page_rotation`) ISSUE (from P6e, owner CORE): please expose the current page rotation through a public `PdfDocument` API. P6e can detect vertical spans from geometry/width, but the public API does not expose `/Rotate`, so it cannot reliably identify 180-degree pages whose text width happens to match.
FIXED (CORE): concurrent `textedit/mod.rs` compile error has been resolved.
P6e STATUS: measured-width/vertical preview mode, floating input, staged rendered crop and 120 ms debounce are implemented. Native Apple font GPUI checks pass on quartz and rotated fixtures; UI sweep is 49/51 (`target/tmp/ui-sweep/p6-after-core-results.log`).
P6 data-loss fixes: read-only destinations are refused, deleted current paths are not recreated, symlinks are preserved, pending gestures/images guard close and save, and combined undo/redo history is capped at 50 entries / 200 MiB with a visible truncation warning.
Verification: `cargo build` passes; app unit tests pass 56/56. Full `cargo test -p folio-app` has one QA test failure described above; UI sweep has the two existing CORE extraction failures. Untested: 180-degree page detection (blocked on CORE rotation API) and screenshot appearance. Crop rendering currently renders full pages before extracting the changed region because CORE has no region-render API.
### P6d typography measurements

Actual GPUI AppleTextSystem and inline Input layout, page 1; width error is signed against the PDF rectangle, baseline error is signed pixels. Each pair is zoom 1x / 2x; N/A means multiline/normalized original cannot be shaped as a single line. Family marked * is fallback. The refreshed measurement (`target/tmp/p6d-metrics-lines.log`) produced identical single-line values to this table.

| File | Span | Family chosen | Width error % (1x / 2x) | Baseline error px (1x / 2x) |
|---|---:|---|---:|---:|
| fonts/multiline-paragraph.pdf | 0 | Georgia | -0.00 / -0.00 | -0.22 / 0.06 |
| fonts/multiline-paragraph.pdf | 1 | Georgia | 0.00 / 0.00 | 0.04 / -0.43 |
| fonts/multiline-paragraph.pdf | 2 | Georgia | 0.00 / 0.00 | 0.04 / -0.43 |
| fonts/multiline-paragraph.pdf | 3 | Georgia | 0.00 / 0.00 | 0.04 / -0.43 |
| fonts/multiline-paragraph.pdf | 4 | Georgia | -0.00 / -0.00 | 0.04 / -0.43 |
| fonts/quartz-mixed.pdf | 0 | Georgia | 0.04 / 0.04 | 0.18 / -0.15 |
| fonts/quartz-mixed.pdf | 1 | Georgia | -0.00 / -0.00 | 0.04 / -0.43 |
| fonts/quartz-mixed.pdf | 2 | Georgia | -0.05 / -0.05 | 0.04 / -0.43 |
| fonts/quartz-mixed.pdf | 3 | Helvetica Neue | 0.00 / 0.00 | -0.20 / -0.39 |
| fonts/quartz-mixed.pdf | 4 | Helvetica Neue | 0.00 / 0.00 | -0.07 / -0.15 |
| fonts/quartz-mixed.pdf | 5 | Courier New | -0.00 / -0.00 | -0.31 / -0.11 |
| fonts/quartz-mixed.pdf | 6 | Georgia | 0.00 / 0.00 | 0.04 / -0.43 |
| fonts/quartz-mixed.pdf | 7 | Helvetica Neue | 0.00 / 0.00 | -0.04 / -0.07 |
| fonts/rotated-90.pdf | 0 | Courier New | 2177.51 / 2177.51 | -0.46 / 0.09 |
| fonts/rotated-90.pdf | 1 | Helvetica Neue | 1575.62 / 1575.62 | 0.03 / -0.44 |
| fonts/rotated-90.pdf | 2 | Georgia | 1302.95 / 1302.95 | -0.17 / -0.33 |
| fonts/std14-helvetica.pdf | 0 | Helvetica | 0.02 / 0.02 | -0.10 / -0.20 |
| fonts/std14-helvetica.pdf | 1 | Helvetica | 0.01 / 0.01 | 0.01 / 0.02 |
| fonts/std14-helvetica.pdf | 2 | Helvetica | -0.01 / -0.01 | 0.01 / 0.02 |
| fonts/std14-helvetica.pdf | 3 | Helvetica | 0.02 / 0.02 | 0.01 / 0.02 |
| fonts/type0-identity.pdf | 0 | Georgia | 0.01 / 0.01 | -0.22 / 0.06 |
| fonts/type0-identity.pdf | 1 | Georgia | 0.02 / 0.02 | 0.04 / -0.43 |
| fonts/type0-identity.pdf | 2 | Georgia | 0.01 / 0.01 | 0.04 / -0.43 |
| fonts/type0-identity.pdf | 3 | Georgia | 0.02 / 0.02 | 0.04 / -0.43 |
| realworld/01-chrome-article.pdf | 0 | Helvetica Neue | N/A | N/A |
| realworld/01-chrome-article.pdf | 1 | Georgia | 0.00 / 0.00 | 0.01 / 0.02 |
| realworld/01-chrome-article.pdf | 2 | Georgia | 0.00 / 0.00 | 0.01 / 0.02 |
| realworld/01-chrome-article.pdf | 3 | Georgia | 0.00 / 0.00 | -0.24 / 0.02 |
| realworld/01-chrome-article.pdf | 4 | Georgia | 0.00 / 0.00 | -0.24 / 0.02 |
| realworld/01-chrome-article.pdf | 5 | Georgia | 0.00 / 0.00 | 0.01 / 0.02 |
| realworld/01-chrome-article.pdf | 6 | Georgia | 0.00 / 0.00 | 0.01 / 0.02 |
| realworld/01-chrome-article.pdf | 7 | Helvetica Neue | N/A | N/A |
| realworld/01-chrome-article.pdf | 8 | Georgia | -1.51 / -1.51 | -0.24 / 0.02 |
| realworld/01-chrome-article.pdf | 9 | Georgia | -16.84 / -16.84 | -0.24 / 0.02 |
| realworld/01-chrome-article.pdf | 10 | Georgia | -2.41 / -2.41 | -0.24 / 0.02 |
| realworld/01-chrome-article.pdf | 11 | Georgia | 0.00 / 0.00 | -0.24 / 0.02 |
| realworld/01-chrome-article.pdf | 12 | Courier New | 0.01 / 0.01 | 0.41 / -0.18 |
| realworld/01-chrome-article.pdf | 13 | Courier New | 0.01 / 0.01 | 0.41 / -0.18 |
| realworld/01-chrome-article.pdf | 14 | Courier New | 0.00 / 0.00 | 0.41 / -0.18 |
| realworld/01-chrome-article.pdf | 15 | Georgia | 0.00 / 0.00 | -0.24 / 0.02 |
| realworld/01-chrome-article.pdf | 16 | Georgia | 0.00 / 0.00 | -0.06 / -0.12 |
| realworld/02-chrome-two-column.pdf | 0 | Helvetica Neue | -0.00 / -0.00 | 0.10 / 0.19 |
| realworld/02-chrome-two-column.pdf | 1 | Helvetica Neue | N/A | N/A |
| realworld/02-chrome-two-column.pdf | 2 | Georgia | 0.00 / 0.00 | -0.12 / 0.27 |
| realworld/02-chrome-two-column.pdf | 3 | Georgia | 0.00 / 0.00 | -0.12 / 0.27 |
| realworld/02-chrome-two-column.pdf | 4 | Helvetica Neue | 0.00 / 0.00 | 0.13 / -0.24 |
| realworld/02-chrome-two-column.pdf | 5 | Helvetica Neue | 0.00 / 0.00 | 0.13 / -0.24 |
| realworld/02-chrome-two-column.pdf | 6 | Helvetica Neue | 0.00 / 0.00 | 0.13 / -0.24 |
| realworld/02-chrome-two-column.pdf | 7 | Helvetica Neue | 0.00 / 0.00 | 0.13 / -0.24 |
| realworld/02-chrome-two-column.pdf | 8 | Helvetica Neue | 0.00 / 0.00 | -0.12 / -0.24 |
| realworld/02-chrome-two-column.pdf | 9 | Helvetica Neue | 0.00 / 0.00 | -0.12 / -0.24 |
| realworld/02-chrome-two-column.pdf | 10 | Helvetica Neue | 0.00 / 0.00 | -0.12 / -0.24 |
| realworld/02-chrome-two-column.pdf | 11 | Helvetica Neue | 0.00 / 0.00 | -0.12 / -0.24 |
| realworld/02-chrome-two-column.pdf | 12 | Helvetica Neue | 0.00 / 0.00 | 0.13 / -0.24 |
| realworld/02-chrome-two-column.pdf | 13 | Courier New | 0.00 / 0.00 | -0.10 / -0.21 |
| realworld/02-chrome-two-column.pdf | 14 | Courier New | 0.00 / 0.00 | -0.10 / -0.21 |
| realworld/02-chrome-two-column.pdf | 15 | Helvetica Neue | 0.00 / 0.00 | 0.09 / -0.33 |
| realworld/03-chrome-ligatures-kerning.pdf | 0 | Georgia | 2.43 / 2.43 | -0.28 / -0.07 |
| realworld/03-chrome-ligatures-kerning.pdf | 1 | Georgia | 0.00 / 0.00 | -0.12 / 0.27 |
| realworld/03-chrome-ligatures-kerning.pdf | 2 | Georgia | -0.00 / -0.00 | 0.13 / -0.23 |
| realworld/03-chrome-ligatures-kerning.pdf | 3 | Georgia | -0.00 / -0.00 | 0.13 / -0.23 |
| realworld/03-chrome-ligatures-kerning.pdf | 4 | Helvetica Neue | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/03-chrome-ligatures-kerning.pdf | 5 | Helvetica Neue | -0.00 / -0.00 | 0.16 / -0.18 |
| realworld/03-chrome-ligatures-kerning.pdf | 6 | Helvetica Neue | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/03-chrome-ligatures-kerning.pdf | 7 | Helvetica Neue | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/03-chrome-ligatures-kerning.pdf | 8 | Helvetica Neue | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/03-chrome-ligatures-kerning.pdf | 9 | Helvetica Neue | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/03-chrome-ligatures-kerning.pdf | 10 | Helvetica Neue | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/03-chrome-ligatures-kerning.pdf | 11 | Helvetica Neue | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/03-chrome-ligatures-kerning.pdf | 12 | Helvetica Neue | -21.66 / -21.66 | 0.31 / 0.13 |
| realworld/03-chrome-ligatures-kerning.pdf | 13 | Georgia | 0.00 / 0.00 | 0.19 / -0.12 |
| realworld/04-chrome-invoice-form.pdf | 0 | Helvetica * | N/A | N/A |
| realworld/04-chrome-invoice-form.pdf | 1 | Helvetica * | 1.42 / 1.42 | 0.24 / -0.02 |
| realworld/04-chrome-invoice-form.pdf | 2 | Helvetica * | -2.63 / -2.63 | 0.24 / -0.02 |
| realworld/04-chrome-invoice-form.pdf | 3 | Helvetica * | N/A | N/A |
| realworld/04-chrome-invoice-form.pdf | 4 | Helvetica * | 2.00 / 2.00 | -0.11 / -0.22 |
| realworld/04-chrome-invoice-form.pdf | 5 | Helvetica * | 3.77 / 3.77 | -0.11 / -0.22 |
| realworld/04-chrome-invoice-form.pdf | 6 | Courier New | 0.02 / 0.02 | -0.10 / -0.21 |
| realworld/04-chrome-invoice-form.pdf | 7 | Courier New | 0.02 / 0.02 | -0.10 / -0.21 |
| realworld/04-chrome-invoice-form.pdf | 8 | Courier New | 0.02 / 0.02 | -0.10 / -0.21 |
| realworld/04-chrome-invoice-form.pdf | 9 | Helvetica * | N/A | N/A |
| realworld/04-chrome-invoice-form.pdf | 10 | Courier New | 0.02 / 0.02 | 0.16 / -0.18 |
| realworld/04-chrome-invoice-form.pdf | 11 | Courier New | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/04-chrome-invoice-form.pdf | 12 | Courier New | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/04-chrome-invoice-form.pdf | 13 | Helvetica * | 0.04 / 0.04 | 0.45 / -0.10 |
| realworld/04-chrome-invoice-form.pdf | 14 | Courier New | 0.02 / 0.02 | 0.41 / -0.18 |
| realworld/04-chrome-invoice-form.pdf | 15 | Courier New | 0.00 / 0.00 | 0.41 / -0.18 |
| realworld/04-chrome-invoice-form.pdf | 16 | Courier New | 0.00 / 0.00 | 0.41 / -0.18 |
| realworld/04-chrome-invoice-form.pdf | 17 | Helvetica * | 2.07 / 2.07 | 0.20 / -0.10 |
| realworld/04-chrome-invoice-form.pdf | 18 | Helvetica * | -1.45 / -1.45 | 0.20 / -0.10 |
| realworld/04-chrome-invoice-form.pdf | 19 | Courier New | 0.02 / 0.02 | 0.16 / -0.18 |
| realworld/04-chrome-invoice-form.pdf | 20 | Courier New | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/04-chrome-invoice-form.pdf | 21 | Courier New | 0.00 / 0.00 | 0.16 / -0.18 |
| realworld/04-chrome-invoice-form.pdf | 22 | Helvetica * | 0.48 / 0.48 | 0.45 / -0.10 |
| realworld/04-chrome-invoice-form.pdf | 23 | Courier New | 0.02 / 0.02 | 0.19 / -0.11 |
| realworld/04-chrome-invoice-form.pdf | 24 | Courier New | 0.02 / 0.02 | 0.19 / -0.11 |
| realworld/04-chrome-invoice-form.pdf | 25 | Helvetica * | 2.84 / 2.84 | -0.11 / -0.22 |
| realworld/04-chrome-invoice-form.pdf | 26 | Helvetica * | -1.29 / -1.29 | -0.11 / -0.22 |
| realworld/05-webkit-report.pdf | 0 | .SystemUIFont | -7.74 / -9.40 | 0.10 / -0.30 |
| realworld/05-webkit-report.pdf | 1 | Georgia | 0.00 / 0.00 | 0.08 / -0.34 |
| realworld/05-webkit-report.pdf | 2 | Georgia | 10.83 / 10.83 | 0.08 / 0.16 |
| realworld/05-webkit-report.pdf | 3 | Georgia | 12.11 / 12.11 | 0.08 / 0.16 |
| realworld/05-webkit-report.pdf | 4 | Georgia | -0.00 / -0.00 | 0.08 / -0.34 |
| realworld/05-webkit-report.pdf | 5 | Courier New | -0.00 / -0.00 | 0.05 / 0.10 |
| realworld/05-webkit-report.pdf | 6 | .SystemUIFont | 0.02 / -8.66 | 0.03 / 0.05 |
| realworld/06-webkit-two-column.pdf | 0 | Helvetica Neue | 0.00 / 0.00 | 0.12 / 0.23 |
| realworld/06-webkit-two-column.pdf | 1 | Georgia | 0.01 / 0.01 | -0.45 / -0.41 |
| realworld/06-webkit-two-column.pdf | 2 | Georgia | -0.00 / -0.00 | -0.45 / -0.41 |
| realworld/06-webkit-two-column.pdf | 3 | Georgia | 0.01 / 0.01 | -0.12 / -0.23 |
| realworld/06-webkit-two-column.pdf | 4 | Georgia | 0.03 / 0.03 | -0.12 / -0.23 |
| realworld/06-webkit-two-column.pdf | 5 | Georgia | 0.00 / 0.00 | -0.12 / 0.27 |
| realworld/06-webkit-two-column.pdf | 6 | Georgia | 0.00 / 0.00 | -0.12 / 0.27 |
| realworld/06-webkit-two-column.pdf | 7 | Georgia | -0.00 / -0.00 | -0.12 / 0.27 |
| realworld/06-webkit-two-column.pdf | 8 | Georgia | -0.01 / -0.01 | -0.12 / 0.27 |
| realworld/06-webkit-two-column.pdf | 9 | Georgia | -0.00 / -0.00 | -0.24 / 0.01 |
| realworld/06-webkit-two-column.pdf | 10 | Georgia | -0.05 / -0.05 | -0.12 / -0.23 |
| realworld/06-webkit-two-column.pdf | 11 | Georgia | 0.09 / 0.09 | -0.12 / -0.23 |
| realworld/06-webkit-two-column.pdf | 12 | Georgia | -0.00 / -0.00 | -0.12 / 0.27 |
| realworld/07-coretext-kerned-ligatures.pdf | 0 | Georgia | -0.00 / -0.00 | -0.03 / -0.07 |
| realworld/07-coretext-kerned-ligatures.pdf | 1 | Georgia | -0.00 / -0.00 | -0.27 / -0.03 |
| realworld/07-coretext-kerned-ligatures.pdf | 2 | Helvetica Neue | -0.00 / -0.00 | 0.04 / 0.08 |
| realworld/07-coretext-kerned-ligatures.pdf | 3 | Helvetica Neue | 9.15 / 9.15 | -0.46 / 0.08 |
| realworld/07-coretext-kerned-ligatures.pdf | 4 | Courier New | -0.00 / -0.00 | -0.14 / 0.23 |
| realworld/08-coretext-cid-cjk.pdf | 0 | Helvetica Neue | 0.00 / 0.00 | -0.16 / -0.32 |
| realworld/08-coretext-cid-cjk.pdf | 1 | Hiragino Sans | 0.00 / 0.00 | -0.18 / 0.14 |
| realworld/08-coretext-cid-cjk.pdf | 2 | PingFang SC | 0.00 / 0.00 | 0.18 / -0.14 |
| realworld/09-pdfkit-contract-rotated.pdf | 0 | Georgia | 0.00 / 0.00 | 0.18 / -0.15 |
| realworld/09-pdfkit-contract-rotated.pdf | 1 | Georgia | -0.00 / -0.00 | -0.31 / -0.13 |
| realworld/09-pdfkit-contract-rotated.pdf | 2 | Helvetica Neue | 0.00 / 0.00 | 0.17 / -0.16 |
| realworld/09-pdfkit-contract-rotated.pdf | 3 | Helvetica Neue | 0.00 / 0.00 | 0.17 / -0.16 |
| realworld/09-pdfkit-contract-rotated.pdf | 4 | Helvetica Neue | 0.00 / 0.00 | 0.06 / 0.13 |
| realworld/09-pdfkit-contract-rotated.pdf | 5 | Helvetica Neue | -0.00 / -0.00 | 0.06 / 0.13 |
| realworld/09-pdfkit-contract-rotated.pdf | 6 | Helvetica Neue | -0.00 / -0.00 | 0.06 / 0.13 |
| realworld/10-textutil-cupsfilter.pdf | 0 | Monaco | 0.02 / 0.02 | -0.22 / 0.07 |
| realworld/10-textutil-cupsfilter.pdf | 1 | Monaco | 0.02 / 0.02 | -0.22 / 0.07 |
| realworld/10-textutil-cupsfilter.pdf | 2 | Monaco | -1.23 / -1.23 | -0.22 / 0.07 |
| realworld/10-textutil-cupsfilter.pdf | 3 | Monaco | -11.24 / -11.24 | -0.22 / 0.07 |
| realworld/11-appkit-print-op.pdf | 0 | Helvetica Neue | 0.00 / 0.00 | 0.10 / -0.31 |
| realworld/11-appkit-print-op.pdf | 1 | Georgia | -0.00 / -0.00 | -0.18 / -0.36 |
| realworld/11-appkit-print-op.pdf | 2 | Georgia | -0.00 / -0.00 | -0.18 / -0.36 |
| realworld/11-appkit-print-op.pdf | 3 | Georgia | -0.05 / -0.05 | -0.18 / -0.36 |
| realworld/11-appkit-print-op.pdf | 4 | Courier New | -0.00 / -0.00 | -0.21 / -0.41 |
| realworld/11-appkit-print-op.pdf | 5 | Helvetica Neue | 0.00 / 0.00 | -0.28 / -0.06 |
| realworld/12-cid2-type0-invoice.pdf | 0 | Georgia | 0.02 / 0.02 | -0.13 / -0.25 |
| realworld/12-cid2-type0-invoice.pdf | 1 | Georgia | -0.25 / -0.25 | -0.31 / -0.13 |
| realworld/12-cid2-type0-invoice.pdf | 2 | Georgia | 0.02 / 0.02 | -0.31 / -0.13 |
| realworld/12-cid2-type0-invoice.pdf | 3 | Courier New | 0.02 / 0.02 | -0.07 / -0.15 |
| realworld/12-cid2-type0-invoice.pdf | 4 | Georgia | 0.02 / 0.02 | -0.31 / -0.13 |
| realworld/12-cid2-type0-invoice.pdf | 5 | Courier New | 0.02 / 0.02 | -0.07 / -0.15 |
| realworld/12-cid2-type0-invoice.pdf | 6 | Georgia | 0.01 / 0.01 | -0.12 / -0.23 |
| realworld/12-cid2-type0-invoice.pdf | 7 | Courier New | 0.02 / 0.02 | -0.07 / -0.15 |
| realworld/12-cid2-type0-invoice.pdf | 8 | Georgia | 0.02 / 0.02 | -0.06 / -0.12 |

**Multiline measurements:** GPUI-shaped width in pixels (1x / 2x), using the inline editor's chosen font. `TextSpan` supplies only a union rectangle, not per-line rectangles; PDFKit's public `text_runs` had no unique matching line for these fragments, so per-line PDF target widths and width errors are unavailable. The single-line Input removes the newlines; these measurements shape the original fragments, not the normalized combined input.

| File | Span | Line | Text | Family | Shaped width px (1x / 2x) |
|---|---:|---:|---|---|---:|
| 01-chrome-article.pdf | 0 | 0 | Folio | Helvetica Neue | 60.594 / 121.189 |
| 01-chrome-article.pdf | 0 | 1 | Architecture | Helvetica Neue | 152.617 / 305.233 |
| 01-chrome-article.pdf | 0 | 2 | Overview | Helvetica Neue | 115.080 / 230.160 |
| 01-chrome-article.pdf | 7 | 0 | Content | Helvetica Neue | 61.046 / 122.093 |
| 01-chrome-article.pdf | 7 | 1 | Stream | Helvetica Neue | 54.807 / 109.615 |
| 01-chrome-article.pdf | 7 | 2 | Pipeline | Helvetica Neue | 60.679 / 121.357 |
| 02-chrome-two-column.pdf | 1 | 0 | wo-Column | Helvetica Neue | 132.816 / 265.632 |
| 02-chrome-two-column.pdf | 1 | 1 | Quarterly | Helvetica Neue | 106.224 / 212.448 |
| 02-chrome-two-column.pdf | 1 | 2 | Brief | Helvetica Neue | 54.192 / 108.384 |
| 04-chrome-invoice-form.pdf | 0 | 0 | INVOICE | Helvetica | 98.684 / 197.367 |
| 04-chrome-invoice-form.pdf | 0 | 1 | #FOL-2026-014 | Helvetica | 169.441 / 338.883 |
| 04-chrome-invoice-form.pdf | 3 | 0 | TUS: | Helvetica | 27.334 / 54.668 |
| 04-chrome-invoice-form.pdf | 3 | 1 | DUE | Helvetica | 25.336 / 50.672 |
| 04-chrome-invoice-form.pdf | 3 | 2 | NET | Helvetica | 24.000 / 48.000 |
| 04-chrome-invoice-form.pdf | 3 | 3 | 15 | Helvetica | 13.348 / 26.695 |
| 04-chrome-invoice-form.pdf | 9 | 0 | Item | Helvetica | 17.503 / 35.007 |
| 04-chrome-invoice-form.pdf | 9 | 1 | Description | Helvetica | 45.018 / 90.035 |

**Width outliers:** 12 of 146 measurable spans exceed 3% at either zoom. Required horizontal factors, 1x / 2x, and reasons:

| File | Span | Required factor | Reason remaining |
|---|---:|---:|---|
| fonts/rotated-90.pdf | 0 | 0.044 / 0.044 | Vertical text compared with horizontal rectangle width; outside scale bounds. |
| fonts/rotated-90.pdf | 1 | 0.060 / 0.060 | Vertical text compared with horizontal rectangle width; outside scale bounds. |
| fonts/rotated-90.pdf | 2 | 0.071 / 0.071 | Vertical text compared with horizontal rectangle width; outside scale bounds. |
| realworld/01-chrome-article.pdf | 9 | 1.203 / 1.203 | Outside 0.85–1.15; retain natural width as requested. |
| realworld/03-chrome-ligatures-kerning.pdf | 12 | 1.276 / 1.276 | Outside 0.85–1.15; retain natural width as requested. |
| realworld/04-chrome-invoice-form.pdf | 5 | 0.964 / 0.964 | Embedded-only synthetic font; Helvetica fallback; interactive scaling unavailable. |
| realworld/05-webkit-report.pdf | 0 | 1.084 / 1.104 | Installed system font; interactive scaling unavailable. |
| realworld/05-webkit-report.pdf | 2 | 0.902 / 0.902 | Installed Georgia; interactive scaling unavailable. |
| realworld/05-webkit-report.pdf | 3 | 0.892 / 0.892 | Installed Georgia; interactive scaling unavailable. |
| realworld/05-webkit-report.pdf | 6 | 1.000 / 1.095 | Installed system font; interactive scaling unavailable at 2x. |
| realworld/07-coretext-kerned-ligatures.pdf | 3 | 0.916 / 0.916 | Installed Helvetica Neue; interactive scaling unavailable. |
| realworld/10-textutil-cupsfilter.pdf | 3 | 1.127 / 1.127 | Installed Monaco; interactive scaling unavailable. |

ISSUE (from P6d, owner orchestrator/framework): `gpui-pre`/`gpui-component` expose no transform for an Input subtree. Implement a horizontal text scale that consistently transforms glyphs, caret, selection, mouse hit tests, scroll and IME bounds, or provide an equivalent editor component; P6 is confined to `editor/**` and cannot change those dependencies. Also expose per-line PDF geometry for grouped multiline spans. Current single-line Input strips their newlines, so committing these spans can normalize their original text.

P11 hooks ready: `EditorView::all_text_spans`, `set_search_highlights`, `scroll_to_search_match`, `replace_text_spans`, `set_find_bar`.
`SearchHighlight { page, rect }`, `SpanReplacement { span, text }`, and `SpanReplacementResult { id, outcome }` are exported from `editor`. The find-bar slot accepts `Option<AnyView>`; scrolling requires a laid-out canvas. Batch results preserve input order, reject stale/ambiguous spans and font substitution, and successful edits share one undo snapshot. An active inline/signature edit blocks the batch; highlights clear when text or pages change.
P6 UI sweep (`target/tmp/ui-sweep/p6d-results.log`): 49/51 passed; P = pass, E = engine/edit failure.

| File | Span 0 | Span 1 | Span 2 |
|---|---|---|---|
| fonts/multiline-paragraph.pdf | P | P | P |
| fonts/quartz-mixed.pdf | P | P | P |
| fonts/rotated-90.pdf | P | P | P |
| fonts/std14-helvetica.pdf | P | P | P |
| fonts/type0-identity.pdf | P | P | P |
| realworld/01-chrome-article.pdf | P | P | P |
| realworld/02-chrome-two-column.pdf | P | P | P |
| realworld/03-chrome-ligatures-kerning.pdf | P | P | P |
| realworld/04-chrome-invoice-form.pdf | P | P | P |
| realworld/05-webkit-report.pdf | P | P | P |
| realworld/06-webkit-two-column.pdf | P | P | P |
| realworld/07-coretext-kerned-ligatures.pdf | P | P | E |
| realworld/08-coretext-cid-cjk.pdf | P | E | P |
| realworld/09-pdfkit-contract-rotated.pdf | P | P | P |
| realworld/10-textutil-cupsfilter.pdf | P | P | P |
| realworld/11-appkit-print-op.pdf | P | P | P |
| realworld/12-cid2-type0-invoice.pdf | P | P | P |

ISSUE (from P6, owner parse): `07-coretext-kerned-ligatures.pdf` span 2 reports success but both live and saved page text lack replacement `IW`; `08-coretext-cid-cjk.pdf` span 1's replacement `aJ` is missing from resource C2 both before and after Save As. See the sweep log above.
Save/Save As preserve edited font resources and stage annotations atomically; all 17 previous Save As failures were fixed. An earlier GPUI sweep was 42/51.
P10 hooks ready: `EditorView::is_dirty()`, `EditorView::path()`, `EditorView::save_to_current_path(cx) -> Result<(), String>`, and GPUI `cx.observe(&editor, ...)` for state/path changes. The editor updates its native title and preserves `<path>.bak` before first overwrite.
Before the concurrent `main.rs` change, `cargo test -p folio-app` passed 38 tests, with 1 ignored; `cargo test -p folio-core` previously failed `review_duplicate_span_rect` (already filed under P2).
Untested: spans after the first three, complex existing AcroForms/annotation combinations, visual typography/alignment, and paragraph explicit-newline round-trip (blocked on P8).
ISSUE (from P10): please expose app-shell hooks for unsaved-close handling (`is_dirty` and save-to-current-path with a result), update the native window title when path/dirty state changes (`name` / `name •`), and keep `<path>.bak` before the first overwrite save. P10 needs these for Cmd+W and native close/quit Save/Don't Save/Cancel prompts.
P10 STATUS: complete — Home presents “Open a PDF to edit” with More tools collapsed. Bundle registers PDF Editor handling and a generated Folio.icns; Application::on_open_urls queues cold-launch URLs and opens PDFs in Edit text mode. Cmd+O, Cmd+S, Cmd+Shift+S, Cmd+W, Cmd+Q, native close prompts, dirty title tracking, atomic save/first-save backup wired through P10 hooks. Verified: cargo test -p folio-app (39 passed, 1 ignored), cargo check, bundle build, plist lint, icon type, and cold LaunchServices open -a with fixtures/fonts/quartz-mixed.pdf. Screenshot unverified: scripts/shot.sh reached the app window, but screencapture reported “could not create image from window”.
ISSUE (from P6, owner layout): `cargo build` and `cargo test -p folio-app` fail in `main.rs:45` because `&mut gpui::App` has no `on_open_urls` method. GPUI exposes `on_open_urls` on the application builder instead (`gpui-pre/src/app.rs:364`).
`cargo test -p folio-app`: 37 passed, 1 ignored, including GPUI checks for hidden/revealed tools, PDF drop navigation, and Cmd+O.
Blocked: Cmd+W/native close Save/Don't Save/Cancel, edited title marker, and first-save `.bak` depend on P6's requested hooks.

Historical P6c UI sweep (42/51): `cargo test -p folio-app realworld_and_fonts_ui_sweep -- --ignored --nocapture`.
Each case independently opens the original, clicks span 0/1/2, replaces it with two reversed existing non-space characters, uses the Save As dialog, then reopens and checks page text and resource. P=pass; E=CORE commit/text failure. Outputs are `target/tmp/ui-sweep/<name>.pdf` (last saved case per file); full per-case log: `target/tmp/ui-sweep/p6c-results.log`.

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

P5 STATUS: done (P5b sweep on latest engine + P4b `editcheck.swift`) — re-ran `scripts/sweep.sh` across all 17 PDFs (150 spans, 600 cases). Totals: `fixtures/fonts/` = **96/96 PASS** (0 FAIL, up from 90/96 on `d590022` and 82/96 initially); `fixtures/realworld/` = **373 PASS / 125 FAIL / 6 SKIP** (up from 292/299/197); overall = **469 PASS / 125 FAIL / 6 SKIP** (vs 382/305/197 on `d590022`). Added `## Failure Reasons` tables to `scripts/sweep_report.md` separating ENGINE errors (21) from CHECKER-side reasons (104), per PDF, with Top 3 + 2 examples each; updated ISSUEs under `ENGINE` below. Untested: multi-edit sequences on one PDF and UI fidelity (P6).

P7 STATUS: done — generated `fixtures/big/text-150p.pdf` (150 pages, 722 KB, 4,350 spans via Swift CoreText/CGPDFContext) and `fixtures/big/mixed-40p.pdf` (40 pages, 313 KB, 751 spans via Chrome headless Skia Type0), plus `crates/folio-core/examples/perf.rs`. Release `--example perf`: `text-150p.pdf` open `77.12 ms`, `text_spans` mean `518.05 ms/page` (min `357.29`, p95 `769.83`, max `1040.55`, total `77.71 s`, MISSES `<30 ms`), `edit_span` p1/p75/p150 `422.95 / 632.68 / 751.41 ms`, save `7.50 ms`, reload `1.25 ms` (edit+save `430.45–758.91 ms`, MISSES `<300 ms`). `mixed-40p.pdf`: open `0.99 ms`, `text_spans` mean `70.01 ms/page` (MISSES `<30 ms`), `edit+save` `69.59–72.35 ms`. Untested: edits requiring re-subsetting (`resubset=true`) on 150p/40p files and debug-mode render timings.

P9 STATUS: extended review complete (read-only for `textedit/**`). Added tests for malformed/truncated and bad-xref inputs, object-stream and empty-user-password encrypted edit/save/reload, q/Q + BT/ET balance, untouched TJ preservation, and a full fixtures/fonts + fixtures/realworld span sweep. Input robustness 3/3 and the minimal stream-integrity test pass. The full ignored sweep ran: successful edits saved/reloaded with balanced graphics/text state and preserved non-show state; the aggregate fails on known edit errors (including read-only form/empty spans and the tracked multi-op/font issues). The earlier duplicate-rectangle and explicit `/Rotate 0` tests still fail as expected. No source edits. Untested: malformed content-stream fuzzing and AES/V4 encryption.

P9b STATUS: fresh-eyes review complete (read-only for engine sources). Added five focused tests; four expose issues in glyph encoding, inherited resources, quote-operator alignment, and marked-content metadata, and one exposes stale span cache after page stream coalescing. Existing paragraph tests cover hard breaks. Further test runs are blocked by a concurrent compile error at `textedit/mod.rs:332` (`Result` matched as `Option`); no source edits.

P9c STATUS: added `tests/review_proptest.rs` with a 24-case bounded edit property across all 17 font/real-world PDFs and a 300-case ignored sweep. Replacement strategies cover empty/one/200-character, spaces, punctuation, accented Latin, Greek, CJK, emoji, RTL Arabic, combining marks, controls, and mixed text. The property test compiles; bounded runs finish in under 60 seconds and shrink failures. Checks cover clean Err behavior or save/reload, exact replacement extraction (unless substitutions are reported), unchanged other pages/spans, and q/Q + BT/ET balance. The active property currently reproduces the minimized issue below. Untested: the ignored long sweep and full `cargo test -p folio-core`.

#### P9c review finding — under P1 Text edit
- FIXED (engine round 3: whitespace-only replacement is refused; review_proptest passes) ISSUE (from review, S2): `textedit/mod.rs:256` drops whitespace-only spans during extraction after a successful edit. Minimal shrunk case from `tests/review_proptest.rs::randomized_corpus_edits_preserve_pdf_integrity`: `fixtures/fonts/multiline-paragraph.pdf`, page 0, span `"Multi-Line Paragraph Sample"` → replacement `" "`. `edit_span` returns `Ok(font_preserved=true, resubset=false, substituted_chars=[])`, but save/reopen yields no span containing the replacement (only the other four paragraph lines remain). The same minimal replacement reproduces on `fixtures/realworld/12-cid2-type0-invoice.pdf`, page 0, span `"STATEMENT #INV-904"`. The editor reports success although the whitespace replacement cannot be selected or verified.

P9d STATUS: reviewed core saves, app atomic save/backup and close handling, and document undo snapshots. The direct-save child test ran and confirmed truncation on a 512-byte write limit. App path tests previously compiled and reproduced deleted-path recreation, symlink replacement, and silent overwrite of a mode-read-only PDF. A new active-gesture close-state test is added. The app test target is currently blocked by concurrent P11 compile errors in `src/find.rs` (missing lifetimes/types); an earlier full app review-test run also duplicated app unit tests and hit an unrelated existing `inline_text_selection_and_keyboard_navigation` failure. Checked: backup uses `create_new` and its existing test preserves the first backup on repeat save; save rejects active text/signature previews; no stale-byte undo-after-save defect found. Untested: active-gesture test, large-history stress, and full suites after concurrent edits settle.

#### P9d user-data-loss findings
- ISSUE (from review, owner P6 editor/Copilot, S2): `crates/folio-core/src/document.rs:1090-1098` uses `std::fs::write` directly on the requested destination, which opens/truncates an existing PDF before writing all bytes. A mid-write I/O failure leaves the user's file partial. `crates/folio-core/tests/review_save_atomic.rs::direct_save_write_failure_keeps_existing_destination_intact` reproduces this with `RLIMIT_FSIZE=512` in a child and fails because the previous file bytes are gone.
- FIXED (P6): saving a deleted current path returns an error instead of recreating it; `review_save_paths::save_current_path_does_not_recreate_a_deleted_source` passes.
- FIXED (P6): saving through a symlink atomically replaces its resolved target rather than the link; `review_save_paths::save_through_symlink_preserves_the_link` passes.
- FIXED (P6): saving a mode-read-only or otherwise unwritable destination is refused before backup/rename; `review_save_paths::save_does_not_replace_a_read_only_source` passes.
- FIXED (P6): `is_dirty` and save guards include pending gesture/image state; placement consumes the pending image, and Escape can cancel it. `editor::tests::pending_gesture_and_image_guard_save_and_can_be_cancelled` passes; reviewer test needs its tool selection fixed as noted above.
- FIXED (P6): combined undo/redo memory is capped at 50 entries and 200 MiB including PDF and annotation allocations; oldest entries are discarded with a visible warning. Oversized individual entries cannot be retained. Focused count/byte-limit and undo/redo tests added; no large-PDF stress run.

### Issues filed by P5 (qa)

#### FIXED since `d590022` (`90/96` -> `96/96` fonts; `382` -> `469` overall PASS)
- FIXED (P5b): `fixtures/fonts/quartz-mixed.pdf` `TT5`/`TT7` `a_reorder`/`c_shorter`/`d_longer` now PASS (`fixtures/fonts/` is **96/96 PASS**). Also eliminated: `could not locate replacement show operation` (70 -> 0), `could not map selected text ... to its show operations` (10 -> 0), `could not be matched in its content stream` (3 -> 0), `10-textutil-cupsfilter.pdf` empty/whitespace spans (58 spans / 174 skips -> 0), `01-chrome-article.pdf` `F8` missing `' '` ToUnicode error (2 -> 0), and `editcheck.swift` Check D false-negatives from `P4b` fixes.

#### Under ENGINE (owner: claude/parse)
- FIXED (engine round 3) ISSUE (from qa): `edit_span` still fails with `the selected text is ambiguous (<N> identical occurrences)` (6 cases) instead of using `SpanId` on `04-chrome-invoice-form.pdf` (5: `'4'`, `'1'`, `'2'`) and `01-chrome-article.pdf` (1: `' or'`).
- FIXED (engine round 3: substitutes the installed face) ISSUE (from qa): `edit_span` fails with `could not add the missing glyphs "<chars>" to font <font>` (9 cases) on `b_new_chars` in `12-cid2-type0-invoice.pdf` (5: `QRSTUV+Georgia` / `KLMNOP+Georgia-Bold`) and `04-chrome-invoice-form.pdf` (4: `AAAAAH+CourierNewPSMT`).
- FIXED (engine round 3: edits by substitution) ISSUE (from qa): `09-pdfkit-contract-rotated.pdf` p0 s5 (`TT6`, `"ffl"` ligature font) fails all 4 cases with `unsupported simple-font character '<ch>'` / `no PDF glyph name for '<ch>'`.
- FIXED (engine round 3: glyf TrueType substitute) ISSUE (from qa): `08-coretext-cid-cjk.pdf` `b_new_chars` errors on CFF/Type1 fonts instead of falling back to an installed substitute font: p0 s1 (`HiraginoSans-W3`, `Type0/CIDFontType0`) errors with `CFF fonts are not supported by subsetter`, and p0 s2 (`PingFangSC-Regular`, `Type1`) errors with `required table glyf not found`.
- ISSUE (from qa): Successful `edit_span` calls leave PDFKit page text mismatched (Check A, 26 standalone + 10 combined) or overflow/clip adjacent pixels/ink (Check B `pixels changed outside` 6 + 7 combined, Check C `missing ink` 8 + 3 combined) in `01-chrome-article.pdf`, `02-chrome-two-column.pdf`, `03-chrome-ligatures-kerning.pdf`, `04-chrome-invoice-form.pdf`, `05-webkit-report.pdf`, `06-webkit-two-column.pdf`, `07-coretext-kerned-ligatures.pdf`, `09-pdfkit-contract-rotated.pdf` (incl. `p1 s2` `"fi"`), `10-textutil-cupsfilter.pdf`, `11-appkit-print-op.pdf`, and `12-cid2-type0-invoice.pdf`.
- ISSUE (from qa): `text_spans` decoded text diverges from PDFKit `page.string` (`A: old text not found in before.pdf`) on `04-chrome-invoice-form.pdf` (12 cases, e.g. `'INVOICE #FOL-2026-014'`), `02-chrome-two-column.pdf` (4: `'Two-Column Quarterly Brief'`), `03-chrome-ligatures-kerning.pdf` (4: `'TRACKED SECTION SUBTITLE...'`), `07-coretext-kerned-ligatures.pdf` (4: `'WIDE KERNED SUBTITLE'`), and `08-coretext-cid-cjk.pdf` (3: `PingFangSC-Regular`).
- ISSUE (from qa, Check D / fallback note): `04-chrome-invoice-form.pdf` `b_new_chars` (10 cases on `font0000000030d011ef`) triggers `/HR0` (`Helvetica Neue`) fallback (`font_preserved=false`, 7/10 pass Check A/B/C, failing only Check D `same_font_resource` because the synthetic font is uninstalled); `01-chrome-article.pdf` p0 s9 (`' or'`) changes font `/F6`->`/F5` or `/F4` and p0 s12..s14 `d_longer` spills into adjacent `/F6` (`["F9", "F6"]`); `11-appkit-print-op.pdf` p0 s5 (`TT5`, 4 cases), `08-coretext-cid-cjk.pdf` p0 s1 (`C2`, 3 cases), and `09-pdfkit-contract-rotated.pdf` p1 s2 (`TT8`, 3 cases) still fail `D: could not find old text in before.pdf content stream`.

#### P9b review findings — under P1 Encoding & glyphs
- FIXED (engine) ISSUE (from review, S2): `textedit/encode.rs:72-73` returns fixed MacRoman punctuation codes without consulting the simple font's `/Encoding`. On a valid WinAnsi simple-TrueType subset, re-subsetting `“quoted”` writes codes D2/D3, which WinAnsi decodes/renders as `ÒquotedÓ`. Failing regression: `tests/review_encode_winansi_symbols.rs::simple_truetype_resubset_encodes_quotes_for_the_fonts_base_encoding`.
- FIXED (engine) ISSUE (from review, S3): `textedit/encode.rs:82-93` looks up `/Resources` only on the page dictionary. Page-tree inherited resources are valid; when a simple TrueType replacement adds `€`, expansion succeeds but encoding fails with `simple font resource was not found`. Failing regression: `tests/review_encode_inherited_resources.rs::simple_font_resubset_uses_inherited_page_resources`.

#### P9b review findings — under P2 Layout & width / writer
- FIXED (engine) ISSUE (from review, S2): `textedit/write.rs:353-356` preserves marked-content operators and properties while replacing their show op, leaving `/ActualText` with the pre-edit text. PDFKit extraction of the minimal fixture follows the visible string, but saved content still carries stale ActualText for readers/accessibility consumers. Failing regression: `tests/review_marked_content_actualtext.rs::edit_updates_actualtext_alongside_the_visible_show_operator`.
- FIXED (engine) ISSUE (from review, S2): `textedit/write.rs:481-496` converts quote operators to `TJ` for center/right leading adjustment but keeps only the final string operand. `'` also performs `T*`; `"` additionally changes `Tw`/`Tc`. The centered `'` regression moves the edited baseline by 14pt (194→180): `tests/review_layout_quote_anchor.rs::centred_quote_operator_keeps_its_implicit_next_line_move`.
- FIXED (engine) ISSUE (from review, S3): `textedit/write.rs:54-61` coalesces `/Contents` streams on every page during any edit, while `document.rs:347-349` invalidates only the edited page's cache and `textedit/cache.rs:54-59` retains other pages' spans. Editing page 0 leaves page 1's cached `SpanId` pointing to removed stream 1 (fresh ID is stream 0, offset 88 vs cached offset 44). Failing regression: `tests/review_cache_multistream.rs::page_edit_invalidates_other_pages_whose_stream_indices_are_rewritten`.

#### Other lanes' issues (preserved)
- FIXED (engine/claude): edit+save takes 18–28 ms on text-150p in release. - ISSUE (from P7): `edit_span` + `save` on `fixtures/big/text-150p.pdf` takes `430.45 ms` (p1), `640.18 ms` (p75), and `758.91 ms` (p150) in `--release` (target `< 300 ms`). `save()` itself is `7.50 ms`, while `prepare_edit` + `write.rs` (`materialize_identity_cid_maps`, `harumi::Document::save_to_bytes`, and `repair_stream_lengths` calling `lopdf::Document::load_mem` + scanning all 150 pages/streams + `pdf.save_to`) re-parse and re-serialize the entire 150-page PDF multiple times, scaling linearly with page number.
- FIXED (engine/claude): nearest unused PDFKit run per span. - ISSUE (from P9 engine review, S2): `textedit/mod.rs:209` matches each extracted span to the first PDFKit run with equal text only. Two identical strings at different positions therefore receive the same first-run rectangle; `tests/review_duplicate_span_rect.rs::duplicate_text_spans_keep_their_own_rectangles` fails (both boxes start at x=72 although the second string starts at x=320). This gives the editor incorrect hit targets and feeds incorrect geometry into edit alignment.
- FIXED (engine round 3: ambiguity handled) ISSUE (from P6, owner parse): GPUI preview/commit fails for `02-chrome-two-column.pdf` s0 and `04-chrome-invoice-form.pdf` s2 with ambiguous identical occurrences; `04` s0/s1, `08-coretext-cid-cjk.pdf` s0/s2 and `09-pdfkit-contract-rotated.pdf` s2 report that the replacement show operation cannot be located; `08` s1 cannot map the Japanese line to show operations. `07-coretext-kerned-ligatures.pdf` s2 returns success but in-memory and saved page text both lack replacement `IW`. Exact errors are in `target/tmp/ui-sweep/results.log`.
- FIXED (engine round 3: `span_read_only_reason`) ISSUE (from P6c): please expose a public, lightweight span editability API with a user-displayable read-only reason (e.g. `PdfDocument::span_read_only_reason(&SpanId) -> Result<Option<String>>`) covering Type3, Form XObject and other unsupported spans. `ensure_editable` and `FORM_STREAM_BASE` are private; `preview_edit` performs a full rewrite and can fail for text-specific reasons, so it is not a reliable or efficient hover capability query.
- FIXED (engine/claude): the nearest /Rotate wins, including an explicit 0. - ISSUE (from P9 engine review, S3): `textedit/parse.rs:164` uses `rotation == 0` to mean “not found yet”, so explicit `/Rotate 0` on a page is treated as absent and an inherited parent `/Rotate 90` wins. `tests/review_page_rotation_override.rs::explicit_page_rotate_zero_overrides_parent_rotation` fails: the explicit-zero page's span baseline is 94.76 instead of 92.00 for the same unrotated page. This also feeds the wrong rotation into edit layout decisions.
- FIXED (engine/claude): spans average 6.3 ms/page on text-150p and 4.9 ms/page on mixed-40p (release); only the first call per document is slow. - ISSUE (from P7): `text_spans(page)` misses the `< 30 ms/page` target on both large fixtures in `--release`: `text-150p.pdf` averages `518.05 ms/page` (`357.29 ms` min, `769.83 ms` p95, `1040.55 ms` max, `77.71 s` total for 150 pages) and `mixed-40p.pdf` averages `70.01 ms/page` (`41.75 ms` min, `90.19 ms` p95, `170.40 ms` max). Root causes: `text_spans` clones `textedit_source_bytes` and parses the entire document from scratch in both `lopdf::Document::load_mem` and `harumi::Document::from_bytes` per page call, and `parse.rs::source_text_color` re-decompresses and re-tokenizes the page content stream from offset 0 for every `TextFragment`.

Rules: touch only your files; another piece's bug goes in TASKS.md under that piece as
`ISSUE (from <agent>): ...`. Until SPLIT DONE, P2/P3 write failing tests and read code
only. No commits (orchestrator commits). No installs, no sudo, no rm -rf.

P11 STATUS: complete — Cmd+F opens an all-page find bar with case and whole-word options, highlighted matches, Enter/Shift+Enter navigation, Replace, and Replace All. Edits use the public editor batch hook, keep the original font, report replaced/skipped occurrence counts, and Replace All is one undo step. GPUI interaction tests pass on `quartz-mixed.pdf` and `multiline-paragraph.pdf`; `cargo test -p folio-app --bin folio` passes (56 tests). Full `cargo test -p folio-app` has one unrelated review integration failure: `close_dirty_state_includes_an_active_annotation_gesture` in `tests/review_save_paths.rs:160` (P9/P6 lane). Untested: UI display for replacement cases skipped due to read-only spans or font substitution.
ISSUE (from P6f, owner P11): after closing Find with Escape, Cmd+S did not save until clicking the canvas to restore editor focus; reproduced in the GPUI sample-PDF session (`target/tmp/p6f-sample2.log` versus `p6f-sample3.log`).
P12 STATUS: complete — root release profile uses thin LTO, one codegen unit, and stripping. `scripts/release.sh` builds and bundles Folio.app, applies and verifies an ad-hoc signature, reports Gatekeeper rejection (exit 3, expected), and creates `target/Folio.dmg`; `hdiutil imageinfo` recognizes the compressed UDIF. Artifact sizes: app 24 MB, DMG 11 MB. Cold `open -a` with `multiline-paragraph.pdf` reached the visible 1264×877 editor window in 2.383 s; PID 7544 was terminated. `hdiutil verify`/attach could not run in this environment (Resource temporarily unavailable).
ISSUE (from P13, owner P6/editor + framework): moving live span extraction/page rendering/font resolution off the UI thread needs editor hooks. `EditorView::canvas` synchronously renders every page through `page_image`/`PdfDocument::render_page`; text extraction is reached synchronously through `span_at` on edit-text hover. No live-document async span cache or page-image handoff exists in `main.rs`/`app.rs`/`home.rs`. Provide an async page-0 render/cache path and background span/font results that can be safely applied to the editor; GPUI platform initialization also needs a deferred font-resolution hook if it is part of the launch target.
P13 STATUS: blocked on the editor/framework hooks in the ISSUE above; added opt-in phase timestamps (`FOLIO_STARTUP_TRACE=1`) in `main.rs`/`app.rs`. Release trace: process entry to first editor frame 0.967 s (platform application builder 0.296 s; GPUI run to window root 0.475 s; `EditorView::new` 0.005 s; first root render 0.055 s). That frame renders the first page before any `text_spans` call; current source performs no launch-time span extraction. Two cold `open -a` visible-window readings were 1.876 s and 2.703 s (P12 recorded 2.383 s); no performance code change was measured, and LaunchServices/system timing varied. No sub-1 s LaunchServices result. Untested: a controlled repeated cold-launch distribution and first-page timings across larger PDFs.
P4b STATUS: done — fixed `scripts/editcheck.swift` Check D to tokenize `/ToUnicode` CMaps without whitespace (`<src><dst>`, `begincodespacerange`, `beginbfchar`, scalar and array `beginbfrange`, multi-unit UTF-16BE), inherit `/Resources` via `/Parent`, fall back to `/Differences` + `/Encoding` (`WinAnsi`/`MacRoman`) for unmapped 1-byte codes, ignore `TJ` kerning numbers while decoding 2-byte CIDs/1-byte strings, and normalize/strip whitespace across split `BT..ET`/kerned `TJ` gaps. Verified with `./target/release/examples/sweep`: `04-chrome-invoice-form.pdf` reports `D=True` (`before == after`) on `Qty`/`Unit Price`/`Amount` (`/G6`), `Total Due`/`$1,300.00` (`/G8`), `CLIENT NAME` (`/G3`), and `INVOICE #FOL-2026-014` (`/G1`), and `quartz-mixed.pdf` passes all checks (`exit=0`, `D=True` on `/TT1`, `/TT2`, `/TT6`). Negative tests still exit 1 on Check D: content-stream whiteout (`/F1` -> `/F4` on `std14-helvetica.pdf`: Check B/C pass, Check D fails `font resource changed from /F1 to /F4`) and annotation whiteout (`quartz-mixed.pdf`: `new text is not drawn in after.pdf page content stream`). Untested: full `scripts/sweep.sh` rerun across every remaining corpus file, CMap `bfrange` with array destinations/Type3 glyph decoding in live fixtures, and encrypted/Form-XObject-only streams in `editcheck.swift`.
- ISSUE (from P4c, owner ENGINE — reclassified from CHECKER in `sweep_report.md`): (1) **Dropped word space with `-250.0` `TJ` kerning** (`12-cid2-type0-invoice.pdf` s3 `$1,200.00 $1,` -> `$1,200.00$1,`, s5 `$640.00$64`, s7 `PAID_PARTIALPAID_P`; `04-chrome-invoice-form.pdf` s8/s12 `4 444`/`1 111` -> `4444`/`1111`): emitting `-250.0` instead of `<0003>` loses the word space in Apple PDFKit (`A=False, B=False, C=False`); Check D `/G1->/G7` ambiguity on `04` s8/s12 was fixed in checker. (2) **Shared font re-subsetting & overflow** (`12-s0-b` `/F1` re-subset corrupts `TOTAL DUE: $1,840.00` to `TTA E 84000`, `5285` outside px; `01-s6-b` `/F7` re-subset changes untouched line-5 hyphen `'-'` at `x=408, y=576` by `69` px; `01-s12-d` `'Tj TjT'` collides with adjacent `' or'` at `x=272..274` changing `26` px; `02-s3-d`/`03-s0-d` overflow Chrome's `[54, 558]` clip leaving trailing `'t'`/`'F'` with `0` ink; `10-s0-d` pushes `'lioPla'` past `612pt` `MediaBox`). (3) **Substitute font fallback** (`04-chrome-invoice-form.pdf` s0/s1/s2/s3/s7/s11/s15/s22/s23 `b_new_chars` legitimately fall back `/G1../G5 -> /HR0` `Helvetica Neue` on opaque Chrome subset names `font0000000030d011ef`).
P4c STATUS: done — fixed all checker-side bugs in `scripts/editcheck.swift` across Checks A/B/C/D and reclassified true engine defects above. Fixes: (1) `canonicalForTextCheck` (NFKC + ligature expansion `ﬀ`/`ﬁ`/`ﬂ`/`ﬃ`/`ﬄ` fixes `08-s2` `⽣`/`生`, `09-p1s2` `ﬁ`, `11-s5` `ﬁ`); (2) `findAllSelectionBounds` + closest-pair matching + tracked-spacing lookup via `page.selection(for:)` while preserving internal word spaces so `$1,200.00$1,` still fails (`03-s12`, `07-s2`, `08-s2`, `04-s0/s1/s7`, `02-s0`); (3) Check A reading-order & seam-space remainder token verification (`01-s10`, `05-s2`, `06-s4/s6/s11/s12`, `09-p0s4/p1s2/p1s3`, `10-s2`, `02-s4`, `03-s4`); (4) Check C rotated/tiny glyph slot interpolation when `selection(for: charRange)` collapses to `width=0` (`09-p1s2-a` `90°` `if`); (5) Check D `ctFontGIDToUnicode` (`FontFile2`/`CTFontCreateWithName`) when `Type0` `Identity-H` omits `/ToUnicode` (`08-s1-c` `/C2` `HiraginoSans-W3`), diff-window disambiguation for repeated strings (`01-s9`, `04-s8`), and `normMap[cEnd - 1] + 1` fix (`01-s12-d` `D=True`). Verified: 22/22 fixed checker diagnostic cases now pass all 4 checks, 8 real-engine failures still fail as expected, and both whiteout negatives still exit 1 on Check D (`std14-whiteout-f4.pdf` `/F1->/F4`; `qm-whiteout-annot.pdf` not in stream). Untested: full `scripts/sweep.sh` rerun over all 104 historical rows (`04-s14` already passes after P9).
