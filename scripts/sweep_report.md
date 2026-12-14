# Folio Text-Edit QA Sweep Report

- **Generated**: 2026-12-14 20:03:28
- **PDFs scanned**: 17
- **Total spans**: 150
- **Total cases**: 600 (`PASS`: 469, `FAIL`: 125, `SKIP`: 6)

## Comparison vs Previous Run

| Scope | Previous | Current | Delta |
|---|---|---|---|
| `fixtures/fonts/` | 96 PASS / 0 FAIL / 0 SKIP | **96 PASS / 0 FAIL / 0 SKIP** | +0 PASS / +0 FAIL |
| `fixtures/realworld/` | 359 PASS / 139 FAIL / 6 SKIP | **373 PASS / 125 FAIL / 6 SKIP** | +14 PASS / -14 FAIL |
| **All PDFs** | 455 PASS / 139 FAIL / 6 SKIP | **469 PASS / 125 FAIL / 6 SKIP** | +14 PASS / -14 FAIL |

## Per-PDF Summary

| PDF | Pages | Spans | Pass | Fail | Skip |
|---|---:|---:|---:|---:|---:|
| `fixtures/fonts/multiline-paragraph.pdf` | 1 | 5 | 20 | 0 | 0 |
| `fixtures/fonts/quartz-mixed.pdf` | 1 | 8 | 32 | 0 | 0 |
| `fixtures/fonts/rotated-90.pdf` | 1 | 3 | 12 | 0 | 0 |
| `fixtures/fonts/std14-helvetica.pdf` | 1 | 4 | 16 | 0 | 0 |
| `fixtures/fonts/type0-identity.pdf` | 1 | 4 | 16 | 0 | 0 |
| `fixtures/realworld/01-chrome-article.pdf` | 2 | 21 | 67 | 17 | 0 |
| `fixtures/realworld/02-chrome-two-column.pdf` | 1 | 15 | 49 | 11 | 0 |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 1 | 8 | 23 | 9 | 0 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 1 | 24 | 56 | 34 | 6 |
| `fixtures/realworld/05-webkit-report.pdf` | 1 | 7 | 27 | 1 | 0 |
| `fixtures/realworld/06-webkit-two-column.pdf` | 1 | 13 | 46 | 6 | 0 |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 1 | 5 | 15 | 5 | 0 |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 1 | 3 | 4 | 8 | 0 |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 2 | 11 | 30 | 14 | 0 |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 1 | 4 | 10 | 6 | 0 |
| `fixtures/realworld/11-appkit-print-op.pdf` | 1 | 6 | 19 | 5 | 0 |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 1 | 9 | 27 | 9 | 0 |

## Case Breakdown

| Case | Pass | Fail | Skip |
|---|---:|---:|---:|
| `a_reorder` | 134 | 13 | 3 |
| `b_new_chars` | 106 | 44 | 0 |
| `c_shorter` | 121 | 26 | 3 |
| `d_longer` | 108 | 42 | 0 |

## Failure Reasons

- **Total FAILs**: 125 — **ENGINE errors (`edit_span` returned `Err`)**: 21; **CHECKER-side reasons (`editcheck.swift` / post-edit check failed after `edit_span` returned `Ok`)**: 104

### Top 3 Failure Reasons (with 2 examples each)

| Rank | Source | Normalized Reason | FAILs | Example 1 | Example 2 |
|---:|---|---|---:|---|---|
| 1 | `CHECKER` | `A: after page text differs from expected replacement` | 26 | `01-chrome-article.pdf` p0 s10 `b_new_chars` (` is decoded via its…` -> `QZXJKWV78—’€`) | `01-chrome-article.pdf` p0 s10 `c_shorter` (` is decoded via its…` -> `is decoded`) |
| 2 | `CHECKER` | `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text` | 20 | `02-chrome-two-column.pdf` p0 s0 `a_reorder` (`Two-Column Quarterl…` -> `feirBylret rauQnmul…`) | `02-chrome-two-column.pdf` p0 s0 `b_new_chars` (`Two-Column Quarterl…` -> `ZXJKWV789—’€`) |
| 3 | `ENGINE` | `edit_span: could not add the missing glyphs "<chars>" to font <font>` | 9 | `04-chrome-invoice-form.pdf` p0 s9 `b_new_chars` (`$150.00` -> `QZXJK—’`) | `04-chrome-invoice-form.pdf` p0 s10 `b_new_chars` (`$600.00` -> `QZXJK—’`) |

### Distinct Normalized Reasons — ENGINE Errors (`edit_span` returned `Err`)

| Normalized Reason | FAILs | PDFs (count) | Examples (up to 2) |
|---|---:|---|---|
| `edit_span: could not add the missing glyphs "<chars>" to font <font>` | 9 | '12-cid2-type0-invoice.pdf' (5), '04-chrome-invoice-form.pdf' (4) | `04-chrome-invoice-form.pdf` p0 s9 `b_new_chars` (`$150.00` -> `QZXJK—’`); `04-chrome-invoice-form.pdf` p0 s10 `b_new_chars` (`$600.00` -> `QZXJK—’`) |
| `edit_span: the selected text is ambiguous (<N> identical occurrences)` | 6 | '04-chrome-invoice-form.pdf' (5), '01-chrome-article.pdf' (1) | `01-chrome-article.pdf` p0 s9 `b_new_chars` (` or` -> `QZX—`); `04-chrome-invoice-form.pdf` p0 s8 `b_new_chars` (`4` -> `QZX—`) |
| `edit_span: no PDF glyph name for '<ch>'` | 2 | '09-pdfkit-contract-rotated.pdf' (2) | `09-pdfkit-contract-rotated.pdf` p0 s5 `b_new_chars` (`ffl` -> `QZX—`); `09-pdfkit-contract-rotated.pdf` p0 s5 `d_longer` (`ffl` -> `ffl ffl`) |
| `edit_span: unsupported simple-font character '<ch>'` | 2 | '09-pdfkit-contract-rotated.pdf' (2) | `09-pdfkit-contract-rotated.pdf` p0 s5 `a_reorder` (`ffl` -> `lff`); `09-pdfkit-contract-rotated.pdf` p0 s5 `c_shorter` (`ffl` -> `fl`) |
| `edit_span: could not save edited text: font parse error: CFF fonts are not supported by subsetter; use the TrueType var…` | 1 | '08-coretext-cid-cjk.pdf' (1) | `08-coretext-cid-cjk.pdf` p0 s1 `b_new_chars` (`Japanese CID sample…` -> `QZXKWV789—’€`) |
| `edit_span: could not save edited text: font parse error: font subsetting failed: required table glyf not found` | 1 | '08-coretext-cid-cjk.pdf' (1) | `08-coretext-cid-cjk.pdf` p0 s2 `b_new_chars` (`Simplified Chinese:…` -> `QZXJKWV78—’€`) |

### Distinct Normalized Reasons — CHECKER-Side Reasons (`editcheck.swift` / post-edit check failed)

| Normalized Reason | FAILs | PDFs (count) | Examples (up to 2) |
|---|---:|---|---|
| `A: after page text differs from expected replacement` | 26 | '06-webkit-two-column.pdf' (6), '09-pdfkit-contract-rotated.pdf' (6), '01-chrome-article.pdf' (5), '02-chrome-two-colum… | `01-chrome-article.pdf` p0 s10 `b_new_chars` (` is decoded via its…` -> `QZXJKWV78—’€`); `01-chrome-article.pdf` p0 s10 `c_shorter` (` is decoded via its…` -> `is decoded`) |
| `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text` | 20 | '04-chrome-invoice-form.pdf' (9), '02-chrome-two-column.pdf' (4), '03-chrome-ligatures-kerning.pdf' (4), '08-coretext-c… | `02-chrome-two-column.pdf` p0 s0 `a_reorder` (`Two-Column Quarterl…` -> `feirBylret rauQnmul…`); `02-chrome-two-column.pdf` p0 s0 `b_new_chars` (`Two-Column Quarterl…` -> `ZXJKWV789—’€`) |
| `A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text…` | 8 | '10-textutil-cupsfilter.pdf' (3), '12-cid2-type0-invoice.pdf' (3), '07-coretext-kerned-ligatures.pdf' (1), '11-appkit-p… | `07-coretext-kerned-ligatures.pdf` p0 s0 `d_longer` (`CoreText Kerning & …` -> `CoreText Kerning & …`); `10-textutil-cupsfilter.pdf` p0 s0 `d_longer` (`Folio Plain-Text Me…` -> `Folio Plain-Text Me…`) |
| `C: missing ink for characters: [<chars>]` | 8 | '01-chrome-article.pdf' (3), '02-chrome-two-column.pdf' (3), '03-chrome-ligatures-kerning.pdf' (2) | `01-chrome-article.pdf` p0 s3 `d_longer` (`modifies a single l…` -> `modifies a single l…`); `01-chrome-article.pdf` p0 s5 `d_longer` (`Important: Subset f…` -> `Important: Subset f…`) |
| `D: could not find old text in before.pdf content stream` | 7 | '11-appkit-print-op.pdf' (4), '08-coretext-cid-cjk.pdf' (3) | `08-coretext-cid-cjk.pdf` p0 s1 `a_reorder` (`Japanese CID sample…` -> `書文トステ年62 02都 京・京東:e…`); `08-coretext-cid-cjk.pdf` p0 s1 `c_shorter` (`Japanese CID sample…` -> `Japanese CID sample`) |
| `B: <N> pixels changed outside edited span union bbox` | 6 | '01-chrome-article.pdf' (3), '03-chrome-ligatures-kerning.pdf' (2), '02-chrome-two-column.pdf' (1) | `01-chrome-article.pdf` p0 s6 `b_new_chars` (`system fonts.` -> `QZXJKWV78—’€`); `01-chrome-article.pdf` p0 s9 `d_longer` (` or` -> ` or oro`) |
| `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text; C: new text selecti…` | 4 | '07-coretext-kerned-ligatures.pdf' (4) | `07-coretext-kerned-ligatures.pdf` p0 s2 `a_reorder` (`WIDE KERNED SUBTITLE` -> `ELTI TBUSDE NREKEDIW`); `07-coretext-kerned-ligatures.pdf` p0 s2 `b_new_chars` (`WIDE KERNED SUBTITLE` -> `QZXJV789?—’€`) |
| `D: font resource changed from /G3 to /HR0` | 4 | '04-chrome-invoice-form.pdf' (4) | `04-chrome-invoice-form.pdf` p0 s2 `b_new_chars` (`CLIENT NAME` -> `QZXJKWV7—’€`); `04-chrome-invoice-form.pdf` p0 s3 `b_new_chars` (`PURCHASE ORDER / RE…` -> `QZXJKWV78—’€`) |
| `A: after page text differs from expected replacement; B: <N> pixels changed outside edited span union bbox` | 3 | '04-chrome-invoice-form.pdf' (2), '12-cid2-type0-invoice.pdf' (1) | `04-chrome-invoice-form.pdf` p0 s14 `c_shorter` (`$450.00` -> `54$`); `04-chrome-invoice-form.pdf` p0 s14 `d_longer` (`$450.00` -> `$450.00 $45`) |
| `A: after page text differs from expected replacement; D: font resource changed from /G1 to /G7` | 3 | '04-chrome-invoice-form.pdf' (3) | `04-chrome-invoice-form.pdf` p0 s8 `d_longer` (`4` -> `4 444`); `04-chrome-invoice-form.pdf` p0 s12 `d_longer` (`1` -> `1 111`) |
| `B: <N> pixels changed outside edited span union bbox; D: new text was split across multiple font resources: ["F9", "F6"]` | 3 | '01-chrome-article.pdf' (3) | `01-chrome-article.pdf` p0 s12 `d_longer` (`Tj` -> `Tj TjT`); `01-chrome-article.pdf` p0 s13 `d_longer` (`TJ` -> `TJ TJT`) |
| `D: font resource changed from /G4 to /HR0` | 3 | '04-chrome-invoice-form.pdf' (3) | `04-chrome-invoice-form.pdf` p0 s11 `b_new_chars` (`PDF Font Engine Aud…` -> `QZXJKWV78—’€`); `04-chrome-invoice-form.pdf` p0 s15 `b_new_chars` (`CoreText Re-Subsett…` -> `QZXJKWV78—’€`) |
| `A: after page text differs from expected replacement; C: missing ink for characters: [<chars>]; D: could not find old t…` | 2 | '09-pdfkit-contract-rotated.pdf' (2) | `09-pdfkit-contract-rotated.pdf` p1 s2 `a_reorder` (`fi` -> `if`); `09-pdfkit-contract-rotated.pdf` p1 s2 `c_shorter` (`fi` -> `f`) |
| `A: after page text differs from expected replacement; B: <N> pixels changed outside edited span union bbox; C: missing …` | 1 | '09-pdfkit-contract-rotated.pdf' (1) | `09-pdfkit-contract-rotated.pdf` p1 s2 `d_longer` (`fi` -> `fi fif`) |
| `A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream` | 1 | '09-pdfkit-contract-rotated.pdf' (1) | `09-pdfkit-contract-rotated.pdf` p1 s2 `b_new_chars` (`fi` -> `QZX—`) |
| `A: after page text differs from expected replacement; D: font resource changed from /F6 to /F4` | 1 | '01-chrome-article.pdf' (1) | `01-chrome-article.pdf` p0 s9 `c_shorter` (` or` -> `o`) |
| `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text; D: font resource ch…` | 1 | '04-chrome-invoice-form.pdf' (1) | `04-chrome-invoice-form.pdf` p0 s0 `b_new_chars` (`INVOICE #FOL-2026-0…` -> `QZXJKW789—’€`) |
| `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text; D: font resource ch…` | 1 | '04-chrome-invoice-form.pdf' (1) | `04-chrome-invoice-form.pdf` p0 s1 `b_new_chars` (`STATUS: DUE NET 15` -> `QZXJKWV78—’€`) |
| `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text; D: font resource ch…` | 1 | '04-chrome-invoice-form.pdf' (1) | `04-chrome-invoice-form.pdf` p0 s7 `b_new_chars` (`Item Description` -> `QZXJKWV78—’€`) |
| `D: font resource changed from /F6 to /F5` | 1 | '01-chrome-article.pdf' (1) | `01-chrome-article.pdf` p0 s9 `a_reorder` (` or` -> ` ro`) |

### Failure Reasons Per PDF

| PDF | Source | Normalized Reason | FAILs | Examples (up to 2) |
|---|---|---|---:|---|
| `fixtures/realworld/01-chrome-article.pdf` | `CHECKER` | `A: after page text differs from expected replacement` | 5 | `01-chrome-article.pdf` p0 s10 `b_new_chars` (` is decoded via its…` -> `QZXJKWV78—’€`); `01-chrome-article.pdf` p0 s10 `c_shorter` (` is decoded via its…` -> `is decoded`) |
| `fixtures/realworld/01-chrome-article.pdf` | `CHECKER` | `C: missing ink for characters: [<chars>]` | 3 | `01-chrome-article.pdf` p0 s3 `d_longer` (`modifies a single l…` -> `modifies a single l…`); `01-chrome-article.pdf` p0 s5 `d_longer` (`Important: Subset f…` -> `Important: Subset f…`) |
| `fixtures/realworld/01-chrome-article.pdf` | `CHECKER` | `B: <N> pixels changed outside edited span union bbox` | 3 | `01-chrome-article.pdf` p0 s6 `b_new_chars` (`system fonts.` -> `QZXJKWV78—’€`); `01-chrome-article.pdf` p0 s9 `d_longer` (` or` -> ` or oro`) |
| `fixtures/realworld/01-chrome-article.pdf` | `CHECKER` | `B: <N> pixels changed outside edited span union bbox; D: new text was split across multiple font resources: […` | 3 | `01-chrome-article.pdf` p0 s12 `d_longer` (`Tj` -> `Tj TjT`); `01-chrome-article.pdf` p0 s13 `d_longer` (`TJ` -> `TJ TJT`) |
| `fixtures/realworld/01-chrome-article.pdf` | `CHECKER` | `D: font resource changed from /F6 to /F5` | 1 | `01-chrome-article.pdf` p0 s9 `a_reorder` (` or` -> ` ro`) |
| `fixtures/realworld/01-chrome-article.pdf` | `ENGINE` | `edit_span: the selected text is ambiguous (<N> identical occurrences)` | 1 | `01-chrome-article.pdf` p0 s9 `b_new_chars` (` or` -> `QZX—`) |
| `fixtures/realworld/01-chrome-article.pdf` | `CHECKER` | `A: after page text differs from expected replacement; D: font resource changed from /F6 to /F4` | 1 | `01-chrome-article.pdf` p0 s9 `c_shorter` (` or` -> `o`) |
| `fixtures/realworld/02-chrome-two-column.pdf` | `CHECKER` | `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text` | 4 | `02-chrome-two-column.pdf` p0 s0 `a_reorder` (`Two-Column Quarterl…` -> `feirBylret rauQnmul…`); `02-chrome-two-column.pdf` p0 s0 `b_new_chars` (`Two-Column Quarterl…` -> `ZXJKWV789—’€`) |
| `fixtures/realworld/02-chrome-two-column.pdf` | `CHECKER` | `C: missing ink for characters: [<chars>]` | 3 | `02-chrome-two-column.pdf` p0 s2 `d_longer` (`Right Column: Layou…` -> `Right Column: Layou…`); `02-chrome-two-column.pdf` p0 s4 `d_longer` (`The right column si…` -> `The right column si…`) |
| `fixtures/realworld/02-chrome-two-column.pdf` | `CHECKER` | `A: after page text differs from expected replacement` | 3 | `02-chrome-two-column.pdf` p0 s3 `d_longer` (`The left column occ…` -> `The left column occ…`); `02-chrome-two-column.pdf` p0 s7 `d_longer` (`Editing a span in t…` -> `Editing a span in t…`) |
| `fixtures/realworld/02-chrome-two-column.pdf` | `CHECKER` | `B: <N> pixels changed outside edited span union bbox` | 1 | `02-chrome-two-column.pdf` p0 s13 `b_new_chars` (`span_left = (x: 48p…` -> `QZXJKWV79—’€`) |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | `CHECKER` | `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text` | 4 | `03-chrome-ligatures-kerning.pdf` p0 s6 `a_reorder` (`TRACKED SECTION SUB…` -> `GNICAPS ARTXEHT IWE…`); `03-chrome-ligatures-kerning.pdf` p0 s6 `b_new_chars` (`TRACKED SECTION SUB…` -> `QZJV789?&—’€`) |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | `CHECKER` | `C: missing ink for characters: [<chars>]` | 2 | `03-chrome-ligatures-kerning.pdf` p0 s0 `d_longer` (`WAFFLE OFFICE PROFI…` -> `WAFFLE OFFICE PROFI…`); `03-chrome-ligatures-kerning.pdf` p0 s4 `d_longer` (`Kerned pairs: AVATA…` -> `Kerned pairs: AVATA…`) |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | `CHECKER` | `B: <N> pixels changed outside edited span union bbox` | 2 | `03-chrome-ligatures-kerning.pdf` p0 s2 `b_new_chars` (`Italic ligatures:` -> `QZXJKWV78—’€`); `03-chrome-ligatures-kerning.pdf` p0 s3 `d_longer` (` baffled staff fill…` -> ` baffled staff fill…`) |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | `CHECKER` | `A: after page text differs from expected replacement` | 1 | `03-chrome-ligatures-kerning.pdf` p0 s3 `c_shorter` (` baffled staff fill…` -> `baffled staff fille…`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `CHECKER` | `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text` | 9 | `04-chrome-invoice-form.pdf` p0 s0 `a_reorder` (`INVOICE #FOL-2026-0…` -> `410-620 2-LOF#ECIOV…`); `04-chrome-invoice-form.pdf` p0 s0 `c_shorter` (`INVOICE #FOL-2026-0…` -> `INVOICE #F`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `ENGINE` | `edit_span: the selected text is ambiguous (<N> identical occurrences)` | 5 | `04-chrome-invoice-form.pdf` p0 s8 `b_new_chars` (`4` -> `QZX—`); `04-chrome-invoice-form.pdf` p0 s12 `b_new_chars` (`1` -> `QZX—`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `CHECKER` | `D: font resource changed from /G3 to /HR0` | 4 | `04-chrome-invoice-form.pdf` p0 s2 `b_new_chars` (`CLIENT NAME` -> `QZXJKWV7—’€`); `04-chrome-invoice-form.pdf` p0 s3 `b_new_chars` (`PURCHASE ORDER / RE…` -> `QZXJKWV78—’€`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `ENGINE` | `edit_span: could not add the missing glyphs "<chars>" to font <font>` | 4 | `04-chrome-invoice-form.pdf` p0 s9 `b_new_chars` (`$150.00` -> `QZXJK—’`); `04-chrome-invoice-form.pdf` p0 s10 `b_new_chars` (`$600.00` -> `QZXJK—’`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `CHECKER` | `A: after page text differs from expected replacement; D: font resource changed from /G1 to /G7` | 3 | `04-chrome-invoice-form.pdf` p0 s8 `d_longer` (`4` -> `4 444`); `04-chrome-invoice-form.pdf` p0 s12 `d_longer` (`1` -> `1 111`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `CHECKER` | `D: font resource changed from /G4 to /HR0` | 3 | `04-chrome-invoice-form.pdf` p0 s11 `b_new_chars` (`PDF Font Engine Aud…` -> `QZXJKWV78—’€`); `04-chrome-invoice-form.pdf` p0 s15 `b_new_chars` (`CoreText Re-Subsett…` -> `QZXJKWV78—’€`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `CHECKER` | `A: after page text differs from expected replacement; B: <N> pixels changed outside edited span union bbox` | 2 | `04-chrome-invoice-form.pdf` p0 s14 `c_shorter` (`$450.00` -> `54$`); `04-chrome-invoice-form.pdf` p0 s14 `d_longer` (`$450.00` -> `$450.00 $45`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `CHECKER` | `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text; D: font r…` | 1 | `04-chrome-invoice-form.pdf` p0 s0 `b_new_chars` (`INVOICE #FOL-2026-0…` -> `QZXJKW789—’€`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `CHECKER` | `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text; D: font r…` | 1 | `04-chrome-invoice-form.pdf` p0 s1 `b_new_chars` (`STATUS: DUE NET 15` -> `QZXJKWV78—’€`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `CHECKER` | `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text; D: font r…` | 1 | `04-chrome-invoice-form.pdf` p0 s7 `b_new_chars` (`Item Description` -> `QZXJKWV78—’€`) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | `CHECKER` | `A: after page text differs from expected replacement` | 1 | `04-chrome-invoice-form.pdf` p0 s14 `a_reorder` (`$450.00` -> `00.054$`) |
| `fixtures/realworld/05-webkit-report.pdf` | `CHECKER` | `A: after page text differs from expected replacement` | 1 | `05-webkit-report.pdf` p0 s2 `c_shorter` (`copy. Official prof…` -> `copy. Official`) |
| `fixtures/realworld/06-webkit-two-column.pdf` | `CHECKER` | `A: after page text differs from expected replacement` | 6 | `06-webkit-two-column.pdf` p0 s4 `b_new_chars` (` left column text` -> `QZXJKWV78—’€`); `06-webkit-two-column.pdf` p0 s4 `c_shorter` (` left column text` -> `left column t`) |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | `CHECKER` | `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text; C: new te…` | 4 | `07-coretext-kerned-ligatures.pdf` p0 s2 `a_reorder` (`WIDE KERNED SUBTITLE` -> `ELTI TBUSDE NREKEDIW`); `07-coretext-kerned-ligatures.pdf` p0 s2 `b_new_chars` (`WIDE KERNED SUBTITLE` -> `QZXJV789?—’€`) |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | `CHECKER` | `A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C…` | 1 | `07-coretext-kerned-ligatures.pdf` p0 s0 `d_longer` (`CoreText Kerning & …` -> `CoreText Kerning & …`) |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | `CHECKER` | `D: could not find old text in before.pdf content stream` | 3 | `08-coretext-cid-cjk.pdf` p0 s1 `a_reorder` (`Japanese CID sample…` -> `書文トステ年62 02都 京・京東:e…`); `08-coretext-cid-cjk.pdf` p0 s1 `c_shorter` (`Japanese CID sample…` -> `Japanese CID sample`) |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | `CHECKER` | `A: old text not found in before.pdf page <P>; B: could not locate PDFSelection for old or new text` | 3 | `08-coretext-cid-cjk.pdf` p0 s2 `a_reorder` (`Simplified Chinese:…` -> `试测器辑编FDP⽣原 地本:eseni…`); `08-coretext-cid-cjk.pdf` p0 s2 `c_shorter` (`Simplified Chinese:…` -> `Simplified Chine`) |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | `ENGINE` | `edit_span: could not save edited text: font parse error: CFF fonts are not supported by subsetter; use the Tr…` | 1 | `08-coretext-cid-cjk.pdf` p0 s1 `b_new_chars` (`Japanese CID sample…` -> `QZXKWV789—’€`) |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | `ENGINE` | `edit_span: could not save edited text: font parse error: font subsetting failed: required table glyf not found` | 1 | `08-coretext-cid-cjk.pdf` p0 s2 `b_new_chars` (`Simplified Chinese:…` -> `QZXJKWV78—’€`) |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | `CHECKER` | `A: after page text differs from expected replacement` | 6 | `09-pdfkit-contract-rotated.pdf` p0 s4 `b_new_chars` (`Accept o` -> `QZXJKW—’`); `09-pdfkit-contract-rotated.pdf` p0 s4 `c_shorter` (`Accept o` -> `Acce`) |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | `ENGINE` | `edit_span: unsupported simple-font character '<ch>'` | 2 | `09-pdfkit-contract-rotated.pdf` p0 s5 `a_reorder` (`ffl` -> `lff`); `09-pdfkit-contract-rotated.pdf` p0 s5 `c_shorter` (`ffl` -> `fl`) |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | `ENGINE` | `edit_span: no PDF glyph name for '<ch>'` | 2 | `09-pdfkit-contract-rotated.pdf` p0 s5 `b_new_chars` (`ffl` -> `QZX—`); `09-pdfkit-contract-rotated.pdf` p0 s5 `d_longer` (`ffl` -> `ffl ffl`) |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | `CHECKER` | `A: after page text differs from expected replacement; C: missing ink for characters: [<chars>]; D: could not …` | 2 | `09-pdfkit-contract-rotated.pdf` p1 s2 `a_reorder` (`fi` -> `if`); `09-pdfkit-contract-rotated.pdf` p1 s2 `c_shorter` (`fi` -> `f`) |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | `CHECKER` | `A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream` | 1 | `09-pdfkit-contract-rotated.pdf` p1 s2 `b_new_chars` (`fi` -> `QZX—`) |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | `CHECKER` | `A: after page text differs from expected replacement; B: <N> pixels changed outside edited span union bbox; C…` | 1 | `09-pdfkit-contract-rotated.pdf` p1 s2 `d_longer` (`fi` -> `fi fif`) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | `CHECKER` | `A: after page text differs from expected replacement` | 3 | `10-textutil-cupsfilter.pdf` p0 s0 `c_shorter` (`Folio Plain-Text Me…` -> `Folio Plain-Text Me…`); `10-textutil-cupsfilter.pdf` p0 s2 `b_new_chars` (` subset Monaco text…` -> `QZXJKWV78—’€`) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | `CHECKER` | `A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C…` | 3 | `10-textutil-cupsfilter.pdf` p0 s0 `d_longer` (`Folio Plain-Text Me…` -> `Folio Plain-Text Me…`); `10-textutil-cupsfilter.pdf` p0 s1 `d_longer` (`ng textutil -conver…` -> `ng textutil -conver…`) |
| `fixtures/realworld/11-appkit-print-op.pdf` | `CHECKER` | `D: could not find old text in before.pdf content stream` | 4 | `11-appkit-print-op.pdf` p0 s5 `a_reorder` (`7pt fine print gene…` -> `.no itar epOtn irPS…`); `11-appkit-print-op.pdf` p0 s5 `b_new_chars` (`7pt fine print gene…` -> `QZXJWV89?—’€`) |
| `fixtures/realworld/11-appkit-print-op.pdf` | `CHECKER` | `A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C…` | 1 | `11-appkit-print-op.pdf` p0 s1 `d_longer` (`This document was r…` -> `This document was r…`) |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | `ENGINE` | `edit_span: could not add the missing glyphs "<chars>" to font <font>` | 5 | `12-cid2-type0-invoice.pdf` p0 s1 `b_new_chars` (`Client: Cascade Typ…` -> `QZXJKWV78—’€`); `12-cid2-type0-invoice.pdf` p0 s2 `b_new_chars` (`Line Item A — Subse…` -> `QZXJKWV78’€–`) |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | `CHECKER` | `A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C…` | 3 | `12-cid2-type0-invoice.pdf` p0 s3 `d_longer` (`$1,200.00` -> `$1,200.00 $1,`); `12-cid2-type0-invoice.pdf` p0 s5 `d_longer` (`$640.00` -> `$640.00 $64`) |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | `CHECKER` | `A: after page text differs from expected replacement; B: <N> pixels changed outside edited span union bbox` | 1 | `12-cid2-type0-invoice.pdf` p0 s0 `b_new_chars` (`STATEMENT #INV-904` -> `QZXJKW78?—’€`) |

## Full Pass/Fail Table

| PDF | Page | Span | Font | Case | Old -> New | EditOutcome | A | B | C | D | Result | Reason |
|---|---:|---:|---|---|---|---|---|---|---|---|---|---|
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 18.0p… | `a_reorder` | `Multi-Line Paragraph Sample` -> `elpmaShpar garaPeniL -itluM` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 18.0p… | `b_new_chars` | `Multi-Line Paragraph Sample` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 18.0p… | `c_shorter` | `Multi-Line Paragraph Sample` -> `Multi-Line Pa` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 18.0p… | `d_longer` | `Multi-Line Paragraph Sample` -> `Multi-Line Paragraph Sample…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `a_reorder` | `Folio edits existing PDF li…` -> `elihw maert stnetnoc ega pe…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `b_new_chars` | `Folio edits existing PDF li…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `c_shorter` | `Folio edits existing PDF li…` -> `Folio edits existing PDF li…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `d_longer` | `Folio edits existing PDF li…` -> `Folio edits existing PDF li…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `a_reorder` | `keeping the original font, …` -> `depparw hca E.tcatni enile …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `b_new_chars` | `keeping the original font, …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `c_shorter` | `keeping the original font, …` -> `keeping the original font, …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `d_longer` | `keeping the original font, …` -> `keeping the original font, …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `a_reorder` | `line below sits at its own …` -> `enil enost egra tt ide -ot …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `b_new_chars` | `line below sits at its own …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `c_shorter` | `line below sits at its own …` -> `line below sits at its own …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `d_longer` | `line below sits at its own …` -> `line below sits at its own …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `a_reorder` | `cleanly without disturbing …` -> `.hparga rapehtn isenilgnir …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `b_new_chars` | `cleanly without disturbing …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `c_shorter` | `cleanly without disturbing …` -> `cleanly without disturbing …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/multiline-paragraph.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `d_longer` | `cleanly without disturbing …` -> `cleanly without disturbing …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `a_reorder` | `Folio Font Specimen` -> `nemic epSt noFoiloF` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `b_new_chars` | `Folio Font Specimen` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `c_shorter` | `Folio Font Specimen` -> `Folio Fon` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `d_longer` | `Folio Font Specimen` -> `Folio Font Specimen Foli` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `a_reorder` | `Regular Georgia serif line …` -> `.gnitid erofeni lfire saig …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `b_new_chars` | `Regular Georgia serif line …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `c_shorter` | `Regular Georgia serif line …` -> `Regular Georgia ser` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 13.0pt) | `d_longer` | `Regular Georgia serif line …` -> `Regular Georgia serif line …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 2 | /TT3 AAAAAD+Georgia-Italic (TrueType, 13.… | `a_reorder` | `Italic Georgia note with su…` -> `.sisah pmeeltb usht iwet on…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 2 | /TT3 AAAAAD+Georgia-Italic (TrueType, 13.… | `b_new_chars` | `Italic Georgia note with su…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 2 | /TT3 AAAAAD+Georgia-Italic (TrueType, 13.… | `c_shorter` | `Italic Georgia note with su…` -> `Italic Georgia note` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 2 | /TT3 AAAAAD+Georgia-Italic (TrueType, 13.… | `d_longer` | `Italic Georgia note with su…` -> `Italic Georgia note with su…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 3 | /TT4 AAAAAE+HelveticaNeue (TrueType, 13.0… | `a_reorder` | `Helvetica Neue clean sans-s…` -> `.txetydob fire s-sna snaelc…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 3 | /TT4 AAAAAE+HelveticaNeue (TrueType, 13.0… | `b_new_chars` | `Helvetica Neue clean sans-s…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 3 | /TT4 AAAAAE+HelveticaNeue (TrueType, 13.0… | `c_shorter` | `Helvetica Neue clean sans-s…` -> `Helvetica Neue clean` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 3 | /TT4 AAAAAE+HelveticaNeue (TrueType, 13.0… | `d_longer` | `Helvetica Neue clean sans-s…` -> `Helvetica Neue clean sans-s…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 4 | /TT5 AAAAAF+HelveticaNeue-Bold (TrueType,… | `a_reorder` | `Helvetica Neue Bold section…` -> `.lebalnoi tces dloB eueNaci…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 4 | /TT5 AAAAAF+HelveticaNeue-Bold (TrueType,… | `b_new_chars` | `Helvetica Neue Bold section…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 4 | /TT5 AAAAAF+HelveticaNeue-Bold (TrueType,… | `c_shorter` | `Helvetica Neue Bold section…` -> `Helvetica Neue Bo` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 4 | /TT5 AAAAAF+HelveticaNeue-Bold (TrueType,… | `d_longer` | `Helvetica Neue Bold section…` -> `Helvetica Neue Bold section…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 5 | /TT6 AAAAAG+CourierNewPSMT (TrueType, 12.… | `a_reorder` | `Courier New monospace code …` -> `;24=xte l:e lpmasedoc ecap …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 5 | /TT6 AAAAAG+CourierNewPSMT (TrueType, 12.… | `b_new_chars` | `Courier New monospace code …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 5 | /TT6 AAAAAG+CourierNewPSMT (TrueType, 12.… | `c_shorter` | `Courier New monospace code …` -> `Courier New monospace c` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 5 | /TT6 AAAAAG+CourierNewPSMT (TrueType, 12.… | `d_longer` | `Courier New monospace code …` -> `Courier New monospace code …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 6 | /TT1 AAAAAB+Georgia-Bold (TrueType, 13.0p… | `a_reorder` | `Coloured crimson notice in …` -> `.dloBaig roeGnie citonn os …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 6 | /TT1 AAAAAB+Georgia-Bold (TrueType, 13.0p… | `b_new_chars` | `Coloured crimson notice in …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 6 | /TT1 AAAAAB+Georgia-Bold (TrueType, 13.0p… | `c_shorter` | `Coloured crimson notice in …` -> `Coloured crimson not` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 6 | /TT1 AAAAAB+Georgia-Bold (TrueType, 13.0p… | `d_longer` | `Coloured crimson notice in …` -> `Coloured crimson notice in …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 7 | /TT7 AAAAAH+HelveticaNeue-Italic (TrueTyp… | `a_reorder` | `Coloured teal caption in He…` -> `.eueNaci tevl eHninoi tp ac…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 7 | /TT7 AAAAAH+HelveticaNeue-Italic (TrueTyp… | `b_new_chars` | `Coloured teal caption in He…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 7 | /TT7 AAAAAH+HelveticaNeue-Italic (TrueTyp… | `c_shorter` | `Coloured teal caption in He…` -> `Coloured teal captio` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 7 | /TT7 AAAAAH+HelveticaNeue-Italic (TrueTyp… | `d_longer` | `Coloured teal caption in He…` -> `Coloured teal caption in He…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 0 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 12.… | `a_reorder` | `Second line on rotated page…` -> `.weNre iruo Cn iegapde tato…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 0 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 12.… | `b_new_chars` | `Second line on rotated page…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 0 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 12.… | `c_shorter` | `Second line on rotated page…` -> `Second line on rotate` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 0 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 12.… | `d_longer` | `Second line on rotated page…` -> `Second line on rotated page…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 1 | /TT2 AAAAAC+HelveticaNeue (TrueType, 13.0… | `a_reorder` | `First line on rotated page …` -> `.eueN acit ev leHnieg apde …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 1 | /TT2 AAAAAC+HelveticaNeue (TrueType, 13.0… | `b_new_chars` | `First line on rotated page …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 1 | /TT2 AAAAAC+HelveticaNeue (TrueType, 13.0… | `c_shorter` | `First line on rotated page …` -> `First line on rotated` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 1 | /TT2 AAAAAC+HelveticaNeue (TrueType, 13.0… | `d_longer` | `First line on rotated page …` -> `First line on rotated page …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 2 | /TT1 AAAAAB+Georgia-Bold (TrueType, 20.0p… | `a_reorder` | `Rotated Page Heading (90 de…` -> `)ged09( gnid aeHegaP det at…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 2 | /TT1 AAAAAB+Georgia-Bold (TrueType, 20.0p… | `b_new_chars` | `Rotated Page Heading (90 de…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 2 | /TT1 AAAAAB+Georgia-Bold (TrueType, 20.0p… | `c_shorter` | `Rotated Page Heading (90 de…` -> `Rotated Page H` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/rotated-90.pdf` | 0 | 2 | /TT1 AAAAAB+Georgia-Bold (TrueType, 20.0p… | `d_longer` | `Rotated Page Heading (90 de…` -> `Rotated Page Heading (90 de…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 0 | /F1 Helvetica (Std14, 20.0pt) | `a_reorder` | `Standard-14 Helvetica Headi…` -> `gnidaeHacit evleH41-d radna…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 0 | /F1 Helvetica (Std14, 20.0pt) | `b_new_chars` | `Standard-14 Helvetica Headi…` -> `QZXJKWV78—’€` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 0 | /F1 Helvetica (Std14, 20.0pt) | `c_shorter` | `Standard-14 Helvetica Headi…` -> `Standard-14 He` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 0 | /F1 Helvetica (Std14, 20.0pt) | `d_longer` | `Standard-14 Helvetica Headi…` -> `Standard-14 Helvetica Headi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 1 | /F1 Helvetica (Std14, 13.0pt) | `a_reorder` | `Plain Helvetica body line w…` -> `.atad tnofdedde bmet uoht i…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 1 | /F1 Helvetica (Std14, 13.0pt) | `b_new_chars` | `Plain Helvetica body line w…` -> `QZXJKWV78—’€` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 1 | /F1 Helvetica (Std14, 13.0pt) | `c_shorter` | `Plain Helvetica body line w…` -> `Plain Helvetica body line` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 1 | /F1 Helvetica (Std14, 13.0pt) | `d_longer` | `Plain Helvetica body line w…` -> `Plain Helvetica body line w…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 2 | /F2 Helvetica-Bold (Std14, 13.0pt) | `a_reorder` | `Helvetica Bold non-embedded…` -> `.gnitsete lyts rofenildedde…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 2 | /F2 Helvetica-Bold (Std14, 13.0pt) | `b_new_chars` | `Helvetica Bold non-embedded…` -> `QZXJKWV78—’€` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 2 | /F2 Helvetica-Bold (Std14, 13.0pt) | `c_shorter` | `Helvetica Bold non-embedded…` -> `Helvetica Bold non-embedd` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 2 | /F2 Helvetica-Bold (Std14, 13.0pt) | `d_longer` | `Helvetica Bold non-embedded…` -> `Helvetica Bold non-embedded…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 3 | /F3 Helvetica-Oblique (Std14, 13.0pt) | `a_reorder` | `Coloured Helvetica Oblique …` -> `.gnidocn eisnAniWn ienileu …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 3 | /F3 Helvetica-Oblique (Std14, 13.0pt) | `b_new_chars` | `Coloured Helvetica Oblique …` -> `QZXJKV789—’€` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 3 | /F3 Helvetica-Oblique (Std14, 13.0pt) | `c_shorter` | `Coloured Helvetica Oblique …` -> `Coloured Helvetica Oblique` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 3 | /F3 Helvetica-Oblique (Std14, 13.0pt) | `d_longer` | `Coloured Helvetica Oblique …` -> `Coloured Helvetica Oblique …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 0 | /F1 ABCDEF+Georgia (Type0Cid, 18.0pt) | `a_reorder` | `Type0 CIDFontType2 Identity…` -> `nemic epSH-ytitned I2epyTtn…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 0 | /F1 ABCDEF+Georgia (Type0Cid, 18.0pt) | `b_new_chars` | `Type0 CIDFontType2 Identity…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 0 | /F1 ABCDEF+Georgia (Type0Cid, 18.0pt) | `c_shorter` | `Type0 CIDFontType2 Identity…` -> `Type0 CIDFontType2` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 0 | /F1 ABCDEF+Georgia (Type0Cid, 18.0pt) | `d_longer` | `Type0 CIDFontType2 Identity…` -> `Type0 CIDFontType2 Identity…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 1 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `a_reorder` | `Subset Georgia with 2-byte …` -> `.edoci nUoTdna sDIh pylget …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 1 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `b_new_chars` | `Subset Georgia with 2-byte …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 1 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `c_shorter` | `Subset Georgia with 2-byte …` -> `Subset Georgia with 2-byt` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 1 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `d_longer` | `Subset Georgia with 2-byte …` -> `Subset Georgia with 2-byte …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 2 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `a_reorder` | `Budget €420.00 — Approved ∑…` -> `)β–αes ahP(∑de v orppA—00 .…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 2 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `b_new_chars` | `Budget €420.00 — Approved ∑…` -> `QZXJKWV78’“”` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 2 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `c_shorter` | `Budget €420.00 — Approved ∑…` -> `Budget €420.00 — Ap` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 2 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `d_longer` | `Budget €420.00 — Approved ∑…` -> `Budget €420.00 — Approved ∑…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 3 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `a_reorder` | `Coloured Identity-H line in…` -> `.laetpee dnienilH-y titn ed…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 3 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `b_new_chars` | `Coloured Identity-H line in…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 3 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `c_shorter` | `Coloured Identity-H line in…` -> `Coloured Identity-H` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/type0-identity.pdf` | 0 | 3 | /F1 ABCDEF+Georgia (Type0Cid, 13.0pt) | `d_longer` | `Coloured Identity-H line in…` -> `Coloured Identity-H line in…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `a_reorder` | `Folio Architecture Overview` -> `weivr evOerutcetih crAoiloF` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `b_new_chars` | `Folio Architecture Overview` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `c_shorter` | `Folio Architecture Overview` -> `Folio Archite` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `d_longer` | `Folio Architecture Overview` -> `Folio Architecture Overview…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 1 | /F5 BAAAAA+Georgia-Italic (Type0Cid, 11.5… | `a_reorder` | `Native macOS document editi…` -> `.sdaol puduo lcorezht iwgni…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 1 | /F5 BAAAAA+Georgia-Italic (Type0Cid, 11.5… | `b_new_chars` | `Native macOS document editi…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 1 | /F5 BAAAAA+Georgia-Italic (Type0Cid, 11.5… | `c_shorter` | `Native macOS document editi…` -> `Native macOS document editi` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 1 | /F5 BAAAAA+Georgia-Italic (Type0Cid, 11.5… | `d_longer` | `Native macOS document editi…` -> `Native macOS document editi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 2 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | `Folio parses page content s…` -> `resua nehwtc atni syatsyh p…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 2 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | `Folio parses page content s…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 2 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | `Folio parses page content s…` -> `Folio parses page content s…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 2 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | `Folio parses page content s…` -> `Folio parses page content s…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 3 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | `modifies a single line. Fon…` -> `erasecir t amnoit amrof sna…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 3 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | `modifies a single line. Fon…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 3 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | `modifies a single line. Fon…` -> `modifies a single line. Fon…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 3 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | `modifies a single line. Fon…` -> `modifies a single line. Fon…` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["s"] |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 4 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | `preserved across saves.` -> `.sevassso rcadev reserp` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 4 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | `preserved across saves.` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 4 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | `preserved across saves.` -> `preserved a` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 4 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | `preserved across saves.` -> `preserved across saves. pre…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 5 | /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt) | `a_reorder` | `Important: Subset fonts mis…` -> `SOcammorfd ettesb us-er era…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 5 | /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt) | `b_new_chars` | `Important: Subset fonts mis…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 5 | /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt) | `c_shorter` | `Important: Subset fonts mis…` -> `Important: Subset fonts mis…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 5 | /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt) | `d_longer` | `Important: Subset fonts mis…` -> `Important: Subset fonts mis…` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["a", "n"] |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 6 | /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt) | `a_reorder` | `system fonts.` -> `.stnof metsys` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 6 | /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt) | `b_new_chars` | `system fonts.` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 69 pixels changed outside edited span union bbox |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 6 | /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt) | `c_shorter` | `system fonts.` -> `system` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 6 | /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt) | `d_longer` | `system fonts.` -> `system fonts. sys` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 7 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `a_reorder` | `Content Stream Pipeline` -> `enilepi Pmaert StnetnoC` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 7 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `b_new_chars` | `Content Stream Pipeline` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 7 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `c_shorter` | `Content Stream Pipeline` -> `Content Str` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 7 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `d_longer` | `Content Stream Pipeline` -> `Content Stream Pipeline Con…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 8 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | `Each text-showing operator …` -> `sahc usrotarepogn iwohs-tx …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 8 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | `Each text-showing operator …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 8 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | `Each text-showing operator …` -> `Each text-showing` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 8 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | `Each text-showing operator …` -> `Each text-showing operator …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 9 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | ` or` -> ` ro` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: font resource changed from /F6 to /F5 |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 9 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | ` or` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 9 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | ` or` -> `o` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: font resource changed from /F6 to /F4 |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 9 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | ` or` -> ` or oro` | pres=True, resub=False, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 34 pixels changed outside edited span union bbox |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 10 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | ` is decoded via its font` -> ` tn ofstiai vde doc edsi` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 10 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | ` is decoded via its font` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 10 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | ` is decoded via its font` -> `is decoded` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 10 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | ` is decoded via its font` -> ` is decoded via its font is…` | pres=True, resub=False, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 47 pixels changed outside edited span union bbox |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 11 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | ` CMap or single-` -> ` -elg ni sropaMC` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 11 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | ` CMap or single-` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 11 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | ` CMap or single-` -> `CMap or` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 11 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | ` CMap or single-` -> ` CMap or single- CMap` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 12 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `Tj` -> `jT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 12 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `Tj` -> `QZX—` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 12 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `Tj` -> `j` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 12 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `Tj` -> `Tj TjT` | pres=True, resub=False, sub=0 | PASS | FAIL | PASS | FAIL | **FAIL** | B: 26 pixels changed outside edited span union bbox; D: new text was split across multiple font resources: ["F9", "F6"] |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 13 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `TJ` -> `JT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 13 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `TJ` -> `QZX—` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 13 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `TJ` -> `J` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 13 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `TJ` -> `TJ TJT` | pres=True, resub=False, sub=0 | PASS | FAIL | PASS | FAIL | **FAIL** | B: 25 pixels changed outside edited span union bbox; D: new text was split across multiple font resources: ["F9", "F6"] |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 14 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `/ToUnicode` -> `edocinUoT/` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 14 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `/ToUnicode` -> `QZXJKWV—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 14 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `/ToUnicode` -> `/ToUn` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 14 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `/ToUnicode` -> `/ToUnicode /To` | pres=True, resub=False, sub=0 | PASS | FAIL | PASS | FAIL | **FAIL** | B: 16 pixels changed outside edited span union bbox; D: new text was split across multiple font resources: ["F9", "F6"] |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 15 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | `byte encoding table before …` -> `.eni lesabybs napsg nipuor …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 15 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | `byte encoding table before …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 15 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | `byte encoding table before …` -> `byte encoding table before` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 15 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | `byte encoding table before …` -> `byte encoding table before …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 16 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `a_reorder` | `Page 1 fine print (7pt): In…` -> `.noi t acif irevt nofFDP la…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 16 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `b_new_chars` | `Page 1 fine print (7pt): In…` -> `QZXJKWV89—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 16 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `c_shorter` | `Page 1 fine print (7pt): In…` -> `Page 1 fine print (7pt): In…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 16 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `d_longer` | `Page 1 fine print (7pt): In…` -> `Page 1 fine print (7pt): In…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 0 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `a_reorder` | `Second Page Continuation` -> `noitau nitn oCegaPdnoceS` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 0 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `b_new_chars` | `Second Page Continuation` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 0 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `c_shorter` | `Second Page Continuation` -> `Second Page` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 0 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `d_longer` | `Second Page Continuation` -> `Second Page Continuation Se…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 1 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | `Multi-page documents must k…` -> `lausivdnat xetdetcar txen i…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 1 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | `Multi-page documents must k…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 1 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | `Multi-page documents must k…` -> `Multi-page documents must k…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 1 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | `Multi-page documents must k…` -> `Multi-page documents must k…` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["p", "a"] |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 2 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | `rendering when an earlier p…` -> `.detidesi egap re ilraena n…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 2 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | `rendering when an earlier p…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 2 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | `rendering when an earlier p…` -> `rendering when an ea` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 2 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | `rendering when an earlier p…` -> `rendering when an earlier p…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 3 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `a_reorder` | `Page 2 fine print (7pt): En…` -> `.eru t xife gap-i tlumss el…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 3 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `b_new_chars` | `Page 2 fine print (7pt): En…` -> `QZXJKWV89—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 3 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `c_shorter` | `Page 2 fine print (7pt): En…` -> `Page 2 fine print (7pt): En…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 3 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `d_longer` | `Page 2 fine print (7pt): En…` -> `Page 2 fine print (7pt): En…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `a_reorder` | `Two-Column Quarterly Brief` -> `feirBylret rauQnmulo C-owT` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `b_new_chars` | `Two-Column Quarterly Brief` -> `ZXJKWV789—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `c_shorter` | `Two-Column Quarterly Brief` -> `Two-Column Qu` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `d_longer` | `Two-Column Quarterly Brief` -> `Two-Column Quarterly Brief …` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 1 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `a_reorder` | `Left Column: Engine Notes` -> `seto NenignE :nmulo CtfeL` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 1 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `b_new_chars` | `Left Column: Engine Notes` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 1 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `c_shorter` | `Left Column: Engine Notes` -> `Left Column:` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 1 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `d_longer` | `Left Column: Engine Notes` -> `Left Column: Engine Notes L…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 2 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `a_reorder` | `Right Column: Layout Checks` -> `skceh CtuoyaL :nmulo CthgiR` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 2 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `b_new_chars` | `Right Column: Layout Checks` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 2 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `c_shorter` | `Right Column: Layout Checks` -> `Right Column:` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 2 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `d_longer` | `Right Column: Layout Checks` -> `Right Column: Layout Checks…` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["t", "C"] |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 3 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `The left column occupies th…` -> `eht fofl ahnret sewehtse ip…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 3 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `The left column occupies th…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 3 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `The left column occupies th…` -> `The left column occupies` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 3 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `The left column occupies th…` -> `The left column occupies th…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 4 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `The right column sits clean…` -> `nmu loctf elehte dise bylna…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 4 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `The right column sits clean…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 4 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `The right column sits clean…` -> `The right column sits clea` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 4 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `The right column sits clean…` -> `The right column sits clean…` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["h", "e", "r", "i", "g", "h", "t"] |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 5 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `page with independent bound…` -> `.sex obgn idnuobtnedn epedn…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 5 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `page with independent bound…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 5 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `page with independent bound…` -> `page with independ` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 5 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `page with independent bound…` -> `page with independent bound…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 6 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `separated by a 22pt gutter.` -> `.rettugtp 22 a ybde tarapes` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 6 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `separated by a 22pt gutter.` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 6 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `separated by a 22pt gutter.` -> `separated by` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 6 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `separated by a 22pt gutter.` -> `separated by a 22pt gutter.…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 7 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `Editing a span in this colu…` -> `brutsid r even ts umnm uloc…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 7 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `Editing a span in this colu…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 7 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `Editing a span in this colu…` -> `Editing a span in this c` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 7 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `Editing a span in this colu…` -> `Editing a span in this colu…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 8 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `Both columns share font res…` -> `gnip eekelih wsecr uose rtn…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 8 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `Both columns share font res…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 8 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `Both columns share font res…` -> `Both columns share font` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 8 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `Both columns share font res…` -> `Both columns share font res…` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["t", "h", "c", "o", "l", "u"] |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 9 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `text sitting at the same Y …` -> `thgi rehtnie ta nid rooc Y …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 9 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `text sitting at the same Y …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 9 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `text sitting at the same Y …` -> `text sitting at the same` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 9 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `text sitting at the same Y …` -> `text sitting at the same Y …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 10 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `separate baseline origins i…` -> `.maertsF DPehtnis nigiroe n…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 10 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `separate baseline origins i…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 10 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `separate baseline origins i…` -> `separate baseline orig` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 10 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `separate baseline origins i…` -> `separate baseline origins i…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 11 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `column.` -> `.nmuloc` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 11 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `column.` -> `QZXJK—’` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 11 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `column.` -> `mn.` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 11 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `column.` -> `column. col` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 12 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `a_reorder` | `span_right = (x: 310pt, wid…` -> `)tp042:htd i w,t p013:x (=t…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 12 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `b_new_chars` | `span_right = (x: 310pt, wid…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 12 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `c_shorter` | `span_right = (x: 310pt, wid…` -> `span_right = (x: 3` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 12 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `d_longer` | `span_right = (x: 310pt, wid…` -> `span_right = (x: 310pt, wid…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 13 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `a_reorder` | `span_left = (x: 48pt, width…` -> `)tp042:ht d iw, tp84: x(=tf…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 13 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `b_new_chars` | `span_left = (x: 48pt, width…` -> `QZXJKWV79—’€` | pres=True, resub=True, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 144 pixels changed outside edited span union bbox |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 13 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `c_shorter` | `span_left = (x: 48pt, width…` -> `span_left = (x: 4` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 13 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `d_longer` | `span_left = (x: 48pt, width…` -> `span_left = (x: 48pt, width…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 14 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 7.0pt) | `a_reorder` | `7pt footer note: Verify ind…` -> `.re ttugeh tssor cadeel bla…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 14 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 7.0pt) | `b_new_chars` | `7pt footer note: Verify ind…` -> `QZXJKW89?—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 14 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 7.0pt) | `c_shorter` | `7pt footer note: Verify ind…` -> `7pt footer note: Verify ind…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 14 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 7.0pt) | `d_longer` | `7pt footer note: Verify ind…` -> `7pt footer note: Verify ind…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 0 | /F4 AAAAAA+Georgia-Bold (Type0Cid, 30.0pt) | `a_reorder` | `WAFFLE OFFICE PROFILE` -> `ELIFOR PECIFF OELFFAW` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 0 | /F4 AAAAAA+Georgia-Bold (Type0Cid, 30.0pt) | `b_new_chars` | `WAFFLE OFFICE PROFILE` -> `QZXJKV789—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 0 | /F4 AAAAAA+Georgia-Bold (Type0Cid, 30.0pt) | `c_shorter` | `WAFFLE OFFICE PROFILE` -> `WAFFLE OFF` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 0 | /F4 AAAAAA+Georgia-Bold (Type0Cid, 30.0pt) | `d_longer` | `WAFFLE OFFICE PROFILE` -> `WAFFLE OFFICE PROFILE WAFFL` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["F", "L"] |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 1 | /F5 BAAAAA+Georgia (Type0Cid, 14.0pt) | `a_reorder` | `Official profile: five effi…` -> `.gniretl ifelifen ilff otne…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 1 | /F5 BAAAAA+Georgia (Type0Cid, 14.0pt) | `b_new_chars` | `Official profile: five effi…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 1 | /F5 BAAAAA+Georgia (Type0Cid, 14.0pt) | `c_shorter` | `Official profile: five effi…` -> `Official profile: five effi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 1 | /F5 BAAAAA+Georgia (Type0Cid, 14.0pt) | `d_longer` | `Official profile: five effi…` -> `Official profile: five effi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 2 | /F6 CAAAAA+Georgia-Italic (Type0Cid, 14.0… | `a_reorder` | `Italic ligatures:` -> `:serut agilcilatI` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 2 | /F6 CAAAAA+Georgia-Italic (Type0Cid, 14.0… | `b_new_chars` | `Italic ligatures:` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 20 pixels changed outside edited span union bbox |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 2 | /F6 CAAAAA+Georgia-Italic (Type0Cid, 14.0… | `c_shorter` | `Italic ligatures:` -> `Italic l` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 2 | /F6 CAAAAA+Georgia-Italic (Type0Cid, 14.0… | `d_longer` | `Italic ligatures:` -> `Italic ligatures: Ital` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 3 | /F5 BAAAAA+Georgia (Type0Cid, 14.0pt) | `a_reorder` | ` baffled staff filled fluff…` -> ` .ylssel walfs redlof yfful…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 3 | /F5 BAAAAA+Georgia (Type0Cid, 14.0pt) | `b_new_chars` | ` baffled staff filled fluff…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 3 | /F5 BAAAAA+Georgia (Type0Cid, 14.0pt) | `c_shorter` | ` baffled staff filled fluff…` -> `baffled staff filled fl` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 3 | /F5 BAAAAA+Georgia (Type0Cid, 14.0pt) | `d_longer` | ` baffled staff filled fluff…` -> ` baffled staff filled fluff…` | pres=True, resub=False, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 72 pixels changed outside edited span union bbox |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 4 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `a_reorder` | `Kerned pairs: AVATAR To-Do …` -> `TSAVYA WAYHPA RGOPYT evaeW …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 4 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `b_new_chars` | `Kerned pairs: AVATAR To-Do …` -> `QZXJ789?&—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 4 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `c_shorter` | `Kerned pairs: AVATAR To-Do …` -> `Kerned pairs: AVATAR To-Do` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 4 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `d_longer` | `Kerned pairs: AVATAR To-Do …` -> `Kerned pairs: AVATAR To-Do …` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["e", "d", "p", "a"] |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 5 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `a_reorder` | `YARD.` -> `.DRAY` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 5 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `b_new_chars` | `YARD.` -> `QZXJ—` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 5 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `c_shorter` | `YARD.` -> `YAR` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 5 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `d_longer` | `YARD.` -> `YARD. YAR` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 6 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0p… | `a_reorder` | `TRACKED SECTION SUBTITLE WI…` -> `GNICAPS ARTXEHT IWELTITB US…` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 6 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0p… | `b_new_chars` | `TRACKED SECTION SUBTITLE WI…` -> `QZJV789?&—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 6 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0p… | `c_shorter` | `TRACKED SECTION SUBTITLE WI…` -> `TRACKED SECTION SUBTI` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 6 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0p… | `d_longer` | `TRACKED SECTION SUBTITLE WI…` -> `TRACKED SECTION SUBTITLE WI…` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 7 | /F9 FAAAAA+Georgia (Type0Cid, 7.0pt) | `a_reorder` | `7pt micro caption: Tests fi…` -> `.st nemts ujdagnic apsJT dn…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 7 | /F9 FAAAAA+Georgia (Type0Cid, 7.0pt) | `b_new_chars` | `7pt micro caption: Tests fi…` -> `QZXKWV89?—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 7 | /F9 FAAAAA+Georgia (Type0Cid, 7.0pt) | `c_shorter` | `7pt micro caption: Tests fi…` -> `7pt micro caption: Tests fi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 7 | /F9 FAAAAA+Georgia (Type0Cid, 7.0pt) | `d_longer` | `7pt micro caption: Tests fi…` -> `7pt micro caption: Tests fi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 0 | /G1 AAAAAB+font0000000030d011ef (Type0Cid… | `a_reorder` | `INVOICE #FOL-2026-014` -> `410-620 2-LOF#ECIOVNI` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 0 | /G1 AAAAAB+font0000000030d011ef (Type0Cid… | `b_new_chars` | `INVOICE #FOL-2026-014` -> `QZXJKW789—’€` | pres=False, resub=False, sub=12 (Helvet… | FAIL | FAIL | PASS | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: font resource chan… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 0 | /G1 AAAAAB+font0000000030d011ef (Type0Cid… | `c_shorter` | `INVOICE #FOL-2026-014` -> `INVOICE #F` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 0 | /G1 AAAAAB+font0000000030d011ef (Type0Cid… | `d_longer` | `INVOICE #FOL-2026-014` -> `INVOICE #FOL-2026-014 INVOI` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 1 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `a_reorder` | `STATUS: DUE NET 15` -> `51TENEU D:S UTA TS` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 1 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `b_new_chars` | `STATUS: DUE NET 15` -> `QZXJKWV78—’€` | pres=False, resub=False, sub=12 (Helvet… | FAIL | FAIL | PASS | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: font resource chan… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 1 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `c_shorter` | `STATUS: DUE NET 15` -> `STATUS: D` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 1 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `d_longer` | `STATUS: DUE NET 15` -> `STATUS: DUE NET 15 STAT` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 2 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `a_reorder` | `CLIENT NAME` -> `EMANTN EILC` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 2 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `b_new_chars` | `CLIENT NAME` -> `QZXJKWV7—’€` | pres=False, resub=False, sub=11 (Helvet… | PASS | PASS | PASS | FAIL | **FAIL** | D: font resource changed from /G3 to /HR0 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 2 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `c_shorter` | `CLIENT NAME` -> `CLIEN` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 2 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `d_longer` | `CLIENT NAME` -> `CLIENT NAME CLI` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 3 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `a_reorder` | `PURCHASE ORDER / REFERENCE` -> `ECNEREFE R/RED R OESAHCRUP` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 3 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `b_new_chars` | `PURCHASE ORDER / REFERENCE` -> `QZXJKWV78—’€` | pres=False, resub=False, sub=12 (Helvet… | PASS | PASS | PASS | FAIL | **FAIL** | D: font resource changed from /G3 to /HR0 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 3 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `c_shorter` | `PURCHASE ORDER / REFERENCE` -> `PURCHASE ORDE` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 3 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `d_longer` | `PURCHASE ORDER / REFERENCE` -> `PURCHASE ORDER / REFERENCE …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 4 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `a_reorder` | `Qty` -> `ytQ` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 4 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `b_new_chars` | `Qty` -> `ZXJ—` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 4 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `c_shorter` | `Qty` -> `Qt` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 4 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `d_longer` | `Qty` -> `Qty Qty` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 5 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `a_reorder` | `Unit Price` -> `ecir PtinU` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 5 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `b_new_chars` | `Unit Price` -> `QZXJKWV—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 5 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `c_shorter` | `Unit Price` -> `Unit` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 5 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `d_longer` | `Unit Price` -> `Unit Price Uni` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 6 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `a_reorder` | `Amount` -> `tnuomA` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 6 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `b_new_chars` | `Amount` -> `QZXJ—’` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 6 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `c_shorter` | `Amount` -> `Amo` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 6 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `d_longer` | `Amount` -> `Amount Amo` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 7 | /G5 AAAAAF+font0000000030d011ef (Type0Cid… | `a_reorder` | `Item Description` -> `noit pircseDmetI` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 7 | /G5 AAAAAF+font0000000030d011ef (Type0Cid… | `b_new_chars` | `Item Description` -> `QZXJKWV78—’€` | pres=False, resub=False, sub=12 (Helvet… | FAIL | FAIL | PASS | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: font resource chan… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 7 | /G5 AAAAAF+font0000000030d011ef (Type0Cid… | `c_shorter` | `Item Description` -> `Item Des` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 7 | /G5 AAAAAF+font0000000030d011ef (Type0Cid… | `d_longer` | `Item Description` -> `Item Description Item` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 8 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `4` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 8 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `4` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (4 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 8 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `4` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 8 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `4` -> `4 444` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: font resource changed from /G1 to /G7 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 9 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$150.00` -> `00.051$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 9 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$150.00` -> `QZXJK—’` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not add the missing glyphs "QZXJK—’" to font AAAAAH+CourierNewPSMT |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 9 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$150.00` -> `$15` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 9 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$150.00` -> `$150.00 $15` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 10 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$600.00` -> `00.006$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 10 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$600.00` -> `QZXJK—’` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not add the missing glyphs "QZXJK—’" to font AAAAAH+CourierNewPSMT |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 10 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$600.00` -> `$60` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 10 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$600.00` -> `$600.00 $60` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 11 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `a_reorder` | `PDF Font Engine Audit` -> `tid uAen ignEtn oFFDP` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 11 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `b_new_chars` | `PDF Font Engine Audit` -> `QZXJKWV78—’€` | pres=False, resub=False, sub=12 (Helvet… | PASS | PASS | PASS | FAIL | **FAIL** | D: font resource changed from /G4 to /HR0 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 11 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `c_shorter` | `PDF Font Engine Audit` -> `PDF Font E` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 11 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `d_longer` | `PDF Font Engine Audit` -> `PDF Font Engine Audit PDFFo` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 12 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `1` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 12 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `1` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (7 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 12 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `1` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 12 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `1` -> `1 111` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: font resource changed from /G1 to /G7 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 13 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$450.00` -> `00.054$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 13 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$450.00` -> `QZXJK—’` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 13 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$450.00` -> `54$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 13 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$450.00` -> `$450.00 $45` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 14 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$450.00` -> `00.054$` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 14 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$450.00` -> `QZXJK—’` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 14 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$450.00` -> `54$` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: after page text differs from expected replacement; B: 170 pixels changed outside edited span union bbox |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 14 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$450.00` -> `$450.00 $45` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: after page text differs from expected replacement; B: 263 pixels changed outside edited span union bbox |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 15 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `a_reorder` | `CoreText Re-Subsetter Module` -> `eludoMre ttesbuS-eRtx eTeroC` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 15 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `b_new_chars` | `CoreText Re-Subsetter Module` -> `QZXJKWV78—’€` | pres=False, resub=False, sub=12 (Helvet… | PASS | PASS | PASS | FAIL | **FAIL** | D: font resource changed from /G4 to /HR0 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 15 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `c_shorter` | `CoreText Re-Subsetter Module` -> `CoreText Re-Su` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 15 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `d_longer` | `CoreText Re-Subsetter Module` -> `CoreText Re-Subsetter Modul…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 16 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `2` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 16 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `2` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (5 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 16 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `2` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 16 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `2` -> `2 222` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: font resource changed from /G1 to /G7 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 17 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$125.00` -> `00.521$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 17 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$125.00` -> `QZXJK—’` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not add the missing glyphs "QZXJK—’" to font AAAAAH+CourierNewPSMT |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 17 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$125.00` -> `$12` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 17 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$125.00` -> `$125.00 $12` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 18 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$250.00` -> `00.052$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 18 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$250.00` -> `QZXJK—’` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not add the missing glyphs "QZXJK—’" to font AAAAAH+CourierNewPSMT |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 18 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$250.00` -> `$25` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 18 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$250.00` -> `$250.00 $25` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 19 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `a_reorder` | `QA Regression Fixture Suite` -> `et iuSerutxiF noisser geRAQ` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 19 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `b_new_chars` | `QA Regression Fixture Suite` -> `ZXJKWV789—’€` | pres=False, resub=False, sub=12 (Helvet… | PASS | PASS | PASS | FAIL | **FAIL** | D: font resource changed from /G4 to /HR0 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 19 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `c_shorter` | `QA Regression Fixture Suite` -> `QA Regression` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 19 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `d_longer` | `QA Regression Fixture Suite` -> `QA Regression Fixture Suite…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 20 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `a_reorder` | `Total Due` -> `euDla toT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 20 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `b_new_chars` | `Total Due` -> `QZXJKW—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 20 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `c_shorter` | `Total Due` -> `Tota` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 20 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `d_longer` | `Total Due` -> `Total Due Tot` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 21 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `a_reorder` | `$1,300.00` -> `00.003,1$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 21 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `b_new_chars` | `$1,300.00` -> `QZXJKW—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 21 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `c_shorter` | `$1,300.00` -> `$1,3` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 21 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `d_longer` | `$1,300.00` -> `$1,300.00 $1,` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 22 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `a_reorder` | `AUTHORIZED SIGNATORY & APPR…` -> `SETONLAVOR PPA&YROTA N GISD…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 22 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `b_new_chars` | `AUTHORIZED SIGNATORY & APPR…` -> `QXJKW789?—’€` | pres=False, resub=False, sub=12 (Helvet… | PASS | PASS | PASS | FAIL | **FAIL** | D: font resource changed from /G3 to /HR0 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 22 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `c_shorter` | `AUTHORIZED SIGNATORY & APPR…` -> `AUTHORIZED SIGNATO` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 22 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `d_longer` | `AUTHORIZED SIGNATORY & APPR…` -> `AUTHORIZED SIGNATORY & APPR…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 23 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `a_reorder` | `7pt legal terms: Payment du…` -> `.ti duagn itnuoc carofyp oc…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 23 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `b_new_chars` | `7pt legal terms: Payment du…` -> `QZXJKWV89—’€` | pres=False, resub=False, sub=12 (Helvet… | PASS | PASS | PASS | FAIL | **FAIL** | D: font resource changed from /G3 to /HR0 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 23 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `c_shorter` | `7pt legal terms: Payment du…` -> `7pt legal terms: Payment du…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 23 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `d_longer` | `7pt legal terms: Payment du…` -> `7pt legal terms: Payment du…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 0 | /TT1 AAAAAB+.SFNS-Regular_wdth_opsz22AAA6… | `a_reorder` | `WebKit Technical Summary` -> `yrammu Slacinhce TtiKbeW` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 0 | /TT1 AAAAAB+.SFNS-Regular_wdth_opsz22AAA6… | `b_new_chars` | `WebKit Technical Summary` -> `QZXJV789?—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 0 | /TT1 AAAAAB+.SFNS-Regular_wdth_opsz22AAA6… | `c_shorter` | `WebKit Technical Summary` -> `WebKit Techn` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 0 | /TT1 AAAAAB+.SFNS-Regular_wdth_opsz22AAA6… | `d_longer` | `WebKit Technical Summary` -> `WebKit Technical Summary We…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `a_reorder` | `Safari and WebKit render sy…` -> `ydobfi res edisgn olayhp ar…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `b_new_chars` | `Safari and WebKit render sy…` -> `QZXJV789?—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `c_shorter` | `Safari and WebKit render sy…` -> `Safari and WebKit render sy…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `d_longer` | `Safari and WebKit render sy…` -> `Safari and WebKit render sy…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `a_reorder` | `copy. Official profiles ver…` -> `yfire vselifor plaiciff O.y…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `b_new_chars` | `copy. Official profiles ver…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `c_shorter` | `copy. Official profiles ver…` -> `copy. Official` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `d_longer` | `copy. Official profiles ver…` -> `copy. Official profiles ver…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `a_reorder` | `fluent ligature handling fo…` -> `ekilsd rowrofgn ildnaher ut…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `b_new_chars` | `fluent ligature handling fo…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `c_shorter` | `fluent ligature handling fo…` -> `fluent ligature han` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `d_longer` | `fluent ligature handling fo…` -> `fluent ligature handling fo…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `a_reorder` | `waffle, office, offline, an…` -> `.elffuh sdna,en ilffo,ec if…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `b_new_chars` | `waffle, office, offline, an…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `c_shorter` | `waffle, office, offline, an…` -> `waffle, office, of` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `d_longer` | `waffle, office, offline, an…` -> `waffle, office, offline, an…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 5 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.… | `a_reorder` | `const status = "webkit-ok";…` -> `enilc itsong a idecapsonom/…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 5 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.… | `b_new_chars` | `const status = "webkit-ok";…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 5 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.… | `c_shorter` | `const status = "webkit-ok";…` -> `const status = "webkit-ok";` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 5 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.… | `d_longer` | `const status = "webkit-ok";…` -> `const status = "webkit-ok";…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 6 | /TT4 AAAAAE+.SFNS-Regular_wdth_opsz110000… | `a_reorder` | `7pt WebKit caption: Generat…` -> `.st essala nretxetu ohtiwFD…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 6 | /TT4 AAAAAE+.SFNS-Regular_wdth_opsz110000… | `b_new_chars` | `7pt WebKit caption: Generat…` -> `QZXJ89?&@—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 6 | /TT4 AAAAAE+.SFNS-Regular_wdth_opsz110000… | `c_shorter` | `7pt WebKit caption: Generat…` -> `7pt WebKit caption: Generat…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 6 | /TT4 AAAAAE+.SFNS-Regular_wdth_opsz110000… | `d_longer` | `7pt WebKit caption: Generat…` -> `7pt WebKit caption: Generat…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `a_reorder` | `WebKit Two-Column Dispatch` -> `hctaps iDnmuloC-o wTtiKbeW` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `b_new_chars` | `WebKit Two-Column Dispatch` -> `QZXJV789?—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `c_shorter` | `WebKit Two-Column Dispatch` -> `WebKit Two-Co` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `d_longer` | `WebKit Two-Column Dispatch` -> `WebKit Two-Column Dispatch …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia-Bold (TrueType, 17.3p… | `a_reorder` | `Column One` -> `enOnmu loC` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia-Bold (TrueType, 17.3p… | `b_new_chars` | `Column One` -> `QZXJKWV—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia-Bold (TrueType, 17.3p… | `c_shorter` | `Column One` -> `Column O` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia-Bold (TrueType, 17.3p… | `d_longer` | `Column One` -> `Column One Col` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia-Bold (TrueType, 17.3p… | `a_reorder` | `Column Two` -> `owTnmu loC` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia-Bold (TrueType, 17.3p… | `b_new_chars` | `Column Two` -> `QZXJKWV—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia-Bold (TrueType, 17.3p… | `c_shorter` | `Column Two` -> `Column T` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia-Bold (TrueType, 17.3p… | `d_longer` | `Column Two` -> `Column Two Col` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia-Bold (TrueType, 14.0p… | `a_reorder` | `Bold lead-in:` -> `:ni- daeldloB` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia-Bold (TrueType, 14.0p… | `b_new_chars` | `Bold lead-in:` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia-Bold (TrueType, 14.0p… | `c_shorter` | `Bold lead-in:` -> `Bold l` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia-Bold (TrueType, 14.0p… | `d_longer` | `Bold lead-in:` -> `Bold lead-in: Bol` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 4 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `a_reorder` | ` left column text` -> ` txet nmuloc tfel` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 4 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `b_new_chars` | ` left column text` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 4 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `c_shorter` | ` left column text` -> `left column t` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 4 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `d_longer` | ` left column text` -> ` left column text left` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 5 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `a_reorder` | `Right column content shares…` -> `enile sabser ahstnet nocnmu…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 5 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `b_new_chars` | `Right column content shares…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 5 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `c_shorter` | `Right column content shares…` -> `Right column conte` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 5 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `d_longer` | `Right column content shares…` -> `Right column content shares…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 6 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `a_reorder` | `rendered by Apple WebKit PDF` -> `FDPtiKbe We lppAy bdered ner` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 6 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `b_new_chars` | `rendered by Apple WebKit PDF` -> `QZXJV789?—’€` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 6 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `c_shorter` | `rendered by Apple WebKit PDF` -> `rendered by Ap` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 6 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `d_longer` | `rendered by Apple WebKit PDF` -> `rendered by Apple WebKit PD…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 7 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `a_reorder` | `y-positions with the left c…` -> `.nmuloctfel ehth tiw snoi t…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 7 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `b_new_chars` | `y-positions with the left c…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 7 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `c_shorter` | `y-positions with the left c…` -> `y-positions with` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 7 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `d_longer` | `y-positions with the left c…` -> `y-positions with the left c…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 8 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `a_reorder` | `context.` -> `.txetnoc` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 8 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `b_new_chars` | `context.` -> `QZXJKW—’` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 8 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `c_shorter` | `context.` -> `contex` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 8 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `d_longer` | `context.` -> `context. con` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 9 | /TT3 AAAAAD+Georgia (TrueType, 9.3pt) | `a_reorder` | `7pt column footnote inside …` -> `.nm ulocth giredisn ietont …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 9 | /TT3 AAAAAD+Georgia (TrueType, 9.3pt) | `b_new_chars` | `7pt column footnote inside …` -> `QZXJKWV89—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 9 | /TT3 AAAAAD+Georgia (TrueType, 9.3pt) | `c_shorter` | `7pt column footnote inside …` -> `7pt column footnote` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 9 | /TT3 AAAAAD+Georgia (TrueType, 9.3pt) | `d_longer` | `7pt column footnote inside …` -> `7pt column footnote inside …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 10 | /TT4 AAAAAE+Georgia-Italic (TrueType, 14.… | `a_reorder` | `Italic note:` -> `:etonc ilatI` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 10 | /TT4 AAAAAE+Georgia-Italic (TrueType, 14.… | `b_new_chars` | `Italic note:` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 10 | /TT4 AAAAAE+Georgia-Italic (TrueType, 14.… | `c_shorter` | `Italic note:` -> `Italic` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 10 | /TT4 AAAAAE+Georgia-Italic (TrueType, 14.… | `d_longer` | `Italic note:` -> `Italic note: Ita` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 11 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `a_reorder` | ` distinct horizontal origin` -> ` nigirola tnozirohtc nitsid` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 11 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `b_new_chars` | ` distinct horizontal origin` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 11 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `c_shorter` | ` distinct horizontal origin` -> `distinct hor` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 11 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `d_longer` | ` distinct horizontal origin` -> ` distinct horizontal origin…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 12 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `a_reorder` | `for span hit-testing.` -> `.gn itse t-tihnapsrof` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 12 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `b_new_chars` | `for span hit-testing.` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 12 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `c_shorter` | `for span hit-testing.` -> `for span h` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 12 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `d_longer` | `for span hit-testing.` -> `for span hit-testing. forsp` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 30.0p… | `a_reorder` | `CoreText Kerning & Ligatures` -> `serutagi L&gninr e KtxeTeroC` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 30.0p… | `b_new_chars` | `CoreText Kerning & Ligatures` -> `QZXJWV789—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 30.0p… | `c_shorter` | `CoreText Kerning & Ligatures` -> `CoreText Kerni` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 30.0p… | `d_longer` | `CoreText Kerning & Ligatures` -> `CoreText Kerning & Ligature…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 15.0pt) | `a_reorder` | `Ligature test: office waffl…` -> `.enilffo tneul felffa wecif…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 15.0pt) | `b_new_chars` | `Ligature test: office waffl…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 15.0pt) | `c_shorter` | `Ligature test: office waffl…` -> `Ligature test: office` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 15.0pt) | `d_longer` | `Ligature test: office waffl…` -> `Ligature test: office waffl…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0… | `a_reorder` | `WIDE KERNED SUBTITLE` -> `ELTI TBUSDE NREKEDIW` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0… | `b_new_chars` | `WIDE KERNED SUBTITLE` -> `QZXJV789?—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0… | `c_shorter` | `WIDE KERNED SUBTITLE` -> `WIDE KERNE` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0… | `d_longer` | `WIDE KERNED SUBTITLE` -> `WIDE KERNED SUBTITLE WIDEK` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0… | `a_reorder` | `Tight kerning pair sample: …` -> `.YTeW oTRATAV A:el pmasria …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0… | `b_new_chars` | `Tight kerning pair sample: …` -> `QZXJK789?—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0… | `c_shorter` | `Tight kerning pair sample: …` -> `Tight kerning pair sa` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0… | `d_longer` | `Tight kerning pair sample: …` -> `Tight kerning pair sample: …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 4 | /TT4 AAAAAE+CourierNewPSMT (TrueType, 7.0… | `a_reorder` | `7pt Courier New fine print:…` -> `.se tubirtt atx eTer oCtici…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 4 | /TT4 AAAAAE+CourierNewPSMT (TrueType, 7.0… | `b_new_chars` | `7pt Courier New fine print:…` -> `QZXJKWV89—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 4 | /TT4 AAAAAE+CourierNewPSMT (TrueType, 7.0… | `c_shorter` | `7pt Courier New fine print:…` -> `7pt Courier New fine print:…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 0 | 4 | /TT4 AAAAAE+CourierNewPSMT (TrueType, 7.0… | `d_longer` | `7pt Courier New fine print:…` -> `7pt Courier New fine print:…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `a_reorder` | `Quartz CIDFont & Multilingu…` -> `nemice pSlaugn i litluM&tno…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `b_new_chars` | `Quartz CIDFont & Multilingu…` -> `ZXJKWV789—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `c_shorter` | `Quartz CIDFont & Multilingu…` -> `Quartz CIDFont & Mu` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `d_longer` | `Quartz CIDFont & Multilingu…` -> `Quartz CIDFont & Multilingu…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 1 | /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.… | `a_reorder` | `Japanese CID sample: 東京・京都 …` -> `書文トステ年62 02都 京・京東:el pmasD …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 1 | /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.… | `b_new_chars` | `Japanese CID sample: 東京・京都 …` -> `QZXKWV789—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not save edited text: font parse error: CFF fonts are not supported by subsetter; use the TrueType var… |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 1 | /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.… | `c_shorter` | `Japanese CID sample: 東京・京都 …` -> `Japanese CID sample` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 1 | /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.… | `d_longer` | `Japanese CID sample: 東京・京都 …` -> `Japanese CID sample: 東京・京都 …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 2 | /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13… | `a_reorder` | `Simplified Chinese: 本地原⽣PDF…` -> `试测器辑编FDP⽣原 地本:eseni hCdeifi…` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 2 | /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13… | `b_new_chars` | `Simplified Chinese: 本地原⽣PDF…` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not save edited text: font parse error: font subsetting failed: required table glyf not found |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 2 | /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13… | `c_shorter` | `Simplified Chinese: 本地原⽣PDF…` -> `Simplified Chine` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 2 | /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13… | `d_longer` | `Simplified Chinese: 本地原⽣PDF…` -> `Simplified Chinese: 本地原⽣PDF…` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `a_reorder` | `Service Agreement & Sign-Off` -> `ffO-ngi S&tnemeer g AecivreS` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `b_new_chars` | `Service Agreement & Sign-Off` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `c_shorter` | `Service Agreement & Sign-Off` -> `Service Agreem` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `d_longer` | `Service Agreement & Sign-Off` -> `Service Agreement & Sign-Of…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `a_reorder` | `Complete the form fields be…` -> `.yllacol gni vihc raerof eb…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `b_new_chars` | `Complete the form fields be…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `c_shorter` | `Complete the form fields be…` -> `Complete the form fields bel` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `d_longer` | `Complete the form fields be…` -> `Complete the form fields be…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `a_reorder` | `Representative Name:` -> `:emaNevitatnes erpeR` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `b_new_chars` | `Representative Name:` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `c_shorter` | `Representative Name:` -> `Representa` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `d_longer` | `Representative Name:` -> `Representative Name: Repre` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `a_reorder` | `Contact Email:` -> `:liamEt catnoC` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `b_new_chars` | `Contact Email:` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `c_shorter` | `Contact Email:` -> `Contact` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `d_longer` | `Contact Email:` -> `Contact Email: Con` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 4 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `a_reorder` | `Accept o` -> `otpecc A` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 4 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `b_new_chars` | `Accept o` -> `QZXJKW—’` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 4 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `c_shorter` | `Accept o` -> `Acce` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 4 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `d_longer` | `Accept o` -> `Accept o Acc` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 5 | /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0… | `a_reorder` | `ffl` -> `lff` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: unsupported simple-font character 'l' |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 5 | /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0… | `b_new_chars` | `ffl` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: no PDF glyph name for 'Q' |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 5 | /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0… | `c_shorter` | `ffl` -> `fl` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: unsupported simple-font character 'f' |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 5 | /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0… | `d_longer` | `ffl` -> `ffl ffl` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: no PDF glyph name for ' ' |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 6 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `a_reorder` | `ine processing terms` -> `smr etgnisseco rpeni` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 6 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `b_new_chars` | `ine processing terms` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 6 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `c_shorter` | `ine processing terms` -> `ine proces` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 6 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `d_longer` | `ine processing terms` -> `ine processing terms inepr` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 0 | /TT7 AAAAAH+Georgia-Bold (TrueType, 18.0p… | `a_reorder` | `Appendix A — Rotated Schedu…` -> `)ged09(e l u dehcSde tatoR—…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 0 | /TT7 AAAAAH+Georgia-Bold (TrueType, 18.0p… | `b_new_chars` | `Appendix A — Rotated Schedu…` -> `QZXJKWV78’€–` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 0 | /TT7 AAAAAH+Georgia-Bold (TrueType, 18.0p… | `c_shorter` | `Appendix A — Rotated Schedu…` -> `Appendix A — Rotate` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 0 | /TT7 AAAAAH+Georgia-Bold (TrueType, 18.0p… | `d_longer` | `Appendix A — Rotated Schedu…` -> `Appendix A — Rotated Schedu…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 1 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `a_reorder` | `cation.` -> `.noitac` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 1 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `b_new_chars` | `cation.` -> `QZXJK—’` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 1 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `c_shorter` | `cation.` -> `cat` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 1 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `d_longer` | `cation.` -> `cation. cat` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 2 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `a_reorder` | `fi` -> `if` | pres=True, resub=True, sub=0 | FAIL | PASS | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; C: missing ink for characters: ["f"]; D: could not find old text … |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 2 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `b_new_chars` | `fi` -> `QZX—` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 2 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `c_shorter` | `fi` -> `f` | pres=True, resub=True, sub=0 | FAIL | PASS | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; C: missing ink for characters: ["f"]; D: could not find old text … |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 2 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `d_longer` | `fi` -> `fi fif` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: 13 pixels changed outside edited span union bbox; C: missing i… |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 3 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `a_reorder` | `Milestone 1: Parser and dec…` -> `irevredoc ed dnares raP :1e…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 3 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `b_new_chars` | `Milestone 1: Parser and dec…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 3 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `c_shorter` | `Milestone 1: Parser and dec…` -> `Milestone 1: Parse` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 3 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `d_longer` | `Milestone 1: Parser and dec…` -> `Milestone 1: Parser and dec…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 0 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `Folio Plain-Text Memorandum…` -> `isuSO camnoyllac olderaperP…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 0 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `Folio Plain-Text Memorandum…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 0 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `Folio Plain-Text Memorandum…` -> `Folio Plain-Text Memorandum…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 0 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `Folio Plain-Text Memorandum…` -> `Folio Plain-Text Memorandum…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 1 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `ng textutil -convert txt pi…` -> `de ddebmE:1 eniL.)fd pot tx…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 1 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `ng textutil -convert txt pi…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 1 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `ng textutil -convert txt pi…` -> `ng textutil -convert txt pi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 1 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `ng textutil -convert txt pi…` -> `ng textutil -convert txt pi…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 2 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | ` subset Monaco text produce…` -> ` erehen ilynag niti dE:2eni…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 2 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | ` subset Monaco text produce…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 2 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | ` subset Monaco text produce…` -> `subset Monaco text produced…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 2 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | ` subset Monaco text produce…` -> ` subset Monaco text produce…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 3 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `should preserve the Monaco …` -> `.mudna romemfod nE: 3eniL. …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 3 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `should preserve the Monaco …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 3 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `should preserve the Monaco …` -> `should preserve the Monaco …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 3 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `should preserve the Monaco …` -> `should preserve the Monaco …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `a_reorder` | `AppKit Print Operation Repo…` -> `tropeR noita repOtnirP tiKp…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `b_new_chars` | `AppKit Print Operation Repo…` -> `QZXJWV789—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `c_shorter` | `AppKit Print Operation Repo…` -> `AppKit Print O` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `d_longer` | `AppKit Print Operation Repo…` -> `AppKit Print Operation Repo…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `a_reorder` | `This document was rendered …` -> `,noi tarepOfd p.n oitarepO …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `b_new_chars` | `This document was rendered …` -> `QZXJKW789—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `c_shorter` | `This document was rendered …` -> `This document was rendered …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `d_longer` | `This document was rendered …` -> `This document was rendered …` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `a_reorder` | `matching macOS Print-to-PDF…` -> `.tuptuoF DP-ot -tnirPSOcamg…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `b_new_chars` | `matching macOS Print-to-PDF…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `c_shorter` | `matching macOS Print-to-PDF…` -> `matching macOS Pr` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `d_longer` | `matching macOS Print-to-PDF…` -> `matching macOS Print-to-PDF…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 3 | /TT3 AAAAAD+Georgia-Italic (TrueType, 12.… | `a_reorder` | `Italic Georgia clause for s…` -> `.stset noitavr eserpe lyt s…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 3 | /TT3 AAAAAD+Georgia-Italic (TrueType, 12.… | `b_new_chars` | `Italic Georgia clause for s…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 3 | /TT3 AAAAAD+Georgia-Italic (TrueType, 12.… | `c_shorter` | `Italic Georgia clause for s…` -> `Italic Georgia clause for` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 3 | /TT3 AAAAAD+Georgia-Italic (TrueType, 12.… | `d_longer` | `Italic Georgia clause for s…` -> `Italic Georgia clause for s…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 4 | /TT4 AAAAAE+CourierNewPSMT (TrueType, 10.… | `a_reorder` | `courier_check = true; // 10…` -> `ecapsonomderu o loctp 01 //…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 4 | /TT4 AAAAAE+CourierNewPSMT (TrueType, 10.… | `b_new_chars` | `courier_check = true; // 10…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 4 | /TT4 AAAAAE+CourierNewPSMT (TrueType, 10.… | `c_shorter` | `courier_check = true; // 10…` -> `courier_check = true; //` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 4 | /TT4 AAAAAE+CourierNewPSMT (TrueType, 10.… | `d_longer` | `courier_check = true; // 10…` -> `courier_check = true; // 10…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 5 | /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0p… | `a_reorder` | `7pt fine print generated vi…` -> `.no itar epOtn irPSNtiKp pA…` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 5 | /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0p… | `b_new_chars` | `7pt fine print generated vi…` -> `QZXJWV89?—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 5 | /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0p… | `c_shorter` | `7pt fine print generated vi…` -> `7pt fine print generated v` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 5 | /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0p… | `d_longer` | `7pt fine print generated vi…` -> `7pt fine print generated vi…` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 0 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 24.0pt) | `a_reorder` | `STATEMENT #INV-904` -> `409-VNI#T NEMETATS` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 0 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 24.0pt) | `b_new_chars` | `STATEMENT #INV-904` -> `QZXJKW78?—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: after page text differs from expected replacement; B: 5285 pixels changed outside edited span union bbox |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 0 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 24.0pt) | `c_shorter` | `STATEMENT #INV-904` -> `STATEMENT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 0 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 24.0pt) | `d_longer` | `STATEMENT #INV-904` -> `STATEMENT #INV-904 STAT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 1 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `a_reorder` | `Client: Cascade Typography …` -> `sbaLyhp argopyT edacsaC:tn …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 1 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `b_new_chars` | `Client: Cascade Typography …` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not add the missing glyphs "QZXWV8’€" to font QRSTUV+Georgia |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 1 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `c_shorter` | `Client: Cascade Typography …` -> `Client: Cascade` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 1 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `d_longer` | `Client: Cascade Typography …` -> `Client: Cascade Typography …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 2 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `a_reorder` | `Line Item A — Subset Font E…` -> `gnir eeni g n EtnoFt esbu S…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 2 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `b_new_chars` | `Line Item A — Subset Font E…` -> `QZXJKWV78’€–` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not add the missing glyphs "QZXWV8’€–" to font QRSTUV+Georgia |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 2 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `c_shorter` | `Line Item A — Subset Font E…` -> `Line Item A — Subs` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 2 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `d_longer` | `Line Item A — Subset Font E…` -> `Line Item A — Subset Font E…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 3 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `a_reorder` | `$1,200.00` -> `00.002,1$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 3 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `b_new_chars` | `$1,200.00` -> `QZXJKW—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 3 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `c_shorter` | `$1,200.00` -> `$1,2` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 3 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `d_longer` | `$1,200.00` -> `$1,200.00 $1,` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 4 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `a_reorder` | `Line Item B — Kerned PDF Ou…` -> `tupt uOFD P d enreK— Bme tI…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 4 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `b_new_chars` | `Line Item B — Kerned PDF Ou…` -> `QZXJWV789’€–` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not add the missing glyphs "QZXWV89’€–" to font QRSTUV+Georgia |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 4 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `c_shorter` | `Line Item B — Kerned PDF Ou…` -> `Line Item B — K` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 4 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `d_longer` | `Line Item B — Kerned PDF Ou…` -> `Line Item B — Kerned PDF Ou…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 5 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `a_reorder` | `$640.00` -> `00.046$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 5 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `b_new_chars` | `$640.00` -> `QZXJK—’` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 5 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `c_shorter` | `$640.00` -> `$64` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 5 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `d_longer` | `$640.00` -> `$640.00 $64` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 6 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 14.0pt) | `a_reorder` | `TOTAL DUE: $1,840.00` -> `00.04 8,1$ :EUDLATOT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 6 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 14.0pt) | `b_new_chars` | `TOTAL DUE: $1,840.00` -> `QZXJKWV79—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not add the missing glyphs "QZXJKW7—’€" to font KLMNOP+Georgia-Bold |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 6 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 14.0pt) | `c_shorter` | `TOTAL DUE: $1,840.00` -> `TOTAL DUE:` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 6 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 14.0pt) | `d_longer` | `TOTAL DUE: $1,840.00` -> `TOTAL DUE: $1,840.00 TOTAL` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 7 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `a_reorder` | `PAID_PARTIAL` -> `LAITRAP_DIAP` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 7 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `b_new_chars` | `PAID_PARTIAL` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 7 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `c_shorter` | `PAID_PARTIAL` -> `PAID_P` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 7 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `d_longer` | `PAID_PARTIAL` -> `PAID_PARTIAL PAI` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 8 | /F2 QRSTUV+Georgia (Type0Cid, 7.0pt) | `a_reorder` | `7pt note: Generated with 2-…` -> `.gn inrek JTdnaH-yt itne dI…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 8 | /F2 QRSTUV+Georgia (Type0Cid, 7.0pt) | `b_new_chars` | `7pt note: Generated with 2-…` -> `QZXKWV89?—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not add the missing glyphs "QZXWV89?’€" to font QRSTUV+Georgia |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 8 | /F2 QRSTUV+Georgia (Type0Cid, 7.0pt) | `c_shorter` | `7pt note: Generated with 2-…` -> `7pt note: Generated with 2-…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 8 | /F2 QRSTUV+Georgia (Type0Cid, 7.0pt) | `d_longer` | `7pt note: Generated with 2-…` -> `7pt note: Generated with 2-…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |

## Failure Details

### 1. `fixtures/realworld/01-chrome-article.pdf` page 0 span 3 (`d_longer`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: `modifies a single line. Font resources, point sizes, colours, and transformation matrices are`
- **New text**: `modifies a single line. Font resources, point sizes, colours, and transformation matrices are modifies`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["s"]
- **Details**: Check B outside_changed=0/1900854; Check C empty_boxes=['s']; Check D before=F6, after=['F6']

### 2. `fixtures/realworld/01-chrome-article.pdf` page 0 span 5 (`d_longer`)
- **Font**: /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt)
- **Old text**: `Important: Subset fonts missing a new glyph are re-subsetted from macOS`
- **New text**: `Important: Subset fonts missing a new glyph are re-subsetted from macOS Importan`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["a", "n"]
- **Details**: Check B outside_changed=0/1900474; Check C empty_boxes=['a', 'n']; Check D before=F7, after=['F7']

### 3. `fixtures/realworld/01-chrome-article.pdf` page 0 span 6 (`b_new_chars`)
- **Font**: /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt)
- **Old text**: `system fonts.`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: B: 69 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=69/1930722; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 4. `fixtures/realworld/01-chrome-article.pdf` page 0 span 9 (`a_reorder`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` or`
- **New text**: ` ro`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: font resource changed from /F6 to /F5
- **Details**: Check B outside_changed=0/1937334; Check C empty_boxes=[]; Check D before=F6, after=['F5']

### 5. `fixtures/realworld/01-chrome-article.pdf` page 0 span 9 (`b_new_chars`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` or`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 6. `fixtures/realworld/01-chrome-article.pdf` page 0 span 9 (`c_shorter`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` or`
- **New text**: `o`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: font resource changed from /F6 to /F4
- **Details**: Check B outside_changed=0/1731060; Check C empty_boxes=[]; Check D before=F6, after=['F4']

### 7. `fixtures/realworld/01-chrome-article.pdf` page 0 span 9 (`d_longer`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` or`
- **New text**: ` or oro`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: B: 34 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=34/1936308; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 8. `fixtures/realworld/01-chrome-article.pdf` page 0 span 10 (`b_new_chars`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` is decoded via its font`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1929848; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 9. `fixtures/realworld/01-chrome-article.pdf` page 0 span 10 (`c_shorter`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` is decoded via its font`
- **New text**: `is decoded`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1929848; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 10. `fixtures/realworld/01-chrome-article.pdf` page 0 span 10 (`d_longer`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` is decoded via its font`
- **New text**: ` is decoded via its font isdeco`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: B: 47 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=47/1927682; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 11. `fixtures/realworld/01-chrome-article.pdf` page 0 span 11 (`c_shorter`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` CMap or single-`
- **New text**: `CMap or`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1932052; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 12. `fixtures/realworld/01-chrome-article.pdf` page 0 span 12 (`d_longer`)
- **Font**: /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `Tj`
- **New text**: `Tj TjT`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: B: 26 pixels changed outside edited span union bbox; D: new text was split across multiple font resources: ["F9", "F6"]
- **Details**: Check B outside_changed=26/1936384; Check C empty_boxes=[]; Check D before=F9, after=['F9', 'F6']

### 13. `fixtures/realworld/01-chrome-article.pdf` page 0 span 13 (`c_shorter`)
- **Font**: /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `TJ`
- **New text**: `J`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1937486; Check C empty_boxes=[]; Check D before=F9, after=['F9']

### 14. `fixtures/realworld/01-chrome-article.pdf` page 0 span 13 (`d_longer`)
- **Font**: /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `TJ`
- **New text**: `TJ TJT`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: B: 25 pixels changed outside edited span union bbox; D: new text was split across multiple font resources: ["F9", "F6"]
- **Details**: Check B outside_changed=25/1936384; Check C empty_boxes=[]; Check D before=F9, after=['F9', 'F6']

### 15. `fixtures/realworld/01-chrome-article.pdf` page 0 span 14 (`c_shorter`)
- **Font**: /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `/ToUnicode`
- **New text**: `/ToUn`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1933838; Check C empty_boxes=[]; Check D before=F9, after=['F9']

### 16. `fixtures/realworld/01-chrome-article.pdf` page 0 span 14 (`d_longer`)
- **Font**: /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `/ToUnicode`
- **New text**: `/ToUnicode /To`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: B: 16 pixels changed outside edited span union bbox; D: new text was split across multiple font resources: ["F9", "F6"]
- **Details**: Check B outside_changed=16/1932736; Check C empty_boxes=[]; Check D before=F9, after=['F9', 'F6']

### 17. `fixtures/realworld/01-chrome-article.pdf` page 1 span 1 (`d_longer`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: `Multi-page documents must keep unrelated pages byte-identical in extracted text and visual`
- **New text**: `Multi-page documents must keep unrelated pages byte-identical in extracted text and visual Multi-pa`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["p", "a"]
- **Details**: Check B outside_changed=0/1899448; Check C empty_boxes=['p', 'a']; Check D before=F6, after=['F6']

### 18. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 0 (`a_reorder`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 24.0pt)
- **Old text**: `Two-Column Quarterly Brief`
- **New text**: `feirBylret rauQnmulo C-owT`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F4, after=['F4']

### 19. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 0 (`b_new_chars`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 24.0pt)
- **Old text**: `Two-Column Quarterly Brief`
- **New text**: `ZXJKWV789—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F4, after=['F4']

### 20. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 0 (`c_shorter`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 24.0pt)
- **Old text**: `Two-Column Quarterly Brief`
- **New text**: `Two-Column Qu`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F4, after=['F4']

### 21. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 0 (`d_longer`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 24.0pt)
- **Old text**: `Two-Column Quarterly Brief`
- **New text**: `Two-Column Quarterly Brief Two-Co`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F4, after=['F4']

### 22. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 2 (`d_longer`)
- **Font**: /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt)
- **Old text**: `Right Column: Layout Checks`
- **New text**: `Right Column: Layout Checks RightC`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["t", "C"]
- **Details**: Check B outside_changed=0/1915467; Check C empty_boxes=['t', 'C']; Check D before=F5, after=['F5']

### 23. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 3 (`d_longer`)
- **Font**: /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5pt)
- **Old text**: `The left column occupies the western half of the`
- **New text**: `The left column occupies the western half of the Theleftc`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1919811; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 24. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 4 (`d_longer`)
- **Font**: /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5pt)
- **Old text**: `The right column sits cleanly beside the left column`
- **New text**: `The right column sits cleanly beside the left column Theright`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["h", "e", "r", "i", "g", "h", "t"]
- **Details**: Check B outside_changed=0/1918691; Check C empty_boxes=['h', 'e', 'r', 'i', 'g', 'h', 't']; Check D before=F6, after=['F6']

### 25. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 7 (`d_longer`)
- **Font**: /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5pt)
- **Old text**: `Editing a span in this column must never disturb`
- **New text**: `Editing a span in this column must never disturb Editinga`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1919741; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 26. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 8 (`d_longer`)
- **Font**: /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5pt)
- **Old text**: `Both columns share font resources while keeping`
- **New text**: `Both columns share font resources while keeping Bothcolu`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["t", "h", "c", "o", "l", "u"]
- **Details**: Check B outside_changed=0/1919041; Check C empty_boxes=['t', 'h', 'c', 'o', 'l', 'u']; Check D before=F6, after=['F6']

### 27. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 11 (`c_shorter`)
- **Font**: /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5pt)
- **Old text**: `column.`
- **New text**: `mn.`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1935771; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 28. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 13 (`b_new_chars`)
- **Font**: /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0pt)
- **Old text**: `span_left = (x: 48pt, width: 240pt)`
- **New text**: `QZXJKWV79—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: B: 144 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=144/1926726; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 29. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 0 (`d_longer`)
- **Font**: /F4 AAAAAA+Georgia-Bold (Type0Cid, 30.0pt)
- **Old text**: `WAFFLE OFFICE PROFILE`
- **New text**: `WAFFLE OFFICE PROFILE WAFFL`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["F", "L"]
- **Details**: Check B outside_changed=0/1851679; Check C empty_boxes=['F', 'L']; Check D before=F4, after=['F4']

### 30. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /F6 CAAAAA+Georgia-Italic (Type0Cid, 14.0pt)
- **Old text**: `Italic ligatures:`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: B: 20 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=20/1929356; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 31. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 3 (`c_shorter`)
- **Font**: /F5 BAAAAA+Georgia (Type0Cid, 14.0pt)
- **Old text**: ` baffled staff filled fluffy folders flawlessly.`
- **New text**: `baffled staff filled fl`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1915940; Check C empty_boxes=[]; Check D before=F5, after=['F5']

### 32. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 3 (`d_longer`)
- **Font**: /F5 BAAAAA+Georgia (Type0Cid, 14.0pt)
- **Old text**: ` baffled staff filled fluffy folders flawlessly.`
- **New text**: ` baffled staff filled fluffy folders flawlessly. baffleds`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: B: 72 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=72/1912199; Check C empty_boxes=[]; Check D before=F5, after=['F5']

### 33. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 4 (`d_longer`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `Kerned pairs: AVATAR To-Do Weave TYPOGRAPHYAWAY VAST`
- **New text**: `Kerned pairs: AVATAR To-Do Weave TYPOGRAPHYAWAY VAST Kernedpa`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["e", "d", "p", "a"]
- **Details**: Check B outside_changed=0/1886448; Check C empty_boxes=['e', 'd', 'p', 'a']; Check D before=F7, after=['F7']

### 34. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 6 (`a_reorder`)
- **Font**: /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0pt)
- **Old text**: `TRACKED SECTION SUBTITLE WITH EXTRA SPACING`
- **New text**: `GNICAPS ARTXEHT IWELTITB USNO ITCES DEKCART`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 35. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 6 (`b_new_chars`)
- **Font**: /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0pt)
- **Old text**: `TRACKED SECTION SUBTITLE WITH EXTRA SPACING`
- **New text**: `QZJV789?&—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 36. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 6 (`c_shorter`)
- **Font**: /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0pt)
- **Old text**: `TRACKED SECTION SUBTITLE WITH EXTRA SPACING`
- **New text**: `TRACKED SECTION SUBTI`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 37. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 6 (`d_longer`)
- **Font**: /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0pt)
- **Old text**: `TRACKED SECTION SUBTITLE WITH EXTRA SPACING`
- **New text**: `TRACKED SECTION SUBTITLE WITH EXTRA SPACING TRACKEDS`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 38. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 0 (`a_reorder`)
- **Font**: /G1 AAAAAB+font0000000030d011ef (Type0Cid, 24.0pt)
- **Old text**: `INVOICE #FOL-2026-014`
- **New text**: `410-620 2-LOF#ECIOVNI`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G1, after=['G1']

### 39. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 0 (`b_new_chars`)
- **Font**: /G1 AAAAAB+font0000000030d011ef (Type0Cid, 24.0pt)
- **Old text**: `INVOICE #FOL-2026-014`
- **New text**: `QZXJKW789—’€`
- **Outcome**: pres=False, resub=False, sub=12 (Helvetica Neue)
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: font resource changed from /G1 to /HR0
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G1, after=['HR0']

### 40. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 0 (`c_shorter`)
- **Font**: /G1 AAAAAB+font0000000030d011ef (Type0Cid, 24.0pt)
- **Old text**: `INVOICE #FOL-2026-014`
- **New text**: `INVOICE #F`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G1, after=['G1']

### 41. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 0 (`d_longer`)
- **Font**: /G1 AAAAAB+font0000000030d011ef (Type0Cid, 24.0pt)
- **Old text**: `INVOICE #FOL-2026-014`
- **New text**: `INVOICE #FOL-2026-014 INVOI`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G1, after=['G1']

### 42. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 1 (`a_reorder`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `STATUS: DUE NET 15`
- **New text**: `51TENEU D:S UTA TS`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G2, after=['G2']

### 43. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 1 (`b_new_chars`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `STATUS: DUE NET 15`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=False, resub=False, sub=12 (Helvetica Neue)
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: font resource changed from /G2 to /HR0
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G2, after=['HR0']

### 44. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 1 (`c_shorter`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `STATUS: DUE NET 15`
- **New text**: `STATUS: D`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G2, after=['G2']

### 45. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 1 (`d_longer`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `STATUS: DUE NET 15`
- **New text**: `STATUS: DUE NET 15 STAT`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G2, after=['G2']

### 46. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `CLIENT NAME`
- **New text**: `QZXJKWV7—’€`
- **Outcome**: pres=False, resub=False, sub=11 (Helvetica Neue)
- **Reason**: D: font resource changed from /G3 to /HR0
- **Details**: Check B outside_changed=0/1935819; Check C empty_boxes=[]; Check D before=G3, after=['HR0']

### 47. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 3 (`b_new_chars`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `PURCHASE ORDER / REFERENCE`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=False, resub=False, sub=12 (Helvetica Neue)
- **Reason**: D: font resource changed from /G3 to /HR0
- **Details**: Check B outside_changed=0/1932525; Check C empty_boxes=[]; Check D before=G3, after=['HR0']

### 48. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 7 (`a_reorder`)
- **Font**: /G5 AAAAAF+font0000000030d011ef (Type0Cid, 9.0pt)
- **Old text**: `Item Description`
- **New text**: `noit pircseDmetI`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G5, after=['G5']

### 49. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 7 (`b_new_chars`)
- **Font**: /G5 AAAAAF+font0000000030d011ef (Type0Cid, 9.0pt)
- **Old text**: `Item Description`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=False, resub=False, sub=12 (Helvetica Neue)
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: font resource changed from /G5 to /HR0
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G5, after=['HR0']

### 50. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 7 (`c_shorter`)
- **Font**: /G5 AAAAAF+font0000000030d011ef (Type0Cid, 9.0pt)
- **Old text**: `Item Description`
- **New text**: `Item Des`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G5, after=['G5']

### 51. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 7 (`d_longer`)
- **Font**: /G5 AAAAAF+font0000000030d011ef (Type0Cid, 9.0pt)
- **Old text**: `Item Description`
- **New text**: `Item Description Item`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=G5, after=['G5']

### 52. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 8 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `4`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (4 identical occurrences)

### 53. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 8 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `4`
- **New text**: `4 444`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: font resource changed from /G1 to /G7
- **Details**: Check B outside_changed=0/1917120; Check C empty_boxes=[]; Check D before=G1, after=['G7']

### 54. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 9 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$150.00`
- **New text**: `QZXJK—’`
- **Outcome**: edit_err
- **Reason**: edit_span: could not add the missing glyphs "QZXJK—’" to font AAAAAH+CourierNewPSMT

### 55. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 10 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$600.00`
- **New text**: `QZXJK—’`
- **Outcome**: edit_err
- **Reason**: edit_span: could not add the missing glyphs "QZXJK—’" to font AAAAAH+CourierNewPSMT

### 56. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 11 (`b_new_chars`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `PDF Font Engine Audit`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=False, resub=False, sub=12 (Helvetica Neue)
- **Reason**: D: font resource changed from /G4 to /HR0
- **Details**: Check B outside_changed=0/1931540; Check C empty_boxes=[]; Check D before=G4, after=['HR0']

### 57. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 12 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `1`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (7 identical occurrences)

### 58. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 12 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `1`
- **New text**: `1 111`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: font resource changed from /G1 to /G7
- **Details**: Check B outside_changed=0/1895637; Check C empty_boxes=[]; Check D before=G1, after=['G7']

### 59. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 13 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `QZXJK—’`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 60. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 14 (`a_reorder`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `00.054$`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1926951; Check C empty_boxes=[]; Check D before=G7, after=['G7']

### 61. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 14 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `QZXJK—’`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 62. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 14 (`c_shorter`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `54$`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: 170 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=170/1928631; Check C empty_boxes=[]; Check D before=G7, after=['G7']

### 63. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 14 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `$450.00 $45`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: 263 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=263/1928631; Check C empty_boxes=[]; Check D before=G7, after=['G7']

### 64. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 15 (`b_new_chars`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `CoreText Re-Subsetter Module`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=False, resub=False, sub=12 (Helvetica Neue)
- **Reason**: D: font resource changed from /G4 to /HR0
- **Details**: Check B outside_changed=0/1928736; Check C empty_boxes=[]; Check D before=G4, after=['HR0']

### 65. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 16 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `2`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (5 identical occurrences)

### 66. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 16 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `2`
- **New text**: `2 222`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: font resource changed from /G1 to /G7
- **Details**: Check B outside_changed=0/1823184; Check C empty_boxes=[]; Check D before=G1, after=['G7']

### 67. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 17 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$125.00`
- **New text**: `QZXJK—’`
- **Outcome**: edit_err
- **Reason**: edit_span: could not add the missing glyphs "QZXJK—’" to font AAAAAH+CourierNewPSMT

### 68. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 18 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$250.00`
- **New text**: `QZXJK—’`
- **Outcome**: edit_err
- **Reason**: edit_span: could not add the missing glyphs "QZXJK—’" to font AAAAAH+CourierNewPSMT

### 69. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 19 (`b_new_chars`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `QA Regression Fixture Suite`
- **New text**: `ZXJKWV789—’€`
- **Outcome**: pres=False, resub=False, sub=12 (Helvetica Neue)
- **Reason**: D: font resource changed from /G4 to /HR0
- **Details**: Check B outside_changed=0/1929908; Check C empty_boxes=[]; Check D before=G4, after=['HR0']

### 70. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 22 (`b_new_chars`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `AUTHORIZED SIGNATORY & APPROVAL NOTES`
- **New text**: `QXJKW789?—’€`
- **Outcome**: pres=False, resub=False, sub=12 (Helvetica Neue)
- **Reason**: D: font resource changed from /G3 to /HR0
- **Details**: Check B outside_changed=0/1930149; Check C empty_boxes=[]; Check D before=G3, after=['HR0']

### 71. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 23 (`b_new_chars`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `7pt legal terms: Payment due within 15 days of invoice date. Retain a signed copy for accounting audit.`
- **New text**: `QZXJKWV89—’€`
- **Outcome**: pres=False, resub=False, sub=12 (Helvetica Neue)
- **Reason**: D: font resource changed from /G3 to /HR0
- **Details**: Check B outside_changed=0/1921104; Check C empty_boxes=[]; Check D before=G3, after=['HR0']

### 72. `fixtures/realworld/05-webkit-report.pdf` page 0 span 2 (`c_shorter`)
- **Font**: /TT2 AAAAAC+Georgia (TrueType, 16.0pt)
- **Old text**: `copy. Official profiles verify`
- **New text**: `copy. Official`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1919712; Check C empty_boxes=[]; Check D before=TT2, after=['TT2']

### 73. `fixtures/realworld/06-webkit-two-column.pdf` page 0 span 4 (`b_new_chars`)
- **Font**: /TT3 AAAAAD+Georgia (TrueType, 14.0pt)
- **Old text**: ` left column text`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=6/1929356; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 74. `fixtures/realworld/06-webkit-two-column.pdf` page 0 span 4 (`c_shorter`)
- **Font**: /TT3 AAAAAD+Georgia (TrueType, 14.0pt)
- **Old text**: ` left column text`
- **New text**: `left column t`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1929700; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 75. `fixtures/realworld/06-webkit-two-column.pdf` page 0 span 6 (`b_new_chars`)
- **Font**: /TT3 AAAAAD+Georgia (TrueType, 14.0pt)
- **Old text**: `rendered by Apple WebKit PDF`
- **New text**: `QZXJV789?—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1921616; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 76. `fixtures/realworld/06-webkit-two-column.pdf` page 0 span 6 (`c_shorter`)
- **Font**: /TT3 AAAAAD+Georgia (TrueType, 14.0pt)
- **Old text**: `rendered by Apple WebKit PDF`
- **New text**: `rendered by Ap`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1921616; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 77. `fixtures/realworld/06-webkit-two-column.pdf` page 0 span 11 (`d_longer`)
- **Font**: /TT3 AAAAAD+Georgia (TrueType, 14.0pt)
- **Old text**: ` distinct horizontal origin`
- **New text**: ` distinct horizontal origin distin`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1921487; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 78. `fixtures/realworld/06-webkit-two-column.pdf` page 0 span 12 (`b_new_chars`)
- **Font**: /TT3 AAAAAD+Georgia (TrueType, 14.0pt)
- **Old text**: `for span hit-testing.`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1927851; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 79. `fixtures/realworld/07-coretext-kerned-ligatures.pdf` page 0 span 0 (`d_longer`)
- **Font**: /TT1 AAAAAB+Georgia-Bold (TrueType, 30.0pt)
- **Old text**: `CoreText Kerning & Ligatures`
- **New text**: `CoreText Kerning & Ligatures CoreTex`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 80. `fixtures/realworld/07-coretext-kerned-ligatures.pdf` page 0 span 2 (`a_reorder`)
- **Font**: /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0pt)
- **Old text**: `WIDE KERNED SUBTITLE`
- **New text**: `ELTI TBUSDE NREKEDIW`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 81. `fixtures/realworld/07-coretext-kerned-ligatures.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0pt)
- **Old text**: `WIDE KERNED SUBTITLE`
- **New text**: `QZXJV789?—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 82. `fixtures/realworld/07-coretext-kerned-ligatures.pdf` page 0 span 2 (`c_shorter`)
- **Font**: /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0pt)
- **Old text**: `WIDE KERNED SUBTITLE`
- **New text**: `WIDE KERNE`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 83. `fixtures/realworld/07-coretext-kerned-ligatures.pdf` page 0 span 2 (`d_longer`)
- **Font**: /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0pt)
- **Old text**: `WIDE KERNED SUBTITLE`
- **New text**: `WIDE KERNED SUBTITLE WIDEK`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 84. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 1 (`a_reorder`)
- **Font**: /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.0pt)
- **Old text**: `Japanese CID sample: 東京・京都 2026年 テスト文書`
- **New text**: `書文トステ年62 02都 京・京東:el pmasD ICese napaJ`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1910619; Check C empty_boxes=[]; Check D before=None, after=[]

### 85. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 1 (`b_new_chars`)
- **Font**: /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.0pt)
- **Old text**: `Japanese CID sample: 東京・京都 2026年 テスト文書`
- **New text**: `QZXKWV789—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: could not save edited text: font parse error: CFF fonts are not supported by subsetter; use the TrueType variant (e.g. NotoSansCJKjp-Regular.ttf) instead

### 86. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 1 (`c_shorter`)
- **Font**: /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.0pt)
- **Old text**: `Japanese CID sample: 東京・京都 2026年 テスト文書`
- **New text**: `Japanese CID sample`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1910697; Check C empty_boxes=[]; Check D before=None, after=[]

### 87. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 1 (`d_longer`)
- **Font**: /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.0pt)
- **Old text**: `Japanese CID sample: 東京・京都 2026年 テスト文書`
- **New text**: `Japanese CID sample: 東京・京都 2026年 テスト文書 Japanese`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1905198; Check C empty_boxes=[]; Check D before=None, after=[]

### 88. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 2 (`a_reorder`)
- **Font**: /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13.0pt)
- **Old text**: `Simplified Chinese: 本地原⽣PDF编辑器测试`
- **New text**: `试测器辑编FDP⽣原 地本:eseni hCdeifilpmiS`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=Ty2, after=['Ty2']

### 89. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13.0pt)
- **Old text**: `Simplified Chinese: 本地原⽣PDF编辑器测试`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: could not save edited text: font parse error: font subsetting failed: required table glyf not found

### 90. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 2 (`c_shorter`)
- **Font**: /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13.0pt)
- **Old text**: `Simplified Chinese: 本地原⽣PDF编辑器测试`
- **New text**: `Simplified Chine`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=Ty2, after=['Ty2']

### 91. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 2 (`d_longer`)
- **Font**: /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13.0pt)
- **Old text**: `Simplified Chinese: 本地原⽣PDF编辑器测试`
- **New text**: `Simplified Chinese: 本地原⽣PDF编辑器测试 Simplifi`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=Ty2, after=['Ty2']

### 92. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 4 (`b_new_chars`)
- **Font**: /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `Accept o`
- **New text**: `QZXJKW—’`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1934172; Check C empty_boxes=[]; Check D before=TT4, after=['TT4']

### 93. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 4 (`c_shorter`)
- **Font**: /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `Accept o`
- **New text**: `Acce`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1935252; Check C empty_boxes=[]; Check D before=TT4, after=['TT4']

### 94. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 4 (`d_longer`)
- **Font**: /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `Accept o`
- **New text**: `Accept o Acc`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1933668; Check C empty_boxes=[]; Check D before=TT4, after=['TT4']

### 95. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 5 (`a_reorder`)
- **Font**: /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `ffl`
- **New text**: `lff`
- **Outcome**: edit_err
- **Reason**: edit_span: unsupported simple-font character 'l'

### 96. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 5 (`b_new_chars`)
- **Font**: /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `ffl`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: no PDF glyph name for 'Q'

### 97. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 5 (`c_shorter`)
- **Font**: /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `ffl`
- **New text**: `fl`
- **Outcome**: edit_err
- **Reason**: edit_span: unsupported simple-font character 'f'

### 98. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 5 (`d_longer`)
- **Font**: /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `ffl`
- **New text**: `ffl ffl`
- **Outcome**: edit_err
- **Reason**: edit_span: no PDF glyph name for ' '

### 99. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 2 (`a_reorder`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `fi`
- **New text**: `if`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; C: missing ink for characters: ["f"]; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1937919; Check C empty_boxes=['f']; Check D before=None, after=['TT8']

### 100. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 2 (`b_new_chars`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `fi`
- **New text**: `QZX—`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1935618; Check C empty_boxes=[]; Check D before=None, after=['TT8']

### 101. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 2 (`c_shorter`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `fi`
- **New text**: `f`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; C: missing ink for characters: ["f"]; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1937919; Check C empty_boxes=['f']; Check D before=None, after=['TT8']

### 102. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 2 (`d_longer`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `fi`
- **New text**: `fi fif`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: 13 pixels changed outside edited span union bbox; C: missing ink for characters: ["f", "f"]; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=13/1937724; Check C empty_boxes=['f', 'f']; Check D before=None, after=['TT8']

### 103. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 3 (`b_new_chars`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `Milestone 1: Parser and decoder veri`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1923021; Check C empty_boxes=[]; Check D before=TT8, after=['TT8']

### 104. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 3 (`c_shorter`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `Milestone 1: Parser and decoder veri`
- **New text**: `Milestone 1: Parse`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1923021; Check C empty_boxes=[]; Check D before=TT8, after=['TT8']

### 105. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 3 (`d_longer`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `Milestone 1: Parser and decoder veri`
- **New text**: `Milestone 1: Parser and decoder veri Mileston`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1919199; Check C empty_boxes=[]; Check D before=TT8, after=['TT8']

### 106. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 0 (`c_shorter`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: `Folio Plain-Text Memorandum (textutil + cupsfilter)Prepared locally on macOS usi`
- **New text**: `Folio Plain-Text Memorandum (textutil +`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1807397; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 107. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 0 (`d_longer`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: `Folio Plain-Text Memorandum (textutil + cupsfilter)Prepared locally on macOS usi`
- **New text**: `Folio Plain-Text Memorandum (textutil + cupsfilter)Prepared locally on macOS usi FolioPla`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 108. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 1 (`d_longer`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: `ng textutil -convert txt piped through cupsfilter (cgtexttopdf).Line 1: Embedded`
- **New text**: `ng textutil -convert txt piped through cupsfilter (cgtexttopdf).Line 1: Embedded ngtextut`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 109. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ` subset Monaco text produced by Apple cgtexttopdf.Line 2: Editing any line here`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1804233; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 110. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 2 (`c_shorter`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ` subset Monaco text produced by Apple cgtexttopdf.Line 2: Editing any line here`
- **New text**: `subset Monaco text produced by Apple c`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1804233; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 111. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 2 (`d_longer`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ` subset Monaco text produced by Apple cgtexttopdf.Line 2: Editing any line here`
- **New text**: ` subset Monaco text produced by Apple cgtexttopdf.Line 2: Editing any line here subsetMo`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 112. `fixtures/realworld/11-appkit-print-op.pdf` page 0 span 1 (`d_longer`)
- **Font**: /TT2 AAAAAC+Georgia (TrueType, 12.0pt)
- **Old text**: `This document was rendered through NSTextView and NSPrintOperation.pdfOperation,`
- **New text**: `This document was rendered through NSTextView and NSPrintOperation.pdfOperation, Thisdocu`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT2, after=['TT2']

### 113. `fixtures/realworld/11-appkit-print-op.pdf` page 0 span 5 (`a_reorder`)
- **Font**: /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0pt)
- **Old text**: `7pt fine print generated via AppKit NSPrintOperation.`
- **New text**: `.no itar epOtn irPSNtiKp pAa ivdeta renegtnirpeniftp7`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1369683; Check C empty_boxes=[]; Check D before=None, after=['TT5']

### 114. `fixtures/realworld/11-appkit-print-op.pdf` page 0 span 5 (`b_new_chars`)
- **Font**: /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0pt)
- **Old text**: `7pt fine print generated via AppKit NSPrintOperation.`
- **New text**: `QZXJWV89?—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1369683; Check C empty_boxes=[]; Check D before=None, after=['TT5']

### 115. `fixtures/realworld/11-appkit-print-op.pdf` page 0 span 5 (`c_shorter`)
- **Font**: /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0pt)
- **Old text**: `7pt fine print generated via AppKit NSPrintOperation.`
- **New text**: `7pt fine print generated v`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1369683; Check C empty_boxes=[]; Check D before=None, after=['TT5']

### 116. `fixtures/realworld/11-appkit-print-op.pdf` page 0 span 5 (`d_longer`)
- **Font**: /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0pt)
- **Old text**: `7pt fine print generated via AppKit NSPrintOperation.`
- **New text**: `7pt fine print generated via AppKit NSPrintOperation. 7ptfinep`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1368414; Check C empty_boxes=[]; Check D before=None, after=['TT5']

### 117. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 0 (`b_new_chars`)
- **Font**: /F1 KLMNOP+Georgia-Bold (Type0Cid, 24.0pt)
- **Old text**: `STATEMENT #INV-904`
- **New text**: `QZXJKW78?—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: 5285 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=5285/1899678; Check C empty_boxes=[]; Check D before=F1, after=['F1']

### 118. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 1 (`b_new_chars`)
- **Font**: /F2 QRSTUV+Georgia (Type0Cid, 12.0pt)
- **Old text**: `Client: Cascade Typography Labs`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: could not add the missing glyphs "QZXWV8’€" to font QRSTUV+Georgia

### 119. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /F2 QRSTUV+Georgia (Type0Cid, 12.0pt)
- **Old text**: `Line Item A — Subset Font Engineering`
- **New text**: `QZXJKWV78’€–`
- **Outcome**: edit_err
- **Reason**: edit_span: could not add the missing glyphs "QZXWV8’€–" to font QRSTUV+Georgia

### 120. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 3 (`d_longer`)
- **Font**: /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0pt)
- **Old text**: `$1,200.00`
- **New text**: `$1,200.00 $1,`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F3, after=['F3']

### 121. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 4 (`b_new_chars`)
- **Font**: /F2 QRSTUV+Georgia (Type0Cid, 12.0pt)
- **Old text**: `Line Item B — Kerned PDF Output`
- **New text**: `QZXJWV789’€–`
- **Outcome**: edit_err
- **Reason**: edit_span: could not add the missing glyphs "QZXWV89’€–" to font QRSTUV+Georgia

### 122. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 5 (`d_longer`)
- **Font**: /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0pt)
- **Old text**: `$640.00`
- **New text**: `$640.00 $64`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F3, after=['F3']

### 123. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 6 (`b_new_chars`)
- **Font**: /F1 KLMNOP+Georgia-Bold (Type0Cid, 14.0pt)
- **Old text**: `TOTAL DUE: $1,840.00`
- **New text**: `QZXJKWV79—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: could not add the missing glyphs "QZXJKW7—’€" to font KLMNOP+Georgia-Bold

### 124. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 7 (`d_longer`)
- **Font**: /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0pt)
- **Old text**: `PAID_PARTIAL`
- **New text**: `PAID_PARTIAL PAI`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F3, after=['F3']

### 125. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 8 (`b_new_chars`)
- **Font**: /F2 QRSTUV+Georgia (Type0Cid, 7.0pt)
- **Old text**: `7pt note: Generated with 2-byte CIDFontType2 Identity-H and TJ kerning.`
- **New text**: `QZXKWV89?—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: could not add the missing glyphs "QZXWV89?’€" to font QRSTUV+Georgia
