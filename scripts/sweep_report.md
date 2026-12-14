# Folio Text-Edit QA Sweep Report

- **Generated**: 2026-12-14 17:43:41
- **PDFs scanned**: 17
- **Total spans**: 221
- **Total cases**: 884 (`PASS`: 379, `FAIL`: 308, `SKIP`: 197)

## Per-PDF Summary

| PDF | Pages | Spans | Pass | Fail | Skip |
|---|---:|---:|---:|---:|---:|
| `fixtures/fonts/multiline-paragraph.pdf` | 1 | 5 | 20 | 0 | 0 |
| `fixtures/fonts/quartz-mixed.pdf` | 1 | 8 | 24 | 8 | 0 |
| `fixtures/fonts/rotated-90.pdf` | 1 | 3 | 12 | 0 | 0 |
| `fixtures/fonts/std14-helvetica.pdf` | 1 | 4 | 10 | 6 | 0 |
| `fixtures/fonts/type0-identity.pdf` | 1 | 4 | 16 | 0 | 0 |
| `fixtures/realworld/01-chrome-article.pdf` | 2 | 21 | 55 | 29 | 0 |
| `fixtures/realworld/02-chrome-two-column.pdf` | 1 | 16 | 49 | 13 | 2 |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 1 | 14 | 29 | 23 | 4 |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 1 | 30 | 0 | 103 | 17 |
| `fixtures/realworld/05-webkit-report.pdf` | 1 | 7 | 23 | 5 | 0 |
| `fixtures/realworld/06-webkit-two-column.pdf` | 1 | 13 | 48 | 4 | 0 |
| `fixtures/realworld/07-coretext-kerned-ligatures.pdf` | 1 | 5 | 15 | 5 | 0 |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 1 | 3 | 0 | 12 | 0 |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 2 | 11 | 22 | 22 | 0 |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 1 | 62 | 7 | 67 | 174 |
| `fixtures/realworld/11-appkit-print-op.pdf` | 1 | 6 | 19 | 5 | 0 |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 1 | 9 | 30 | 6 | 0 |

## Case Breakdown

| Case | Pass | Fail | Skip |
|---|---:|---:|---:|
| `a_reorder` | 109 | 44 | 68 |
| `b_new_chars` | 91 | 130 | 0 |
| `c_shorter` | 96 | 57 | 68 |
| `d_longer` | 83 | 77 | 61 |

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
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 4 | /TT5 AAAAAF+HelveticaNeue-Bold (TrueType,… | `a_reorder` | `Helvetica Neue Bold section…` -> `.lebalnoi tces dloB eueNaci…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 4 | /TT5 AAAAAF+HelveticaNeue-Bold (TrueType,… | `b_new_chars` | `Helvetica Neue Bold section…` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: placeholder text was not unique for font TT5 (0 matches for 12 characters) |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 4 | /TT5 AAAAAF+HelveticaNeue-Bold (TrueType,… | `c_shorter` | `Helvetica Neue Bold section…` -> `Helvetica Neue Bo` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 4 | /TT5 AAAAAF+HelveticaNeue-Bold (TrueType,… | `d_longer` | `Helvetica Neue Bold section…` -> `Helvetica Neue Bold section…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 5 | /TT6 AAAAAG+CourierNewPSMT (TrueType, 12.… | `a_reorder` | `Courier New monospace code …` -> `;24=xte l:e lpmasedoc ecap …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 5 | /TT6 AAAAAG+CourierNewPSMT (TrueType, 12.… | `b_new_chars` | `Courier New monospace code …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 5 | /TT6 AAAAAG+CourierNewPSMT (TrueType, 12.… | `c_shorter` | `Courier New monospace code …` -> `Courier New monospace c` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 5 | /TT6 AAAAAG+CourierNewPSMT (TrueType, 12.… | `d_longer` | `Courier New monospace code …` -> `Courier New monospace code …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 6 | /TT1 AAAAAB+Georgia-Bold (TrueType, 13.0p… | `a_reorder` | `Coloured crimson notice in …` -> `.dloBaig roeGnie citonn os …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 6 | /TT1 AAAAAB+Georgia-Bold (TrueType, 13.0p… | `b_new_chars` | `Coloured crimson notice in …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 6 | /TT1 AAAAAB+Georgia-Bold (TrueType, 13.0p… | `c_shorter` | `Coloured crimson notice in …` -> `Coloured crimson not` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 6 | /TT1 AAAAAB+Georgia-Bold (TrueType, 13.0p… | `d_longer` | `Coloured crimson notice in …` -> `Coloured crimson notice in …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 7 | /TT7 AAAAAH+HelveticaNeue-Italic (TrueTyp… | `a_reorder` | `Coloured teal caption in He…` -> `.eueNaci tevl eHninoi tp ac…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 7 | /TT7 AAAAAH+HelveticaNeue-Italic (TrueTyp… | `b_new_chars` | `Coloured teal caption in He…` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: placeholder text was not unique for font TT7 (0 matches for 12 characters) |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 7 | /TT7 AAAAAH+HelveticaNeue-Italic (TrueTyp… | `c_shorter` | `Coloured teal caption in He…` -> `Coloured teal captio` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/fonts/quartz-mixed.pdf` | 0 | 7 | /TT7 AAAAAH+HelveticaNeue-Italic (TrueTyp… | `d_longer` | `Coloured teal caption in He…` -> `Coloured teal caption in He…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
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
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 0 | /F1 Helvetica (Std14, 20.0pt) | `a_reorder` | `Standard-14 Helvetica Headi…` -> `gnidaeHacit evleH41-d radna…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation) |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 0 | /F1 Helvetica (Std14, 20.0pt) | `b_new_chars` | `Standard-14 Helvetica Headi…` -> `QZXJKWV78—’€` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 0 | /F1 Helvetica (Std14, 20.0pt) | `c_shorter` | `Standard-14 Helvetica Headi…` -> `Standard-14 He` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation) |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 0 | /F1 Helvetica (Std14, 20.0pt) | `d_longer` | `Standard-14 Helvetica Headi…` -> `Standard-14 Helvetica Headi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation) |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 1 | /F1 Helvetica (Std14, 13.0pt) | `a_reorder` | `Plain Helvetica body line w…` -> `.atad tnofdedde bmet uoht i…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 1 | /F1 Helvetica (Std14, 13.0pt) | `b_new_chars` | `Plain Helvetica body line w…` -> `QZXJKWV78—’€` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 1 | /F1 Helvetica (Std14, 13.0pt) | `c_shorter` | `Plain Helvetica body line w…` -> `Plain Helvetica body line` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 1 | /F1 Helvetica (Std14, 13.0pt) | `d_longer` | `Plain Helvetica body line w…` -> `Plain Helvetica body line w…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 2 | /F2 Helvetica-Bold (Std14, 13.0pt) | `a_reorder` | `Helvetica Bold non-embedded…` -> `.gnitsete lyts rofenildedde…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation) |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 2 | /F2 Helvetica-Bold (Std14, 13.0pt) | `b_new_chars` | `Helvetica Bold non-embedded…` -> `QZXJKWV78—’€` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 2 | /F2 Helvetica-Bold (Std14, 13.0pt) | `c_shorter` | `Helvetica Bold non-embedded…` -> `Helvetica Bold non-embedd` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation) |
| `fixtures/fonts/std14-helvetica.pdf` | 0 | 2 | /F2 Helvetica-Bold (Std14, 13.0pt) | `d_longer` | `Helvetica Bold non-embedded…` -> `Helvetica Bold non-embedded…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation) |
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
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `a_reorder` | `Folio\nArchitecture\nOvervi…` -> `weivr\nevOerutcetih\ncrAoil…` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `b_new_chars` | `Folio\nArchitecture\nOvervi…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `c_shorter` | `Folio\nArchitecture\nOvervi…` -> `Folio\nArchite` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `d_longer` | `Folio\nArchitecture\nOvervi…` -> `Folio\nArchitecture\nOvervi…` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not save edited text: char ' ' not found in font 'F4' ToUnicode mapping; font may be subsetted |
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
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 7 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `a_reorder` | `Content\nStream\nPipeline` -> `enilepi\nPmaert\nStnetnoC` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 7 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `b_new_chars` | `Content\nStream\nPipeline` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 7 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `c_shorter` | `Content\nStream\nPipeline` -> `Content\nStr` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 7 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `d_longer` | `Content\nStream\nPipeline` -> `Content\nStream\nPipeline C…` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | preview_edit != edit_span outcome; A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old… |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 8 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | `Each text-showing operator …` -> `sahc usrotarepogn iwohs-tx …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 8 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | `Each text-showing operator …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 8 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | `Each text-showing operator …` -> `Each text-showing` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 8 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | `Each text-showing operator …` -> `Each text-showing operator …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 9 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | ` or` -> ` ro` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 9 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | ` or` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 9 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | ` or` -> `o` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 9 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | ` or` -> ` or oro` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 10 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | ` is decoded via its font` -> ` tn ofstiai vde doc edsi` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 10 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | ` is decoded via its font` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 10 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | ` is decoded via its font` -> `is decoded` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 10 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | ` is decoded via its font` -> ` is decoded via its font is…` | pres=True, resub=False, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 47 pixels changed outside edited span union bbox |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 11 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | ` CMap or single-` -> ` -elg ni sropaMC` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 11 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | ` CMap or single-` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 11 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | ` CMap or single-` -> `CMap or` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 11 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | ` CMap or single-` -> ` CMap or single- CMap` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["a", "p"] |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 12 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `Tj` -> `jT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 12 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `Tj` -> `QZX—` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 12 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `Tj` -> `j` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 12 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `Tj` -> `Tj TjT` | pres=True, resub=True, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 32 pixels changed outside edited span union bbox |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 13 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `TJ` -> `JT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 13 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `TJ` -> `QZX—` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 13 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `TJ` -> `J` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 13 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `TJ` -> `TJ TJT` | pres=True, resub=True, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 30 pixels changed outside edited span union bbox |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 14 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `/ToUnicode` -> `edocinUoT/` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 14 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `/ToUnicode` -> `QZXJKWV—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 14 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `/ToUnicode` -> `/ToUn` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 14 | /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `/ToUnicode` -> `/ToUnicode /To` | pres=True, resub=True, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 20 pixels changed outside edited span union bbox |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 15 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `a_reorder` | `byte encoding table before …` -> `.eni lesabybs napsg nipuor …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 15 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `b_new_chars` | `byte encoding table before …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 15 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `c_shorter` | `byte encoding table before …` -> `byte encoding table before` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 15 | /F6 CAAAAA+Georgia (Type0Cid, 11.5pt) | `d_longer` | `byte encoding table before …` -> `byte encoding table before …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 16 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `a_reorder` | `Page 1 fine print (7pt): In…` -> `.noi t acif irevt nofFDP la…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 16 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `b_new_chars` | `Page 1 fine print (7pt): In…` -> `QZXJKWV89—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 16 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `c_shorter` | `Page 1 fine print (7pt): In…` -> `Page 1 fine print (7pt): In…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 0 | 16 | /F10 GAAAAA+Georgia (Type0Cid, 7.0pt) | `d_longer` | `Page 1 fine print (7pt): In…` -> `Page 1 fine print (7pt): In…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 0 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `a_reorder` | `Second\nPage\nContinuation` -> `noitau\nnitn\noCegaPdnoceS` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 1; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 0 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `b_new_chars` | `Second\nPage\nContinuation` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 1; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 0 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `c_shorter` | `Second\nPage\nContinuation` -> `Second\nPage` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 1; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/01-chrome-article.pdf` | 1 | 0 | /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, … | `d_longer` | `Second\nPage\nContinuation` -> `Second\nPage\nContinuation …` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: old text not found in before.pdf page 1; B: could not locate PDFSelection for old or new text; C: new text selection… |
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
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `a_reorder` | `T` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `b_new_chars` | `T` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (3 identical occurrences) |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `c_shorter` | `T` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 0 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `d_longer` | `T` -> `T TTT` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (3 identical occurrences) |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 1 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `a_reorder` | `wo-Column\nQuarterly\nBrief` -> `feirBylre\ntrauQnmul\noC-ow` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 1 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `b_new_chars` | `wo-Column\nQuarterly\nBrief` -> `ZXJKWV789—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 1 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `c_shorter` | `wo-Column\nQuarterly\nBrief` -> `wo-Column\nQu` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 1 | /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, … | `d_longer` | `wo-Column\nQuarterly\nBrief` -> `wo-Column\nQuarterly\nBrief…` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not save edited text: char ' ' not found in font 'F4' ToUnicode mapping; font may be subsetted |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 2 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `a_reorder` | `Left Column: Engine Notes` -> `seto NenignE :nmulo CtfeL` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 2 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `b_new_chars` | `Left Column: Engine Notes` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 2 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `c_shorter` | `Left Column: Engine Notes` -> `Left Column:` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 2 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `d_longer` | `Left Column: Engine Notes` -> `Left Column: Engine Notes L…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 3 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `a_reorder` | `Right Column: Layout Checks` -> `skceh CtuoyaL :nmulo CthgiR` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 3 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `b_new_chars` | `Right Column: Layout Checks` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 3 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `c_shorter` | `Right Column: Layout Checks` -> `Right Column:` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 3 | /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt) | `d_longer` | `Right Column: Layout Checks` -> `Right Column: Layout Checks…` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["t", "C"] |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 4 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `The left column occupies th…` -> `eht fofl ahnret sewehtse ip…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 4 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `The left column occupies th…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 4 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `The left column occupies th…` -> `The left column occupies` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 4 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `The left column occupies th…` -> `The left column occupies th…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 5 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `The right column sits clean…` -> `nmu loctf elehte dise bylna…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 5 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `The right column sits clean…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 5 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `The right column sits clean…` -> `The right column sits clea` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 5 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `The right column sits clean…` -> `The right column sits clean…` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["h", "e", "r", "i", "g", "h", "t"] |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 6 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `page with independent bound…` -> `.sex obgn idnuobtnedn epedn…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 6 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `page with independent bound…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 6 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `page with independent bound…` -> `page with independ` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 6 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `page with independent bound…` -> `page with independent bound…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 7 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `separated by a 22pt gutter.` -> `.rettugtp 22 a ybde tarapes` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 7 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `separated by a 22pt gutter.` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 7 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `separated by a 22pt gutter.` -> `separated by` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 7 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `separated by a 22pt gutter.` -> `separated by a 22pt gutter.…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 8 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `Editing a span in this colu…` -> `brutsid r even ts umnm uloc…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 8 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `Editing a span in this colu…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 8 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `Editing a span in this colu…` -> `Editing a span in this c` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 8 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `Editing a span in this colu…` -> `Editing a span in this colu…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 9 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `Both columns share font res…` -> `gnip eekelih wsecr uose rtn…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 9 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `Both columns share font res…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 9 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `Both columns share font res…` -> `Both columns share font` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 9 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `Both columns share font res…` -> `Both columns share font res…` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | PASS | **FAIL** | C: missing ink for characters: ["t", "h", "c", "o", "l", "u"] |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 10 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `text sitting at the same Y …` -> `thgi rehtnie ta nid rooc Y …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 10 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `text sitting at the same Y …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 10 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `text sitting at the same Y …` -> `text sitting at the same` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 10 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `text sitting at the same Y …` -> `text sitting at the same Y …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 11 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `separate baseline origins i…` -> `.maertsF DPehtnis nigiroe n…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 11 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `separate baseline origins i…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 11 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `separate baseline origins i…` -> `separate baseline orig` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 11 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `separate baseline origins i…` -> `separate baseline origins i…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 12 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `a_reorder` | `column.` -> `.nmuloc` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 12 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `b_new_chars` | `column.` -> `QZXJK—’` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 12 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `c_shorter` | `column.` -> `mn.` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 12 | /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5p… | `d_longer` | `column.` -> `column. col` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 13 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `a_reorder` | `span_right = (x: 310pt, wid…` -> `)tp042:htd i w,t p013:x (=t…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 13 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `b_new_chars` | `span_right = (x: 310pt, wid…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 13 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `c_shorter` | `span_right = (x: 310pt, wid…` -> `span_right = (x: 3` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 13 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `d_longer` | `span_right = (x: 310pt, wid…` -> `span_right = (x: 310pt, wid…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 14 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `a_reorder` | `span_left = (x: 48pt, width…` -> `)tp042:ht d iw, tp84: x(=tf…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 14 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `b_new_chars` | `span_left = (x: 48pt, width…` -> `QZXJKWV79—’€` | pres=True, resub=True, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 144 pixels changed outside edited span union bbox |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 14 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `c_shorter` | `span_left = (x: 48pt, width…` -> `span_left = (x: 4` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 14 | /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0p… | `d_longer` | `span_left = (x: 48pt, width…` -> `span_left = (x: 48pt, width…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 15 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 7.0pt) | `a_reorder` | `7pt footer note: Verify ind…` -> `.re ttugeh tssor cadeel bla…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 15 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 7.0pt) | `b_new_chars` | `7pt footer note: Verify ind…` -> `QZXJKW89?—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 15 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 7.0pt) | `c_shorter` | `7pt footer note: Verify ind…` -> `7pt footer note: Verify ind…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/02-chrome-two-column.pdf` | 0 | 15 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 7.0pt) | `d_longer` | `7pt footer note: Verify ind…` -> `7pt footer note: Verify ind…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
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
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 3 | /F5 BAAAAA+Georgia (Type0Cid, 14.0pt) | `c_shorter` | ` baffled staff filled fluff…` -> `baffled staff filled fl` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 3 | /F5 BAAAAA+Georgia (Type0Cid, 14.0pt) | `d_longer` | ` baffled staff filled fluff…` -> ` baffled staff filled fluff…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 4 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `a_reorder` | `Kerned pairs: AVA` -> `AVA:sr iapden reK` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 4 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `b_new_chars` | `Kerned pairs: AVA` -> `QZXJW789?—’€` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 4 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `c_shorter` | `Kerned pairs: AVA` -> `Kerned p` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 4 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `d_longer` | `Kerned pairs: AVA` -> `Kerned pairs: AVA Kern` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 5 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `a_reorder` | `T` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 5 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `b_new_chars` | `T` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (12 identical occurrences) |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 5 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `c_shorter` | `T` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 5 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `d_longer` | `T` -> `T TTT` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (12 identical occurrences) |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 6 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `a_reorder` | `AR T` -> `TR A` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 6 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `b_new_chars` | `AR T` -> `QZX—` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 6 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `c_shorter` | `AR T` -> `R T` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 6 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `d_longer` | `AR T` -> `AR T ART` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 7 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `a_reorder` | `o-Do Weave TYPOGRAPHY` -> `YHPA RGOPY TevaeWoD-o` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 7 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `b_new_chars` | `o-Do Weave TYPOGRAPHY` -> `QZXJKV789—’€` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 7 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `c_shorter` | `o-Do Weave TYPOGRAPHY` -> `o-Do Weave` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 7 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `d_longer` | `o-Do Weave TYPOGRAPHY` -> `o-Do Weave TYPOGRAPHY o-DoW` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 8 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `a_reorder` | `AWA` -> `WAA` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 8 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `b_new_chars` | `AWA` -> `QZX—` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 8 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `c_shorter` | `AWA` -> `AW` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 8 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `d_longer` | `AWA` -> `AWA AWA` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 9 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `a_reorder` | `Y VAST` -> `T SAVY` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 9 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `b_new_chars` | `Y VAST` -> `QZXJ—’` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 9 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `c_shorter` | `Y VAST` -> `Y V` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 9 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `d_longer` | `Y VAST` -> `Y VAST YVA` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 10 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `a_reorder` | `Y` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 10 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `b_new_chars` | `Y` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (4 identical occurrences) |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 10 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `c_shorter` | `Y` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 10 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `d_longer` | `Y` -> `Y YYY` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (4 identical occurrences) |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 11 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `a_reorder` | `ARD.` -> `.DRA` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 11 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `b_new_chars` | `ARD.` -> `QZX—` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 11 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `c_shorter` | `ARD.` -> `ARD` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 11 | /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0p… | `d_longer` | `ARD.` -> `ARD. ARD` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 12 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0p… | `a_reorder` | `TRACKED SECTION SUBTITLE WI…` -> `GNICAPS ARTXEHT IWELTITB US…` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 12 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0p… | `b_new_chars` | `TRACKED SECTION SUBTITLE WI…` -> `QZJV789?&—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 12 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0p… | `c_shorter` | `TRACKED SECTION SUBTITLE WI…` -> `TRACKED SECTION SUBTI` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 12 | /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0p… | `d_longer` | `TRACKED SECTION SUBTITLE WI…` -> `TRACKED SECTION SUBTITLE WI…` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 13 | /F9 FAAAAA+Georgia (Type0Cid, 7.0pt) | `a_reorder` | `7pt micro caption: Tests fi…` -> `.st nemts ujdagnic apsJT dn…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 13 | /F9 FAAAAA+Georgia (Type0Cid, 7.0pt) | `b_new_chars` | `7pt micro caption: Tests fi…` -> `QZXKWV89?—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 13 | /F9 FAAAAA+Georgia (Type0Cid, 7.0pt) | `c_shorter` | `7pt micro caption: Tests fi…` -> `7pt micro caption: Tests fi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/03-chrome-ligatures-kerning.pdf` | 0 | 13 | /F9 FAAAAA+Georgia (Type0Cid, 7.0pt) | `d_longer` | `7pt micro caption: Tests fi…` -> `7pt micro caption: Tests fi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 0 | /G1 AAAAAB+font0000000030d011ef (Type0Cid… | `a_reorder` | `INVOICE\n#FOL-2026-014` -> `410-620\n2-LOF#ECIOVNI` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 0 | /G1 AAAAAB+font0000000030d011ef (Type0Cid… | `b_new_chars` | `INVOICE\n#FOL-2026-014` -> `QZXJKW789—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAB+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 0 | /G1 AAAAAB+font0000000030d011ef (Type0Cid… | `c_shorter` | `INVOICE\n#FOL-2026-014` -> `INVOICE\n#F` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 0 | /G1 AAAAAB+font0000000030d011ef (Type0Cid… | `d_longer` | `INVOICE\n#FOL-2026-014` -> `INVOICE\n#FOL-2026-014 INVOI` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAB+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 1 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `a_reorder` | `ST` -> `TS` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 1 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `b_new_chars` | `ST` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 1 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `c_shorter` | `ST` -> `S` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 1 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `d_longer` | `ST` -> `ST STS` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 2 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `a_reorder` | `A` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 2 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `b_new_chars` | `A` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 2 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `c_shorter` | `A` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 2 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `d_longer` | `A` -> `A AAA` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 3 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `a_reorder` | `TUS:\nDUE\nNET\n15` -> `51TE\nNEU\nD:S\nUT` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 3 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `b_new_chars` | `TUS:\nDUE\nNET\n15` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 3 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `c_shorter` | `TUS:\nDUE\nNET\n15` -> `TUS:\nDU` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 3 | /G2 AAAAAC+font0000000030d011ef (Type0Cid… | `d_longer` | `TUS:\nDUE\nNET\n15` -> `TUS:\nDUE\nNET\n15 TUS` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 4 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `a_reorder` | `CLIENT NAME` -> `EMANTN EILC` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 4 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `b_new_chars` | `CLIENT NAME` -> `QZXJKWV7—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAD+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 4 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `c_shorter` | `CLIENT NAME` -> `CLIEN` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 4 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `d_longer` | `CLIENT NAME` -> `CLIENT NAME CLI` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 5 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `a_reorder` | `PURCHASE ORDER / REFERENCE` -> `ECNEREFE R/RED R OESAHCRUP` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 5 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `b_new_chars` | `PURCHASE ORDER / REFERENCE` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAD+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 5 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `c_shorter` | `PURCHASE ORDER / REFERENCE` -> `PURCHASE ORDE` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 5 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `d_longer` | `PURCHASE ORDER / REFERENCE` -> `PURCHASE ORDER / REFERENCE …` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 6 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 6 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 6 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 6 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 7 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 7 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 7 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 7 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 8 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `a_reorder` | `Qty` -> `ytQ` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 8 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `b_new_chars` | `Qty` -> `ZXJ—` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 8 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `c_shorter` | `Qty` -> `Qt` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 8 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `d_longer` | `Qty` -> `Qty Qty` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 9 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `a_reorder` | `Unit Price` -> `ecir PtinU` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 9 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `b_new_chars` | `Unit Price` -> `QZXJKWV—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 9 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `c_shorter` | `Unit Price` -> `Unit` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 9 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `d_longer` | `Unit Price` -> `Unit Price Uni` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 10 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `a_reorder` | `Amount` -> `tnuomA` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 10 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `b_new_chars` | `Amount` -> `QZXJ—’` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 10 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `c_shorter` | `Amount` -> `Amo` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 10 | /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid,… | `d_longer` | `Amount` -> `Amount Amo` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | FAIL | **FAIL** | C: missing ink for characters: ["m", "o"]; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 11 | /G5 AAAAAF+font0000000030d011ef (Type0Cid… | `a_reorder` | `Item\nDescription` -> `noit\npircseDmetI` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 11 | /G5 AAAAAF+font0000000030d011ef (Type0Cid… | `b_new_chars` | `Item\nDescription` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAF+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 11 | /G5 AAAAAF+font0000000030d011ef (Type0Cid… | `c_shorter` | `Item\nDescription` -> `Item\nDes` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 11 | /G5 AAAAAF+font0000000030d011ef (Type0Cid… | `d_longer` | `Item\nDescription` -> `Item\nDescription Item` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAF+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 12 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `4` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 12 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `4` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (4 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 12 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `4` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 12 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `4` -> `4 444` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (4 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 13 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$150.00` -> `00.051$` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 13 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$150.00` -> `QZXJK—’` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 13 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$150.00` -> `$15` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 13 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$150.00` -> `$150.00 $15` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 14 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$600.00` -> `00.006$` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 14 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$600.00` -> `QZXJK—’` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 14 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$600.00` -> `$60` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 14 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$600.00` -> `$600.00 $60` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 15 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `a_reorder` | `PDF Font Engine Audit` -> `tid uAen ignEtn oFFDP` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 15 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `b_new_chars` | `PDF Font Engine Audit` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 15 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `c_shorter` | `PDF Font Engine Audit` -> `PDF Font E` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 15 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `d_longer` | `PDF Font Engine Audit` -> `PDF Font Engine Audit PDFFo` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 16 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `1` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 16 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `1` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (7 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 16 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `1` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 16 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `1` -> `1 111` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (7 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 17 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$450.00` -> `00.054$` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 17 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$450.00` -> `QZXJK—’` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 17 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$450.00` -> `54$` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 17 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$450.00` -> `$450.00 $45` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 18 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$450.00` -> `00.054$` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 18 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$450.00` -> `QZXJK—’` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 18 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$450.00` -> `54$` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 18 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$450.00` -> `$450.00 $45` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (2 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 19 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `a_reorder` | `CoreT` -> `TeroC` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 19 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `b_new_chars` | `CoreT` -> `QZXJ—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 19 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `c_shorter` | `CoreT` -> `Co` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 19 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `d_longer` | `CoreT` -> `CoreT Cor` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 20 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `a_reorder` | `ext Re-Subsetter Module` -> `elu doMrettesbuS -eRtxe` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 20 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `b_new_chars` | `ext Re-Subsetter Module` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 20 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `c_shorter` | `ext Re-Subsetter Module` -> `ext Re-Subs` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 20 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `d_longer` | `ext Re-Subsetter Module` -> `ext Re-Subsetter Module ext…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 21 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `2` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 21 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `2` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (5 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 21 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `2` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 21 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `2` -> `2 222` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text is ambiguous (5 identical occurrences) |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 22 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$125.00` -> `00.521$` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 22 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$125.00` -> `QZXJK—’` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 22 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$125.00` -> `$12` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 22 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$125.00` -> `$125.00 $12` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 23 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `a_reorder` | `$250.00` -> `00.052$` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 23 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `b_new_chars` | `$250.00` -> `QZXJK—’` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 23 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `c_shorter` | `$250.00` -> `$25` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 23 | /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0… | `d_longer` | `$250.00` -> `$250.00 $25` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 24 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `a_reorder` | `QA Regression Fixture Suite` -> `et iuSerutxiF noisser geRAQ` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 24 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `b_new_chars` | `QA Regression Fixture Suite` -> `ZXJKWV789—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 24 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `c_shorter` | `QA Regression Fixture Suite` -> `QA Regression` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 24 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `d_longer` | `QA Regression Fixture Suite` -> `QA Regression Fixture Suite…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 25 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `a_reorder` | `Total Due` -> `euDla toT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 25 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `b_new_chars` | `Total Due` -> `QZXJKW—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 25 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `c_shorter` | `Total Due` -> `Tota` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 25 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `d_longer` | `Total Due` -> `Total Due Tot` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 26 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `a_reorder` | `$1,300.00` -> `00.003,1$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 26 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `b_new_chars` | `$1,300.00` -> `QZXJKW—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 26 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `c_shorter` | `$1,300.00` -> `$1,3` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | FAIL | **FAIL** | D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 26 | /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid,… | `d_longer` | `$1,300.00` -> `$1,300.00 $1,` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | FAIL | **FAIL** | C: missing ink for characters: ["1", ","]; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 27 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `a_reorder` | `AUTHORIZED SIGNATORY & APPR…` -> `SETONLAVOR PPA&YROTA N GISD…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 27 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `b_new_chars` | `AUTHORIZED SIGNATORY & APPR…` -> `QXJKW789?—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAD+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 27 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `c_shorter` | `AUTHORIZED SIGNATORY & APPR…` -> `AUTHORIZED SIGNATO` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 27 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `d_longer` | `AUTHORIZED SIGNATORY & APPR…` -> `AUTHORIZED SIGNATORY & APPR…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 28 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 28 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 28 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 28 | /G4 AAAAAE+font0000000030d011ef (Type0Cid… | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 29 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `a_reorder` | `7pt legal terms: Payment du…` -> `.ti duagn itnuoc carofyp oc…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 29 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `b_new_chars` | `7pt legal terms: Payment du…` -> `QZXJKWV89—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: font 'AAAAAD+font0000000030d011ef' is missing required glyphs and no suitable installed font was found |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 29 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `c_shorter` | `7pt legal terms: Payment du…` -> `7pt legal terms: Payment du…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/04-chrome-invoice-form.pdf` | 0 | 29 | /G3 AAAAAD+font0000000030d011ef (Type0Cid… | `d_longer` | `7pt legal terms: Payment du…` -> `7pt legal terms: Payment du…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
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
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 2 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `d_longer` | `copy. Official profiles ver…` -> `copy. Official profiles ver…` | pres=True, resub=False, sub=0 | PASS | FAIL | PASS | PASS | **FAIL** | B: 39 pixels changed outside edited span union bbox |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `a_reorder` | `fluent ligature handling fo…` -> `ekilsd rowrofgn ildnaher ut…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `b_new_chars` | `fluent ligature handling fo…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `c_shorter` | `fluent ligature handling fo…` -> `fluent ligature han` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 3 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `d_longer` | `fluent ligature handling fo…` -> `fluent ligature handling fo…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `a_reorder` | `waffle, office, offline, an…` -> `.elffuh sdna,en ilffo,ec if…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `b_new_chars` | `waffle, office, offline, an…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `c_shorter` | `waffle, office, offline, an…` -> `waffle, office, of` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 4 | /TT2 AAAAAC+Georgia (TrueType, 16.0pt) | `d_longer` | `waffle, office, offline, an…` -> `waffle, office, offline, an…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 5 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.… | `a_reorder` | `const status = "webkit-ok";…` -> `enilc itsong a idecapsonom/…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 5 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.… | `b_new_chars` | `const status = "webkit-ok";…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 5 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.… | `c_shorter` | `const status = "webkit-ok";…` -> `const status = "webkit-ok";` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/05-webkit-report.pdf` | 0 | 5 | /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.… | `d_longer` | `const status = "webkit-ok";…` -> `const status = "webkit-ok";…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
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
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 4 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `b_new_chars` | ` left column text` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 4 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `c_shorter` | ` left column text` -> `left column t` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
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
| `fixtures/realworld/06-webkit-two-column.pdf` | 0 | 8 | /TT3 AAAAAD+Georgia (TrueType, 14.0pt) | `d_longer` | `context.` -> `context. con` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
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
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `a_reorder` | `Quartz CIDFont & Multilingu…` -> `nemice pSlaugn i litluM&tno…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `b_new_chars` | `Quartz CIDFont & Multilingu…` -> `ZXJKWV789—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: placeholder text was not unique for font TT1 (0 matches for 12 characters) |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `c_shorter` | `Quartz CIDFont & Multilingu…` -> `Quartz CIDFont & Mu` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 0 | /TT1 AAAAAB+HelveticaNeue-Bold (TrueType,… | `d_longer` | `Quartz CIDFont & Multilingu…` -> `Quartz CIDFont & Multilingu…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 1 | /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.… | `a_reorder` | `Japanese CID sample: 東京・京都 …` -> `書文トステ年62 02都 京・京東:el pmasD …` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | FAIL | **FAIL** | C: missing ink for characters: ["6", "2", "0", "2", ":", "e", "l", "p", "m", "a", "s", "D", "I", "C", "e", "s", "e", "n… |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 1 | /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.… | `b_new_chars` | `Japanese CID sample: 東京・京都 …` -> `QZXKWV789—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not save edited text: font parse error: CFF fonts are not supported by subsetter; use the TrueType var… |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 1 | /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.… | `c_shorter` | `Japanese CID sample: 東京・京都 …` -> `Japanese CID sample` | pres=True, resub=False, sub=0 | PASS | PASS | FAIL | FAIL | **FAIL** | C: missing ink for characters: ["J", "a", "p", "a", "n", "e", "s", "e", "C", "I", "D", "s", "a", "m", "p", "l", "e"]; D… |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 1 | /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.… | `d_longer` | `Japanese CID sample: 東京・京都 …` -> `Japanese CID sample: 東京・京都 …` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 2 | /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13… | `a_reorder` | `Simplified Chinese: 本地原⽣PDF…` -> `试测器辑编FDP⽣原 地本:eseni hCdeifi…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 2 | /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13… | `b_new_chars` | `Simplified Chinese: 本地原⽣PDF…` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not save edited text: font parse error: font subsetting failed: required table glyf not found |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 2 | /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13… | `c_shorter` | `Simplified Chinese: 本地原⽣PDF…` -> `Simplified Chine` | pres=True, resub=False, sub=0 | FAIL | FAIL | PASS | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: could not find old… |
| `fixtures/realworld/08-coretext-cid-cjk.pdf` | 0 | 2 | /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13… | `d_longer` | `Simplified Chinese: 本地原⽣PDF…` -> `Simplified Chinese: 本地原⽣PDF…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection… |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `a_reorder` | `Service Agreement & Sign-Off` -> `ffO-ngi S&tnemeer g AecivreS` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `b_new_chars` | `Service Agreement & Sign-Off` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `c_shorter` | `Service Agreement & Sign-Off` -> `Service Agreem` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 0 | /TT1 AAAAAB+Georgia-Bold (TrueType, 22.0p… | `d_longer` | `Service Agreement & Sign-Off` -> `Service Agreement & Sign-Of…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `a_reorder` | `Complete the form fields be…` -> `.yllacol gni vihc raerof eb…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `b_new_chars` | `Complete the form fields be…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `c_shorter` | `Complete the form fields be…` -> `Complete the form fields bel` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 1 | /TT2 AAAAAC+Georgia (TrueType, 12.0pt) | `d_longer` | `Complete the form fields be…` -> `Complete the form fields be…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `a_reorder` | `Representative Name:` -> `:emaNevitatnes erpeR` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `b_new_chars` | `Representative Name:` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: placeholder text was not unique for font TT3 (0 matches for 12 characters) |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `c_shorter` | `Representative Name:` -> `Representa` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 2 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `d_longer` | `Representative Name:` -> `Representative Name: Repre` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `a_reorder` | `Contact Email:` -> `:liamEt catnoC` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `b_new_chars` | `Contact Email:` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: placeholder text was not unique for font TT3 (0 matches for 12 characters) |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `c_shorter` | `Contact Email:` -> `Contact` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 3 | /TT3 AAAAAD+HelveticaNeue-Bold (TrueType,… | `d_longer` | `Contact Email:` -> `Contact Email: Con` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 4 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `a_reorder` | `Accept o` -> `otpecc A` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 4 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `b_new_chars` | `Accept o` -> `QZXJKW—’` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 4 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `c_shorter` | `Accept o` -> `Acce` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 4 | /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0… | `d_longer` | `Accept o` -> `Accept o Acc` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 5 | /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0… | `a_reorder` | `ffl` -> `lff` | pres=False, resub=False, sub=2 (Helveti… | FAIL | FAIL | PASS | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: could not find old… |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 5 | /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0… | `b_new_chars` | `ffl` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not re-subset the original TrueType font: char 'x' not found in font 'TT6' ToUnicode mapping; font may… |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 5 | /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0… | `c_shorter` | `ffl` -> `fl` | pres=False, resub=False, sub=2 (Helveti… | FAIL | FAIL | PASS | FAIL | **FAIL** | A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: could not find old… |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 0 | 5 | /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0… | `d_longer` | `ffl` -> `ffl ffl` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: could not re-subset the original TrueType font: char 'x' not found in font 'TT6' ToUnicode mapping; font may… |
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
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 1 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `d_longer` | `cation.` -> `cation. cat` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 2 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `a_reorder` | `fi` -> `if` | pres=True, resub=False, sub=0 | FAIL | PASS | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; C: missing ink for characters: ["f"]; D: could not find old text … |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 2 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `b_new_chars` | `fi` -> `QZX—` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | FAIL | **FAIL** | A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 2 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `c_shorter` | `fi` -> `f` | pres=True, resub=False, sub=0 | FAIL | PASS | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; C: missing ink for characters: ["f"]; D: could not find old text … |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 2 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `d_longer` | `fi` -> `fi fif` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: 13 pixels changed outside edited span union bbox; C: missing i… |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 3 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `a_reorder` | `Milestone 1: Parser and dec…` -> `irevredoc ed dnares raP :1e…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 3 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `b_new_chars` | `Milestone 1: Parser and dec…` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 3 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `c_shorter` | `Milestone 1: Parser and dec…` -> `Milestone 1: Parse` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/09-pdfkit-contract-rotated.pdf` | 1 | 3 | /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0… | `d_longer` | `Milestone 1: Parser and dec…` -> `Milestone 1: Parser and dec…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 0 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `Folio Plain-Text Memorandum…` -> `isuSO camnoyllac olderaperP…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 0 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `Folio Plain-Text Memorandum…` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: placeholder text was not unique for font TT1 (9277 matches for 12 characters) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 0 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `Folio Plain-Text Memorandum…` -> `Folio Plain-Text Memorandum…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 0 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `Folio Plain-Text Memorandum…` -> `Folio Plain-Text Memorandum…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 1 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `ng textutil -convert txt pi…` -> `de ddebmE:1 eniL.)fd pot tx…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 1 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `ng textutil -convert txt pi…` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: placeholder text was not unique for font TT1 (9277 matches for 12 characters) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 1 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `ng textutil -convert txt pi…` -> `ng textutil -convert txt pi…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 1 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `ng textutil -convert txt pi…` -> `ng textutil -convert txt pi…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 2 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | ` subset Monaco text produce…` -> ` erehen ilynag niti dE:2eni…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 2 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | ` subset Monaco text produce…` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: placeholder text was not unique for font TT1 (9277 matches for 12 characters) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 2 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | ` subset Monaco text produce…` -> `subset Monaco text produced…` | pres=True, resub=False, sub=0 | FAIL | PASS | PASS | PASS | **FAIL** | A: after page text differs from expected replacement |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 2 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | ` subset Monaco text produce…` -> ` subset Monaco text produce…` | pres=True, resub=False, sub=0 | FAIL | FAIL | FAIL | PASS | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 3 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `should preserve the Monaco …` -> `.mudna romemfod nE: 3eniL. …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 3 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `should preserve the Monaco …` -> `QZXJKWV78—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: placeholder text was not unique for font TT1 (9277 matches for 12 characters) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 3 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `should preserve the Monaco …` -> `should preserve the Monaco …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 3 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `should preserve the Monaco …` -> `should preserve the Monaco …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 4 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 4 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 4 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 4 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 5 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 5 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 5 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 5 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 6 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 6 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 6 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 6 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 7 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 7 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 7 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 7 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 8 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 8 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 8 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 8 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 9 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 9 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 9 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 9 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 10 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 10 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 10 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 10 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 11 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 11 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 11 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 11 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 12 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 12 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 12 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 12 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 13 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 13 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 13 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 13 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 14 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 14 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 14 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 14 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 15 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 15 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 15 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 15 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 16 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 16 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 16 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 16 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 17 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 17 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 17 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 17 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 18 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 18 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 18 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 18 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 19 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 19 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 19 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 19 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 20 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 20 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 20 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 20 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 21 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 21 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 21 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 21 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 22 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 22 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 22 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 22 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 23 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 23 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 23 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 23 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 24 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 24 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 24 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 24 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 25 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 25 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 25 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 25 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 26 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 26 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 26 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 26 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 27 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 27 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 27 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 27 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 28 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 28 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 28 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 28 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 29 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 29 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 29 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 29 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 30 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 30 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 30 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 30 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 31 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 31 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 31 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 31 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 32 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 32 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 32 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 32 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 33 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 33 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 33 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 33 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 34 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 34 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 34 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 34 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 35 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 35 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 35 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 35 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 36 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 36 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 36 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 36 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 37 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 37 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 37 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 37 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 38 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 38 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 38 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 38 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 39 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 39 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 39 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 39 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 40 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 40 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 40 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 40 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 41 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 41 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 41 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 41 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 42 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 42 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 42 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 42 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 43 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 43 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 43 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 43 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 44 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 44 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 44 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 44 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 45 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 45 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 45 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 45 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 46 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 46 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 46 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 46 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 47 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 47 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 47 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 47 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 48 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 48 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 48 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 48 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 49 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 49 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 49 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 49 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 50 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 50 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 50 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 50 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 51 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 51 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 51 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 51 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 52 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 52 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 52 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 52 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 53 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 53 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 53 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 53 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 54 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 54 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 54 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 54 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 55 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 55 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 55 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 55 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 56 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 56 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 56 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 56 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 57 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 57 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 57 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 57 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 58 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 58 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 58 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 58 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 59 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 59 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 59 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 59 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 60 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 60 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 60 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 60 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 61 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `a_reorder` | `` -> `` | - | - | - | - | - | **SKIP** | fewer than 2 distinct non-whitespace characters |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 61 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `b_new_chars` | `` -> `QZX—` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 61 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `c_shorter` | `` -> `` | - | - | - | - | - | **SKIP** | span too short to shorten |
| `fixtures/realworld/10-textutil-cupsfilter.pdf` | 0 | 61 | /TT1 AAAAAB+Monaco (TrueType, 12.0pt) | `d_longer` | `` -> `` | - | - | - | - | - | **SKIP** | span has no non-whitespace characters |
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
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 5 | /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0p… | `a_reorder` | `7pt fine print generated vi…` -> `.no itar epOtn irPSNtiKp pA…` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be matched in its content stream |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 5 | /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0p… | `b_new_chars` | `7pt fine print generated vi…` -> `QZXJWV89?—’€` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be re-subset uniquely (0 matches) |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 5 | /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0p… | `c_shorter` | `7pt fine print generated vi…` -> `7pt fine print generated v` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be matched in its content stream |
| `fixtures/realworld/11-appkit-print-op.pdf` | 0 | 5 | /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0p… | `d_longer` | `7pt fine print generated vi…` -> `7pt fine print generated vi…` | edit_err | FAIL | FAIL | FAIL | FAIL | **FAIL** | edit_span: the selected text could not be matched in its content stream |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 0 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 24.0pt) | `a_reorder` | `STATEMENT #INV-904` -> `409-VNI#T NEMETATS` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 0 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 24.0pt) | `b_new_chars` | `STATEMENT #INV-904` -> `QZXJKW78?—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | PASS | PASS | **FAIL** | A: after page text differs from expected replacement; B: 5285 pixels changed outside edited span union bbox |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 0 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 24.0pt) | `c_shorter` | `STATEMENT #INV-904` -> `STATEMENT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 0 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 24.0pt) | `d_longer` | `STATEMENT #INV-904` -> `STATEMENT #INV-904 STAT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 1 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `a_reorder` | `Client: Cascade Typography …` -> `sbaLyhp argopyT edacsaC:tn …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 1 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `b_new_chars` | `Client: Cascade Typography …` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 1 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `c_shorter` | `Client: Cascade Typography …` -> `Client: Cascade` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 1 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `d_longer` | `Client: Cascade Typography …` -> `Client: Cascade Typography …` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 2 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `a_reorder` | `Line Item A — Subset Font E…` -> `gnir eeni g n EtnoFt esbu S…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 2 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `b_new_chars` | `Line Item A — Subset Font E…` -> `QZXJKWV78’€–` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 2 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `c_shorter` | `Line Item A — Subset Font E…` -> `Line Item A — Subs` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 2 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `d_longer` | `Line Item A — Subset Font E…` -> `Line Item A — Subset Font E…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 3 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `a_reorder` | `$1,200.00` -> `00.002,1$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 3 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `b_new_chars` | `$1,200.00` -> `QZXJKW—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 3 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `c_shorter` | `$1,200.00` -> `$1,2` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 3 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `d_longer` | `$1,200.00` -> `$1,200.00 $1,` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 4 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `a_reorder` | `Line Item B — Kerned PDF Ou…` -> `tupt uOFD P d enreK— Bme tI…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 4 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `b_new_chars` | `Line Item B — Kerned PDF Ou…` -> `QZXJWV789’€–` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 4 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `c_shorter` | `Line Item B — Kerned PDF Ou…` -> `Line Item B — K` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 4 | /F2 QRSTUV+Georgia (Type0Cid, 12.0pt) | `d_longer` | `Line Item B — Kerned PDF Ou…` -> `Line Item B — Kerned PDF Ou…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 5 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `a_reorder` | `$640.00` -> `00.046$` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 5 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `b_new_chars` | `$640.00` -> `QZXJK—’` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 5 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `c_shorter` | `$640.00` -> `$64` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 5 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `d_longer` | `$640.00` -> `$640.00 $64` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 6 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 14.0pt) | `a_reorder` | `TOTAL DUE: $1,840.00` -> `00.04 8,1$ :EUDLATOT` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 6 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 14.0pt) | `b_new_chars` | `TOTAL DUE: $1,840.00` -> `QZXJKWV79—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 6 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 14.0pt) | `c_shorter` | `TOTAL DUE: $1,840.00` -> `TOTAL DUE:` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 6 | /F1 KLMNOP+Georgia-Bold (Type0Cid, 14.0pt) | `d_longer` | `TOTAL DUE: $1,840.00` -> `TOTAL DUE: $1,840.00 TOTAL` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 7 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `a_reorder` | `PAID_PARTIAL` -> `LAITRAP_DIAP` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 7 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `b_new_chars` | `PAID_PARTIAL` -> `QZXJKWV78—’€` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 7 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `c_shorter` | `PAID_PARTIAL` -> `PAID_P` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 7 | /F3 WXYZAB+CourierNewPSMT (Type0Cid, 11.0… | `d_longer` | `PAID_PARTIAL` -> `PAID_PARTIAL PAI` | pres=True, resub=True, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 8 | /F2 QRSTUV+Georgia (Type0Cid, 7.0pt) | `a_reorder` | `7pt note: Generated with 2-…` -> `.gn inrek JTdnaH-yt itne dI…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 8 | /F2 QRSTUV+Georgia (Type0Cid, 7.0pt) | `b_new_chars` | `7pt note: Generated with 2-…` -> `QZXKWV89?—’€` | pres=True, resub=True, sub=0 | FAIL | FAIL | FAIL | FAIL | **FAIL** | A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text… |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 8 | /F2 QRSTUV+Georgia (Type0Cid, 7.0pt) | `c_shorter` | `7pt note: Generated with 2-…` -> `7pt note: Generated with 2-…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |
| `fixtures/realworld/12-cid2-type0-invoice.pdf` | 0 | 8 | /F2 QRSTUV+Georgia (Type0Cid, 7.0pt) | `d_longer` | `7pt note: Generated with 2-…` -> `7pt note: Generated with 2-…` | pres=True, resub=False, sub=0 | PASS | PASS | PASS | PASS | **PASS** |  |

## Failure Details

### 1. `fixtures/fonts/quartz-mixed.pdf` page 0 span 4 (`a_reorder`)
- **Font**: /TT5 AAAAAF+HelveticaNeue-Bold (TrueType, 13.0pt)
- **Old text**: `Helvetica Neue Bold section label.`
- **New text**: `.lebalnoi tces dloB eueNaci tevleH`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT5, after=[]

### 2. `fixtures/fonts/quartz-mixed.pdf` page 0 span 4 (`b_new_chars`)
- **Font**: /TT5 AAAAAF+HelveticaNeue-Bold (TrueType, 13.0pt)
- **Old text**: `Helvetica Neue Bold section label.`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: placeholder text was not unique for font TT5 (0 matches for 12 characters)

### 3. `fixtures/fonts/quartz-mixed.pdf` page 0 span 4 (`c_shorter`)
- **Font**: /TT5 AAAAAF+HelveticaNeue-Bold (TrueType, 13.0pt)
- **Old text**: `Helvetica Neue Bold section label.`
- **New text**: `Helvetica Neue Bo`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1920630; Check C empty_boxes=[]; Check D before=TT5, after=['TT5']

### 4. `fixtures/fonts/quartz-mixed.pdf` page 0 span 4 (`d_longer`)
- **Font**: /TT5 AAAAAF+HelveticaNeue-Bold (TrueType, 13.0pt)
- **Old text**: `Helvetica Neue Bold section label.`
- **New text**: `Helvetica Neue Bold section label. Helvetic`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT5, after=[]

### 5. `fixtures/fonts/quartz-mixed.pdf` page 0 span 7 (`a_reorder`)
- **Font**: /TT7 AAAAAH+HelveticaNeue-Italic (TrueType, 12.0pt)
- **Old text**: `Coloured teal caption in Helvetica Neue.`
- **New text**: `.eueNaci tevl eHninoi tp aclaetder uoloC`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT7, after=[]

### 6. `fixtures/fonts/quartz-mixed.pdf` page 0 span 7 (`b_new_chars`)
- **Font**: /TT7 AAAAAH+HelveticaNeue-Italic (TrueType, 12.0pt)
- **Old text**: `Coloured teal caption in Helvetica Neue.`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: placeholder text was not unique for font TT7 (0 matches for 12 characters)

### 7. `fixtures/fonts/quartz-mixed.pdf` page 0 span 7 (`c_shorter`)
- **Font**: /TT7 AAAAAH+HelveticaNeue-Italic (TrueType, 12.0pt)
- **Old text**: `Coloured teal caption in Helvetica Neue.`
- **New text**: `Coloured teal captio`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1921656; Check C empty_boxes=[]; Check D before=TT7, after=['TT7']

### 8. `fixtures/fonts/quartz-mixed.pdf` page 0 span 7 (`d_longer`)
- **Font**: /TT7 AAAAAH+HelveticaNeue-Italic (TrueType, 12.0pt)
- **Old text**: `Coloured teal caption in Helvetica Neue.`
- **New text**: `Coloured teal caption in Helvetica Neue. Coloured`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT7, after=[]

### 9. `fixtures/fonts/std14-helvetica.pdf` page 0 span 0 (`a_reorder`)
- **Font**: /F1 Helvetica (Std14, 20.0pt)
- **Old text**: `Standard-14 Helvetica Heading`
- **New text**: `gnidaeHacit evleH41-d radnatS`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=0/1909950; Check C empty_boxes=[]; Check D before=F1, after=[]

### 10. `fixtures/fonts/std14-helvetica.pdf` page 0 span 0 (`c_shorter`)
- **Font**: /F1 Helvetica (Std14, 20.0pt)
- **Old text**: `Standard-14 Helvetica Heading`
- **New text**: `Standard-14 He`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=0/1909950; Check C empty_boxes=[]; Check D before=F1, after=[]

### 11. `fixtures/fonts/std14-helvetica.pdf` page 0 span 0 (`d_longer`)
- **Font**: /F1 Helvetica (Std14, 20.0pt)
- **Old text**: `Standard-14 Helvetica Heading`
- **New text**: `Standard-14 Helvetica Heading Standar`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=0/1902198; Check C empty_boxes=[]; Check D before=F1, after=[]

### 12. `fixtures/fonts/std14-helvetica.pdf` page 0 span 2 (`a_reorder`)
- **Font**: /F2 Helvetica-Bold (Std14, 13.0pt)
- **Old text**: `Helvetica Bold non-embedded line for style testing.`
- **New text**: `.gnitsete lyts rofenildedde bme- non dloBa citevleH`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=0/1915025; Check C empty_boxes=[]; Check D before=F2, after=[]

### 13. `fixtures/fonts/std14-helvetica.pdf` page 0 span 2 (`c_shorter`)
- **Font**: /F2 Helvetica-Bold (Std14, 13.0pt)
- **Old text**: `Helvetica Bold non-embedded line for style testing.`
- **New text**: `Helvetica Bold non-embedd`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=0/1915025; Check C empty_boxes=[]; Check D before=F2, after=[]

### 14. `fixtures/fonts/std14-helvetica.pdf` page 0 span 2 (`d_longer`)
- **Font**: /F2 Helvetica-Bold (Std14, 13.0pt)
- **Old text**: `Helvetica Bold non-embedded line for style testing.`
- **New text**: `Helvetica Bold non-embedded line for style testing. Helvetic`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=0/1911066; Check C empty_boxes=[]; Check D before=F2, after=[]

### 15. `fixtures/realworld/01-chrome-article.pdf` page 0 span 0 (`a_reorder`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 26.0pt)
- **Old text**: `Folio
Architecture
Overview`
- **New text**: `weivr
evOerutcetih
crAoiloF`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F4, after=['F4']

### 16. `fixtures/realworld/01-chrome-article.pdf` page 0 span 0 (`b_new_chars`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 26.0pt)
- **Old text**: `Folio
Architecture
Overview`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F4, after=['F4']

### 17. `fixtures/realworld/01-chrome-article.pdf` page 0 span 0 (`c_shorter`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 26.0pt)
- **Old text**: `Folio
Architecture
Overview`
- **New text**: `Folio
Archite`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F4, after=['F4']

### 18. `fixtures/realworld/01-chrome-article.pdf` page 0 span 0 (`d_longer`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 26.0pt)
- **Old text**: `Folio
Architecture
Overview`
- **New text**: `Folio
Architecture
Overview FolioA`
- **Outcome**: edit_err
- **Reason**: edit_span: could not save edited text: char ' ' not found in font 'F4' ToUnicode mapping; font may be subsetted

### 19. `fixtures/realworld/01-chrome-article.pdf` page 0 span 3 (`d_longer`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: `modifies a single line. Font resources, point sizes, colours, and transformation matrices are`
- **New text**: `modifies a single line. Font resources, point sizes, colours, and transformation matrices are modifies`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["s"]
- **Details**: Check B outside_changed=0/1900854; Check C empty_boxes=['s']; Check D before=F6, after=['F6']

### 20. `fixtures/realworld/01-chrome-article.pdf` page 0 span 5 (`d_longer`)
- **Font**: /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt)
- **Old text**: `Important: Subset fonts missing a new glyph are re-subsetted from macOS`
- **New text**: `Important: Subset fonts missing a new glyph are re-subsetted from macOS Importan`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["a", "n"]
- **Details**: Check B outside_changed=0/1900474; Check C empty_boxes=['a', 'n']; Check D before=F7, after=['F7']

### 21. `fixtures/realworld/01-chrome-article.pdf` page 0 span 6 (`b_new_chars`)
- **Font**: /F7 DAAAAA+Georgia-Bold (Type0Cid, 11.5pt)
- **Old text**: `system fonts.`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: B: 69 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=69/1930722; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 22. `fixtures/realworld/01-chrome-article.pdf` page 0 span 7 (`a_reorder`)
- **Font**: /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, 16.0pt)
- **Old text**: `Content
Stream
Pipeline`
- **New text**: `enilepi
Pmaert
StnetnoC`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 23. `fixtures/realworld/01-chrome-article.pdf` page 0 span 7 (`b_new_chars`)
- **Font**: /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, 16.0pt)
- **Old text**: `Content
Stream
Pipeline`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 24. `fixtures/realworld/01-chrome-article.pdf` page 0 span 7 (`c_shorter`)
- **Font**: /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, 16.0pt)
- **Old text**: `Content
Stream
Pipeline`
- **New text**: `Content
Str`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 25. `fixtures/realworld/01-chrome-article.pdf` page 0 span 7 (`d_longer`)
- **Font**: /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, 16.0pt)
- **Old text**: `Content
Stream
Pipeline`
- **New text**: `Content
Stream
Pipeline Conte`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: preview_edit != edit_span outcome; A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=[]

### 26. `fixtures/realworld/01-chrome-article.pdf` page 0 span 9 (`a_reorder`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` or`
- **New text**: ` ro`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 27. `fixtures/realworld/01-chrome-article.pdf` page 0 span 9 (`b_new_chars`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` or`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 28. `fixtures/realworld/01-chrome-article.pdf` page 0 span 9 (`c_shorter`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` or`
- **New text**: `o`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 29. `fixtures/realworld/01-chrome-article.pdf` page 0 span 9 (`d_longer`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` or`
- **New text**: ` or oro`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 30. `fixtures/realworld/01-chrome-article.pdf` page 0 span 10 (`b_new_chars`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` is decoded via its font`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1929848; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 31. `fixtures/realworld/01-chrome-article.pdf` page 0 span 10 (`c_shorter`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` is decoded via its font`
- **New text**: `is decoded`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1929848; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 32. `fixtures/realworld/01-chrome-article.pdf` page 0 span 10 (`d_longer`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` is decoded via its font`
- **New text**: ` is decoded via its font isdeco`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: B: 47 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=47/1927682; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 33. `fixtures/realworld/01-chrome-article.pdf` page 0 span 11 (`d_longer`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: ` CMap or single-`
- **New text**: ` CMap or single- CMap`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["a", "p"]
- **Details**: Check B outside_changed=0/1929506; Check C empty_boxes=['a', 'p']; Check D before=F6, after=['F6']

### 34. `fixtures/realworld/01-chrome-article.pdf` page 0 span 12 (`d_longer`)
- **Font**: /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `Tj`
- **New text**: `Tj TjT`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: B: 32 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=32/1936118; Check C empty_boxes=[]; Check D before=F9, after=['F9']

### 35. `fixtures/realworld/01-chrome-article.pdf` page 0 span 13 (`c_shorter`)
- **Font**: /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `TJ`
- **New text**: `J`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1937486; Check C empty_boxes=[]; Check D before=F9, after=['F9']

### 36. `fixtures/realworld/01-chrome-article.pdf` page 0 span 13 (`d_longer`)
- **Font**: /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `TJ`
- **New text**: `TJ TJT`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: B: 30 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=30/1936118; Check C empty_boxes=[]; Check D before=F9, after=['F9']

### 37. `fixtures/realworld/01-chrome-article.pdf` page 0 span 14 (`c_shorter`)
- **Font**: /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `/ToUnicode`
- **New text**: `/ToUn`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1933838; Check C empty_boxes=[]; Check D before=F9, after=['F9']

### 38. `fixtures/realworld/01-chrome-article.pdf` page 0 span 14 (`d_longer`)
- **Font**: /F9 FAAAAA+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `/ToUnicode`
- **New text**: `/ToUnicode /To`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: B: 20 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=20/1932470; Check C empty_boxes=[]; Check D before=F9, after=['F9']

### 39. `fixtures/realworld/01-chrome-article.pdf` page 1 span 0 (`a_reorder`)
- **Font**: /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, 16.0pt)
- **Old text**: `Second
Page
Continuation`
- **New text**: `noitau
nitn
oCegaPdnoceS`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 1; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 40. `fixtures/realworld/01-chrome-article.pdf` page 1 span 0 (`b_new_chars`)
- **Font**: /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, 16.0pt)
- **Old text**: `Second
Page
Continuation`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: old text not found in before.pdf page 1; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 41. `fixtures/realworld/01-chrome-article.pdf` page 1 span 0 (`c_shorter`)
- **Font**: /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, 16.0pt)
- **Old text**: `Second
Page
Continuation`
- **New text**: `Second
Page`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 1; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 42. `fixtures/realworld/01-chrome-article.pdf` page 1 span 0 (`d_longer`)
- **Font**: /F8 EAAAAA+HelveticaNeue-Bold (Type0Cid, 16.0pt)
- **Old text**: `Second
Page
Continuation`
- **New text**: `Second
Page
Continuation Second`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: old text not found in before.pdf page 1; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=[]

### 43. `fixtures/realworld/01-chrome-article.pdf` page 1 span 1 (`d_longer`)
- **Font**: /F6 CAAAAA+Georgia (Type0Cid, 11.5pt)
- **Old text**: `Multi-page documents must keep unrelated pages byte-identical in extracted text and visual`
- **New text**: `Multi-page documents must keep unrelated pages byte-identical in extracted text and visual Multi-pa`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["p", "a"]
- **Details**: Check B outside_changed=0/1899448; Check C empty_boxes=['p', 'a']; Check D before=F6, after=['F6']

### 44. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 0 (`b_new_chars`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 24.0pt)
- **Old text**: `T`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (3 identical occurrences)

### 45. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 0 (`d_longer`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 24.0pt)
- **Old text**: `T`
- **New text**: `T TTT`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (3 identical occurrences)

### 46. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 1 (`a_reorder`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 24.0pt)
- **Old text**: `wo-Column
Quarterly
Brief`
- **New text**: `feirBylre
trauQnmul
oC-ow`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F4, after=['F4']

### 47. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 1 (`b_new_chars`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 24.0pt)
- **Old text**: `wo-Column
Quarterly
Brief`
- **New text**: `ZXJKWV789—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F4, after=['F4']

### 48. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 1 (`c_shorter`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 24.0pt)
- **Old text**: `wo-Column
Quarterly
Brief`
- **New text**: `wo-Column
Qu`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F4, after=['F4']

### 49. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 1 (`d_longer`)
- **Font**: /F4 AAAAAA+HelveticaNeue-Bold (Type0Cid, 24.0pt)
- **Old text**: `wo-Column
Quarterly
Brief`
- **New text**: `wo-Column
Quarterly
Brief wo-Col`
- **Outcome**: edit_err
- **Reason**: edit_span: could not save edited text: char ' ' not found in font 'F4' ToUnicode mapping; font may be subsetted

### 50. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 3 (`d_longer`)
- **Font**: /F5 BAAAAA+Georgia-Bold (Type0Cid, 14.0pt)
- **Old text**: `Right Column: Layout Checks`
- **New text**: `Right Column: Layout Checks RightC`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["t", "C"]
- **Details**: Check B outside_changed=0/1915467; Check C empty_boxes=['t', 'C']; Check D before=F5, after=['F5']

### 51. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 4 (`d_longer`)
- **Font**: /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5pt)
- **Old text**: `The left column occupies the western half of the`
- **New text**: `The left column occupies the western half of the Theleftc`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1919811; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 52. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 5 (`d_longer`)
- **Font**: /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5pt)
- **Old text**: `The right column sits cleanly beside the left column`
- **New text**: `The right column sits cleanly beside the left column Theright`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["h", "e", "r", "i", "g", "h", "t"]
- **Details**: Check B outside_changed=0/1918691; Check C empty_boxes=['h', 'e', 'r', 'i', 'g', 'h', 't']; Check D before=F6, after=['F6']

### 53. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 8 (`d_longer`)
- **Font**: /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5pt)
- **Old text**: `Editing a span in this column must never disturb`
- **New text**: `Editing a span in this column must never disturb Editinga`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1919741; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 54. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 9 (`d_longer`)
- **Font**: /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5pt)
- **Old text**: `Both columns share font resources while keeping`
- **New text**: `Both columns share font resources while keeping Bothcolu`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["t", "h", "c", "o", "l", "u"]
- **Details**: Check B outside_changed=0/1919041; Check C empty_boxes=['t', 'h', 'c', 'o', 'l', 'u']; Check D before=F6, after=['F6']

### 55. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 12 (`c_shorter`)
- **Font**: /F6 CAAAAA+HelveticaNeue (Type0Cid, 10.5pt)
- **Old text**: `column.`
- **New text**: `mn.`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1935771; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 56. `fixtures/realworld/02-chrome-two-column.pdf` page 0 span 14 (`b_new_chars`)
- **Font**: /F7 DAAAAA+CourierNewPSMT (Type0Cid, 9.0pt)
- **Old text**: `span_left = (x: 48pt, width: 240pt)`
- **New text**: `QZXJKWV79—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: B: 144 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=144/1926726; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 57. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 0 (`d_longer`)
- **Font**: /F4 AAAAAA+Georgia-Bold (Type0Cid, 30.0pt)
- **Old text**: `WAFFLE OFFICE PROFILE`
- **New text**: `WAFFLE OFFICE PROFILE WAFFL`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["F", "L"]
- **Details**: Check B outside_changed=0/1851679; Check C empty_boxes=['F', 'L']; Check D before=F4, after=['F4']

### 58. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /F6 CAAAAA+Georgia-Italic (Type0Cid, 14.0pt)
- **Old text**: `Italic ligatures:`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: B: 20 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=20/1929356; Check C empty_boxes=[]; Check D before=F6, after=['F6']

### 59. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 4 (`a_reorder`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `Kerned pairs: AVA`
- **New text**: `AVA:sr iapden reK`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1925760; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 60. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 4 (`b_new_chars`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `Kerned pairs: AVA`
- **New text**: `QZXJW789?—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1925952; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 61. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 4 (`c_shorter`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `Kerned pairs: AVA`
- **New text**: `Kerned p`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1925952; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 62. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 4 (`d_longer`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `Kerned pairs: AVA`
- **New text**: `Kerned pairs: AVA Kern`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1922112; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 63. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 5 (`b_new_chars`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `T`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (12 identical occurrences)

### 64. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 5 (`d_longer`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `T`
- **New text**: `T TTT`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (12 identical occurrences)

### 65. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 6 (`b_new_chars`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `AR T`
- **New text**: `QZX—`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1933776; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 66. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 6 (`c_shorter`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `AR T`
- **New text**: `R T`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1935120; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 67. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 6 (`d_longer`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `AR T`
- **New text**: `AR T ART`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1931664; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 68. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 7 (`b_new_chars`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `o-Do Weave TYPOGRAPHY`
- **New text**: `QZXJKV789—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1919184; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 69. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 7 (`c_shorter`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `o-Do Weave TYPOGRAPHY`
- **New text**: `o-Do Weave`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1919184; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 70. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 7 (`d_longer`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `o-Do Weave TYPOGRAPHY`
- **New text**: `o-Do Weave TYPOGRAPHY o-DoW`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1913760; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 71. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 8 (`b_new_chars`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `AWA`
- **New text**: `QZX—`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1933776; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 72. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 8 (`c_shorter`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `AWA`
- **New text**: `AW`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1935072; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 73. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 8 (`d_longer`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `AWA`
- **New text**: `AWA AWA`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1931088; Check C empty_boxes=[]; Check D before=F7, after=['F7']

### 74. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 10 (`b_new_chars`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `Y`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (4 identical occurrences)

### 75. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 10 (`d_longer`)
- **Font**: /F7 DAAAAA+HelveticaNeue (Type0Cid, 16.0pt)
- **Old text**: `Y`
- **New text**: `Y YYY`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (4 identical occurrences)

### 76. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 12 (`a_reorder`)
- **Font**: /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0pt)
- **Old text**: `TRACKED SECTION SUBTITLE WITH EXTRA SPACING`
- **New text**: `GNICAPS ARTXEHT IWELTITB USNO ITCES DEKCART`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 77. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 12 (`b_new_chars`)
- **Font**: /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0pt)
- **Old text**: `TRACKED SECTION SUBTITLE WITH EXTRA SPACING`
- **New text**: `QZJV789?&—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 78. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 12 (`c_shorter`)
- **Font**: /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0pt)
- **Old text**: `TRACKED SECTION SUBTITLE WITH EXTRA SPACING`
- **New text**: `TRACKED SECTION SUBTI`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 79. `fixtures/realworld/03-chrome-ligatures-kerning.pdf` page 0 span 12 (`d_longer`)
- **Font**: /F8 EAAAAA+HelveticaNeue (Type0Cid, 11.0pt)
- **Old text**: `TRACKED SECTION SUBTITLE WITH EXTRA SPACING`
- **New text**: `TRACKED SECTION SUBTITLE WITH EXTRA SPACING TRACKEDS`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F8, after=['F8']

### 80. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 0 (`a_reorder`)
- **Font**: /G1 AAAAAB+font0000000030d011ef (Type0Cid, 24.0pt)
- **Old text**: `INVOICE
#FOL-2026-014`
- **New text**: `410-620
2-LOF#ECIOVNI`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 81. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 0 (`b_new_chars`)
- **Font**: /G1 AAAAAB+font0000000030d011ef (Type0Cid, 24.0pt)
- **Old text**: `INVOICE
#FOL-2026-014`
- **New text**: `QZXJKW789—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAB+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 82. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 0 (`c_shorter`)
- **Font**: /G1 AAAAAB+font0000000030d011ef (Type0Cid, 24.0pt)
- **Old text**: `INVOICE
#FOL-2026-014`
- **New text**: `INVOICE
#F`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 83. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 0 (`d_longer`)
- **Font**: /G1 AAAAAB+font0000000030d011ef (Type0Cid, 24.0pt)
- **Old text**: `INVOICE
#FOL-2026-014`
- **New text**: `INVOICE
#FOL-2026-014 INVOI`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAB+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 84. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 1 (`a_reorder`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `ST`
- **New text**: `TS`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 85. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 1 (`b_new_chars`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `ST`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 86. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 1 (`c_shorter`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `ST`
- **New text**: `S`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1936096; Check C empty_boxes=[]; Check D before=None, after=['G4']

### 87. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 1 (`d_longer`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `ST`
- **New text**: `ST STS`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 88. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `A`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 89. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 2 (`d_longer`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `A`
- **New text**: `A AAA`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 90. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 3 (`a_reorder`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `TUS:
DUE
NET
15`
- **New text**: `51TE
NEU
D:S
UT`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 91. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 3 (`b_new_chars`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `TUS:
DUE
NET
15`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 92. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 3 (`c_shorter`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `TUS:
DUE
NET
15`
- **New text**: `TUS:
DU`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 93. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 3 (`d_longer`)
- **Font**: /G2 AAAAAC+font0000000030d011ef (Type0Cid, 12.0pt)
- **Old text**: `TUS:
DUE
NET
15`
- **New text**: `TUS:
DUE
NET
15 TUS`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAC+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 94. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 4 (`a_reorder`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `CLIENT NAME`
- **New text**: `EMANTN EILC`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 95. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 4 (`b_new_chars`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `CLIENT NAME`
- **New text**: `QZXJKWV7—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAD+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 96. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 4 (`c_shorter`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `CLIENT NAME`
- **New text**: `CLIEN`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1936035; Check C empty_boxes=[]; Check D before=None, after=[]

### 97. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 4 (`d_longer`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `CLIENT NAME`
- **New text**: `CLIENT NAME CLI`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 98. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 5 (`a_reorder`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `PURCHASE ORDER / REFERENCE`
- **New text**: `ECNEREFE R/RED R OESAHCRUP`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 99. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 5 (`b_new_chars`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `PURCHASE ORDER / REFERENCE`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAD+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 100. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 5 (`c_shorter`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `PURCHASE ORDER / REFERENCE`
- **New text**: `PURCHASE ORDE`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1932525; Check C empty_boxes=[]; Check D before=None, after=[]

### 101. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 5 (`d_longer`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `PURCHASE ORDER / REFERENCE`
- **New text**: `PURCHASE ORDER / REFERENCE PURCHA`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 102. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 6 (`b_new_chars`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 103. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 7 (`b_new_chars`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 104. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 8 (`a_reorder`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Qty`
- **New text**: `ytQ`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1937440; Check C empty_boxes=[]; Check D before=None, after=[]

### 105. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 8 (`b_new_chars`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Qty`
- **New text**: `ZXJ—`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1937088; Check C empty_boxes=[]; Check D before=None, after=['G6']

### 106. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 8 (`c_shorter`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Qty`
- **New text**: `Qt`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1937440; Check C empty_boxes=[]; Check D before=None, after=[]

### 107. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 8 (`d_longer`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Qty`
- **New text**: `Qty Qty`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1936064; Check C empty_boxes=[]; Check D before=None, after=[]

### 108. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 9 (`a_reorder`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Unit Price`
- **New text**: `ecir PtinU`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1935008; Check C empty_boxes=[]; Check D before=None, after=[]

### 109. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 9 (`b_new_chars`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Unit Price`
- **New text**: `QZXJKWV—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1935008; Check C empty_boxes=[]; Check D before=None, after=['G6']

### 110. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 9 (`c_shorter`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Unit Price`
- **New text**: `Unit`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1935008; Check C empty_boxes=[]; Check D before=None, after=[]

### 111. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 9 (`d_longer`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Unit Price`
- **New text**: `Unit Price Uni`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1933632; Check C empty_boxes=[]; Check D before=None, after=[]

### 112. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 10 (`a_reorder`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Amount`
- **New text**: `tnuomA`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1936416; Check C empty_boxes=[]; Check D before=None, after=[]

### 113. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 10 (`b_new_chars`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Amount`
- **New text**: `QZXJ—’`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1936416; Check C empty_boxes=[]; Check D before=None, after=['G6']

### 114. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 10 (`c_shorter`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Amount`
- **New text**: `Amo`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1936416; Check C empty_boxes=[]; Check D before=None, after=[]

### 115. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 10 (`d_longer`)
- **Font**: /G6 AAAAAG+CourierNewPS-BoldMT (Type0Cid, 9.0pt)
- **Old text**: `Amount`
- **New text**: `Amount Amo`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["m", "o"]; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1935008; Check C empty_boxes=['m', 'o']; Check D before=None, after=[]

### 116. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 11 (`a_reorder`)
- **Font**: /G5 AAAAAF+font0000000030d011ef (Type0Cid, 9.0pt)
- **Old text**: `Item
Description`
- **New text**: `noit
pircseDmetI`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 117. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 11 (`b_new_chars`)
- **Font**: /G5 AAAAAF+font0000000030d011ef (Type0Cid, 9.0pt)
- **Old text**: `Item
Description`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAF+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 118. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 11 (`c_shorter`)
- **Font**: /G5 AAAAAF+font0000000030d011ef (Type0Cid, 9.0pt)
- **Old text**: `Item
Description`
- **New text**: `Item
Des`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 119. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 11 (`d_longer`)
- **Font**: /G5 AAAAAF+font0000000030d011ef (Type0Cid, 9.0pt)
- **Old text**: `Item
Description`
- **New text**: `Item
Description Item`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAF+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 120. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 12 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `4`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (4 identical occurrences)

### 121. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 12 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `4`
- **New text**: `4 444`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (4 identical occurrences)

### 122. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 13 (`a_reorder`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$150.00`
- **New text**: `00.051$`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 123. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 13 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$150.00`
- **New text**: `QZXJK—’`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 124. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 13 (`c_shorter`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$150.00`
- **New text**: `$15`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1935586; Check C empty_boxes=[]; Check D before=None, after=[]

### 125. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 13 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$150.00`
- **New text**: `$150.00 $15`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 126. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 14 (`a_reorder`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$600.00`
- **New text**: `00.006$`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 127. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 14 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$600.00`
- **New text**: `QZXJK—’`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 128. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 14 (`c_shorter`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$600.00`
- **New text**: `$60`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1935620; Check C empty_boxes=[]; Check D before=None, after=[]

### 129. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 14 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$600.00`
- **New text**: `$600.00 $60`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 130. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 15 (`a_reorder`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `PDF Font Engine Audit`
- **New text**: `tid uAen ignEtn oFFDP`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 131. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 15 (`b_new_chars`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `PDF Font Engine Audit`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 132. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 15 (`c_shorter`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `PDF Font Engine Audit`
- **New text**: `PDF Font E`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1931540; Check C empty_boxes=[]; Check D before=None, after=[]

### 133. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 15 (`d_longer`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `PDF Font Engine Audit`
- **New text**: `PDF Font Engine Audit PDFFo`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 134. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 16 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `1`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (7 identical occurrences)

### 135. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 16 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `1`
- **New text**: `1 111`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (7 identical occurrences)

### 136. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 17 (`a_reorder`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `00.054$`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 137. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 17 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `QZXJK—’`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 138. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 17 (`c_shorter`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `54$`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 139. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 17 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `$450.00 $45`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 140. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 18 (`a_reorder`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `00.054$`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 141. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 18 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `QZXJK—’`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 142. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 18 (`c_shorter`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `54$`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 143. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 18 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$450.00`
- **New text**: `$450.00 $45`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (2 identical occurrences)

### 144. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 19 (`a_reorder`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `CoreT`
- **New text**: `TeroC`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 145. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 19 (`b_new_chars`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `CoreT`
- **New text**: `QZXJ—`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 146. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 19 (`c_shorter`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `CoreT`
- **New text**: `Co`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1936576; Check C empty_boxes=[]; Check D before=None, after=[]

### 147. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 19 (`d_longer`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `CoreT`
- **New text**: `CoreT Cor`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 148. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 20 (`a_reorder`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `ext Re-Subsetter Module`
- **New text**: `elu doMrettesbuS -eRtxe`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 149. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 20 (`b_new_chars`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `ext Re-Subsetter Module`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 150. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 20 (`c_shorter`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `ext Re-Subsetter Module`
- **New text**: `ext Re-Subs`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1930591; Check C empty_boxes=[]; Check D before=None, after=[]

### 151. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 20 (`d_longer`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `ext Re-Subsetter Module`
- **New text**: `ext Re-Subsetter Module extRe`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 152. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 21 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `2`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (5 identical occurrences)

### 153. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 21 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `2`
- **New text**: `2 222`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text is ambiguous (5 identical occurrences)

### 154. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 22 (`a_reorder`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$125.00`
- **New text**: `00.521$`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 155. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 22 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$125.00`
- **New text**: `QZXJK—’`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 156. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 22 (`c_shorter`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$125.00`
- **New text**: `$12`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1935586; Check C empty_boxes=[]; Check D before=None, after=[]

### 157. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 22 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$125.00`
- **New text**: `$125.00 $12`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 158. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 23 (`a_reorder`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$250.00`
- **New text**: `00.052$`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 159. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 23 (`b_new_chars`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$250.00`
- **New text**: `QZXJK—’`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 160. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 23 (`c_shorter`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$250.00`
- **New text**: `$25`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1935620; Check C empty_boxes=[]; Check D before=None, after=[]

### 161. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 23 (`d_longer`)
- **Font**: /G7 AAAAAH+CourierNewPSMT (Type0Cid, 10.0pt)
- **Old text**: `$250.00`
- **New text**: `$250.00 $25`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 162. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 24 (`a_reorder`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `QA Regression Fixture Suite`
- **New text**: `et iuSerutxiF noisser geRAQ`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 163. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 24 (`b_new_chars`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `QA Regression Fixture Suite`
- **New text**: `ZXJKWV789—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 164. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 24 (`c_shorter`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `QA Regression Fixture Suite`
- **New text**: `QA Regression`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1929908; Check C empty_boxes=[]; Check D before=None, after=[]

### 165. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 24 (`d_longer`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: `QA Regression Fixture Suite`
- **New text**: `QA Regression Fixture Suite QARegr`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 166. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 25 (`a_reorder`)
- **Font**: /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid, 12.0pt)
- **Old text**: `Total Due`
- **New text**: `euDla toT`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1933496; Check C empty_boxes=[]; Check D before=None, after=[]

### 167. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 25 (`b_new_chars`)
- **Font**: /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid, 12.0pt)
- **Old text**: `Total Due`
- **New text**: `QZXJKW—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1933496; Check C empty_boxes=[]; Check D before=None, after=['G8']

### 168. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 25 (`c_shorter`)
- **Font**: /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid, 12.0pt)
- **Old text**: `Total Due`
- **New text**: `Tota`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1933496; Check C empty_boxes=[]; Check D before=None, after=[]

### 169. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 25 (`d_longer`)
- **Font**: /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid, 12.0pt)
- **Old text**: `Total Due`
- **New text**: `Total Due Tot`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1931292; Check C empty_boxes=[]; Check D before=None, after=[]

### 170. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 26 (`a_reorder`)
- **Font**: /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid, 12.0pt)
- **Old text**: `$1,300.00`
- **New text**: `00.003,1$`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1933496; Check C empty_boxes=[]; Check D before=None, after=[]

### 171. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 26 (`b_new_chars`)
- **Font**: /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid, 12.0pt)
- **Old text**: `$1,300.00`
- **New text**: `QZXJKW—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1933496; Check C empty_boxes=[]; Check D before=None, after=['G8']

### 172. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 26 (`c_shorter`)
- **Font**: /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid, 12.0pt)
- **Old text**: `$1,300.00`
- **New text**: `$1,3`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1933496; Check C empty_boxes=[]; Check D before=None, after=[]

### 173. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 26 (`d_longer`)
- **Font**: /G8 AAAAAI+CourierNewPS-BoldMT (Type0Cid, 12.0pt)
- **Old text**: `$1,300.00`
- **New text**: `$1,300.00 $1,`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["1", ","]; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1931292; Check C empty_boxes=['1', ',']; Check D before=None, after=[]

### 174. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 27 (`a_reorder`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `AUTHORIZED SIGNATORY & APPROVAL NOTES`
- **New text**: `SETONLAVOR PPA&YROTA N GISDEZIR OHTUA`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 175. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 27 (`b_new_chars`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `AUTHORIZED SIGNATORY & APPROVAL NOTES`
- **New text**: `QXJKW789?—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAD+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 176. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 27 (`c_shorter`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `AUTHORIZED SIGNATORY & APPROVAL NOTES`
- **New text**: `AUTHORIZED SIGNATO`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1930149; Check C empty_boxes=[]; Check D before=None, after=[]

### 177. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 27 (`d_longer`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `AUTHORIZED SIGNATORY & APPROVAL NOTES`
- **New text**: `AUTHORIZED SIGNATORY & APPROVAL NOTES AUTHORIZ`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 178. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 28 (`b_new_chars`)
- **Font**: /G4 AAAAAE+font0000000030d011ef (Type0Cid, 10.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAE+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 179. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 29 (`a_reorder`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `7pt legal terms: Payment due within 15 days of invoice date. Retain a signed copy for accounting audit.`
- **New text**: `.ti duagn itnuoc carofyp ocd engisa ni ateR .e tadecio vnifo syad51 n ihtiwe udtn emy aP:smretla geltp7`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 180. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 29 (`b_new_chars`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `7pt legal terms: Payment due within 15 days of invoice date. Retain a signed copy for accounting audit.`
- **New text**: `QZXJKWV89—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: font 'AAAAAD+font0000000030d011ef' is missing required glyphs and no suitable installed font was found

### 181. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 29 (`c_shorter`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `7pt legal terms: Payment due within 15 days of invoice date. Retain a signed copy for accounting audit.`
- **New text**: `7pt legal terms: Payment due within 15 days of invo`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1921104; Check C empty_boxes=[]; Check D before=None, after=[]

### 182. `fixtures/realworld/04-chrome-invoice-form.pdf` page 0 span 29 (`d_longer`)
- **Font**: /G3 AAAAAD+font0000000030d011ef (Type0Cid, 7.0pt)
- **Old text**: `7pt legal terms: Payment due within 15 days of invoice date. Retain a signed copy for accounting audit.`
- **New text**: `7pt legal terms: Payment due within 15 days of invoice date. Retain a signed copy for accounting audit. 7ptlegal`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 183. `fixtures/realworld/05-webkit-report.pdf` page 0 span 2 (`c_shorter`)
- **Font**: /TT2 AAAAAC+Georgia (TrueType, 16.0pt)
- **Old text**: `copy. Official profiles verify`
- **New text**: `copy. Official`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1919712; Check C empty_boxes=[]; Check D before=TT2, after=['TT2']

### 184. `fixtures/realworld/05-webkit-report.pdf` page 0 span 2 (`d_longer`)
- **Font**: /TT2 AAAAAC+Georgia (TrueType, 16.0pt)
- **Old text**: `copy. Official profiles verify`
- **New text**: `copy. Official profiles verify copy.Of`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: B: 39 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=39/1914624; Check C empty_boxes=[]; Check D before=TT2, after=['TT2']

### 185. `fixtures/realworld/05-webkit-report.pdf` page 0 span 5 (`a_reorder`)
- **Font**: /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.3pt)
- **Old text**: `const status = "webkit-ok"; // monospace diagnostic line`
- **New text**: `enilc itsong a idecapsonom/ /; "ko-tikbe w"=sutatst snoc`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=[]

### 186. `fixtures/realworld/05-webkit-report.pdf` page 0 span 5 (`c_shorter`)
- **Font**: /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.3pt)
- **Old text**: `const status = "webkit-ok"; // monospace diagnostic line`
- **New text**: `const status = "webkit-ok";`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=[]

### 187. `fixtures/realworld/05-webkit-report.pdf` page 0 span 5 (`d_longer`)
- **Font**: /TT3 AAAAAD+CourierNewPSMT (TrueType, 13.3pt)
- **Old text**: `const status = "webkit-ok"; // monospace diagnostic line`
- **New text**: `const status = "webkit-ok"; // monospace diagnostic line conststa`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=[]

### 188. `fixtures/realworld/06-webkit-two-column.pdf` page 0 span 6 (`b_new_chars`)
- **Font**: /TT3 AAAAAD+Georgia (TrueType, 14.0pt)
- **Old text**: `rendered by Apple WebKit PDF`
- **New text**: `QZXJV789?—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1921616; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 189. `fixtures/realworld/06-webkit-two-column.pdf` page 0 span 6 (`c_shorter`)
- **Font**: /TT3 AAAAAD+Georgia (TrueType, 14.0pt)
- **Old text**: `rendered by Apple WebKit PDF`
- **New text**: `rendered by Ap`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1921616; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 190. `fixtures/realworld/06-webkit-two-column.pdf` page 0 span 11 (`d_longer`)
- **Font**: /TT3 AAAAAD+Georgia (TrueType, 14.0pt)
- **Old text**: ` distinct horizontal origin`
- **New text**: ` distinct horizontal origin distin`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1921487; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 191. `fixtures/realworld/06-webkit-two-column.pdf` page 0 span 12 (`b_new_chars`)
- **Font**: /TT3 AAAAAD+Georgia (TrueType, 14.0pt)
- **Old text**: `for span hit-testing.`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1927851; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 192. `fixtures/realworld/07-coretext-kerned-ligatures.pdf` page 0 span 0 (`d_longer`)
- **Font**: /TT1 AAAAAB+Georgia-Bold (TrueType, 30.0pt)
- **Old text**: `CoreText Kerning & Ligatures`
- **New text**: `CoreText Kerning & Ligatures CoreTex`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 193. `fixtures/realworld/07-coretext-kerned-ligatures.pdf` page 0 span 2 (`a_reorder`)
- **Font**: /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0pt)
- **Old text**: `WIDE KERNED SUBTITLE`
- **New text**: `ELTI TBUSDE NREKEDIW`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 194. `fixtures/realworld/07-coretext-kerned-ligatures.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0pt)
- **Old text**: `WIDE KERNED SUBTITLE`
- **New text**: `QZXJV789?—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 195. `fixtures/realworld/07-coretext-kerned-ligatures.pdf` page 0 span 2 (`c_shorter`)
- **Font**: /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0pt)
- **Old text**: `WIDE KERNED SUBTITLE`
- **New text**: `WIDE KERNE`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 196. `fixtures/realworld/07-coretext-kerned-ligatures.pdf` page 0 span 2 (`d_longer`)
- **Font**: /TT3 AAAAAD+HelveticaNeue (TrueType, 15.0pt)
- **Old text**: `WIDE KERNED SUBTITLE`
- **New text**: `WIDE KERNED SUBTITLE WIDEK`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 197. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 0 (`a_reorder`)
- **Font**: /TT1 AAAAAB+HelveticaNeue-Bold (TrueType, 22.0pt)
- **Old text**: `Quartz CIDFont & Multilingual Specimen`
- **New text**: `nemice pSlaugn i litluM&tnoFD ICztrauQ`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT1, after=[]

### 198. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 0 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+HelveticaNeue-Bold (TrueType, 22.0pt)
- **Old text**: `Quartz CIDFont & Multilingual Specimen`
- **New text**: `ZXJKWV789—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: placeholder text was not unique for font TT1 (0 matches for 12 characters)

### 199. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 0 (`c_shorter`)
- **Font**: /TT1 AAAAAB+HelveticaNeue-Bold (TrueType, 22.0pt)
- **Old text**: `Quartz CIDFont & Multilingual Specimen`
- **New text**: `Quartz CIDFont & Mu`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1885014; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 200. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 0 (`d_longer`)
- **Font**: /TT1 AAAAAB+HelveticaNeue-Bold (TrueType, 22.0pt)
- **Old text**: `Quartz CIDFont & Multilingual Specimen`
- **New text**: `Quartz CIDFont & Multilingual Specimen QuartzCI`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT1, after=[]

### 201. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 1 (`a_reorder`)
- **Font**: /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.0pt)
- **Old text**: `Japanese CID sample: 東京・京都 2026年 テスト文書`
- **New text**: `書文トステ年62 02都 京・京東:el pmasD ICese napaJ`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["6", "2", "0", "2", ":", "e", "l", "p", "m", "a", "s", "D", "I", "C", "e", "s", "e", "n", "a", "p", "a", "J"]; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1896930; Check C empty_boxes=['6', '2', '0', '2', ':', 'e', 'l', 'p', 'm', 'a', 's', 'D', 'I', 'C', 'e', 's', 'e', 'n', 'a', 'p', 'a', 'J']; Check D before=None, after=[]

### 202. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 1 (`b_new_chars`)
- **Font**: /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.0pt)
- **Old text**: `Japanese CID sample: 東京・京都 2026年 テスト文書`
- **New text**: `QZXKWV789—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: could not save edited text: font parse error: CFF fonts are not supported by subsetter; use the TrueType variant (e.g. NotoSansCJKjp-Regular.ttf) instead

### 203. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 1 (`c_shorter`)
- **Font**: /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.0pt)
- **Old text**: `Japanese CID sample: 東京・京都 2026年 テスト文書`
- **New text**: `Japanese CID sample`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: C: missing ink for characters: ["J", "a", "p", "a", "n", "e", "s", "e", "C", "I", "D", "s", "a", "m", "p", "l", "e"]; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1910697; Check C empty_boxes=['J', 'a', 'p', 'a', 'n', 'e', 's', 'e', 'C', 'I', 'D', 's', 'a', 'm', 'p', 'l', 'e']; Check D before=None, after=[]

### 204. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 1 (`d_longer`)
- **Font**: /C2 AAAAAD+HiraginoSans-W3 (Type0Cid, 14.0pt)
- **Old text**: `Japanese CID sample: 東京・京都 2026年 テスト文書`
- **New text**: `Japanese CID sample: 東京・京都 2026年 テスト文書 Japanese`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 205. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 2 (`a_reorder`)
- **Font**: /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13.0pt)
- **Old text**: `Simplified Chinese: 本地原⽣PDF编辑器测试`
- **New text**: `试测器辑编FDP⽣原 地本:eseni hCdeifilpmiS`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 206. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13.0pt)
- **Old text**: `Simplified Chinese: 本地原⽣PDF编辑器测试`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: could not save edited text: font parse error: font subsetting failed: required table glyf not found

### 207. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 2 (`c_shorter`)
- **Font**: /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13.0pt)
- **Old text**: `Simplified Chinese: 本地原⽣PDF编辑器测试`
- **New text**: `Simplified Chine`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 208. `fixtures/realworld/08-coretext-cid-cjk.pdf` page 0 span 2 (`d_longer`)
- **Font**: /Ty2 AAAAAF+PingFangSC-Regular (Type1, 13.0pt)
- **Old text**: `Simplified Chinese: 本地原⽣PDF编辑器测试`
- **New text**: `Simplified Chinese: 本地原⽣PDF编辑器测试 Simplifi`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=[]

### 209. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 2 (`a_reorder`)
- **Font**: /TT3 AAAAAD+HelveticaNeue-Bold (TrueType, 11.0pt)
- **Old text**: `Representative Name:`
- **New text**: `:emaNevitatnes erpeR`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=[]

### 210. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /TT3 AAAAAD+HelveticaNeue-Bold (TrueType, 11.0pt)
- **Old text**: `Representative Name:`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: placeholder text was not unique for font TT3 (0 matches for 12 characters)

### 211. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 2 (`c_shorter`)
- **Font**: /TT3 AAAAAD+HelveticaNeue-Bold (TrueType, 11.0pt)
- **Old text**: `Representative Name:`
- **New text**: `Representa`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1929862; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 212. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 2 (`d_longer`)
- **Font**: /TT3 AAAAAD+HelveticaNeue-Bold (TrueType, 11.0pt)
- **Old text**: `Representative Name:`
- **New text**: `Representative Name: Repre`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=[]

### 213. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 3 (`a_reorder`)
- **Font**: /TT3 AAAAAD+HelveticaNeue-Bold (TrueType, 11.0pt)
- **Old text**: `Contact Email:`
- **New text**: `:liamEt catnoC`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=[]

### 214. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 3 (`b_new_chars`)
- **Font**: /TT3 AAAAAD+HelveticaNeue-Bold (TrueType, 11.0pt)
- **Old text**: `Contact Email:`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: placeholder text was not unique for font TT3 (0 matches for 12 characters)

### 215. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 3 (`c_shorter`)
- **Font**: /TT3 AAAAAD+HelveticaNeue-Bold (TrueType, 11.0pt)
- **Old text**: `Contact Email:`
- **New text**: `Contact`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1932748; Check C empty_boxes=[]; Check D before=TT3, after=['TT3']

### 216. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 3 (`d_longer`)
- **Font**: /TT3 AAAAAD+HelveticaNeue-Bold (TrueType, 11.0pt)
- **Old text**: `Contact Email:`
- **New text**: `Contact Email: Con`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT3, after=[]

### 217. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 4 (`b_new_chars`)
- **Font**: /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `Accept o`
- **New text**: `QZXJKW—’`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1934172; Check C empty_boxes=[]; Check D before=TT4, after=['TT4']

### 218. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 4 (`c_shorter`)
- **Font**: /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `Accept o`
- **New text**: `Acce`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1935252; Check C empty_boxes=[]; Check D before=TT4, after=['TT4']

### 219. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 4 (`d_longer`)
- **Font**: /TT4 AAAAAE+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `Accept o`
- **New text**: `Accept o Acc`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1933668; Check C empty_boxes=[]; Check D before=TT4, after=['TT4']

### 220. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 5 (`a_reorder`)
- **Font**: /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `ffl`
- **New text**: `lff`
- **Outcome**: pres=False, resub=False, sub=2 (HelveticaNeue)
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=['HR0']

### 221. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 5 (`b_new_chars`)
- **Font**: /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `ffl`
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: could not re-subset the original TrueType font: char 'x' not found in font 'TT6' ToUnicode mapping; font may be subsetted

### 222. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 5 (`c_shorter`)
- **Font**: /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `ffl`
- **New text**: `fl`
- **Outcome**: pres=False, resub=False, sub=2 (HelveticaNeue)
- **Reason**: A: old text not found in before.pdf page 0; B: could not locate PDFSelection for old or new text; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=None, after=['HR0']

### 223. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 0 span 5 (`d_longer`)
- **Font**: /TT6 AAAAAG+HelveticaNeue (TrueType, 11.0pt)
- **Old text**: `ffl`
- **New text**: `ffl ffl`
- **Outcome**: edit_err
- **Reason**: edit_span: could not re-subset the original TrueType font: char 'x' not found in font 'TT6' ToUnicode mapping; font may be subsetted

### 224. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 2 (`a_reorder`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `fi`
- **New text**: `if`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; C: missing ink for characters: ["f"]; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1937919; Check C empty_boxes=['f']; Check D before=None, after=['TT8']

### 225. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 2 (`b_new_chars`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `fi`
- **New text**: `QZX—`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1935618; Check C empty_boxes=[]; Check D before=None, after=['TT8']

### 226. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 2 (`c_shorter`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `fi`
- **New text**: `f`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; C: missing ink for characters: ["f"]; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=0/1937919; Check C empty_boxes=['f']; Check D before=None, after=['TT8']

### 227. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 2 (`d_longer`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `fi`
- **New text**: `fi fif`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: 13 pixels changed outside edited span union bbox; C: missing ink for characters: ["f", "f"]; D: could not find old text in before.pdf content stream
- **Details**: Check B outside_changed=13/1937724; Check C empty_boxes=['f', 'f']; Check D before=None, after=['TT8']

### 228. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 3 (`b_new_chars`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `Milestone 1: Parser and decoder veri`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1923021; Check C empty_boxes=[]; Check D before=TT8, after=['TT8']

### 229. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 3 (`c_shorter`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `Milestone 1: Parser and decoder veri`
- **New text**: `Milestone 1: Parse`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1923021; Check C empty_boxes=[]; Check D before=TT8, after=['TT8']

### 230. `fixtures/realworld/09-pdfkit-contract-rotated.pdf` page 1 span 3 (`d_longer`)
- **Font**: /TT8 AAAAAI+HelveticaNeue (TrueType, 12.0pt)
- **Old text**: `Milestone 1: Parser and decoder veri`
- **New text**: `Milestone 1: Parser and decoder veri Mileston`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1919199; Check C empty_boxes=[]; Check D before=TT8, after=['TT8']

### 231. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 0 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: `Folio Plain-Text Memorandum (textutil + cupsfilter)Prepared locally on macOS usi`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: placeholder text was not unique for font TT1 (9277 matches for 12 characters)

### 232. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 0 (`c_shorter`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: `Folio Plain-Text Memorandum (textutil + cupsfilter)Prepared locally on macOS usi`
- **New text**: `Folio Plain-Text Memorandum (textutil +`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1807397; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 233. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 0 (`d_longer`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: `Folio Plain-Text Memorandum (textutil + cupsfilter)Prepared locally on macOS usi`
- **New text**: `Folio Plain-Text Memorandum (textutil + cupsfilter)Prepared locally on macOS usi FolioPla`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 234. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 1 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: `ng textutil -convert txt piped through cupsfilter (cgtexttopdf).Line 1: Embedded`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: placeholder text was not unique for font TT1 (9277 matches for 12 characters)

### 235. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 1 (`d_longer`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: `ng textutil -convert txt piped through cupsfilter (cgtexttopdf).Line 1: Embedded`
- **New text**: `ng textutil -convert txt piped through cupsfilter (cgtexttopdf).Line 1: Embedded ngtextut`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 236. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ` subset Monaco text produced by Apple cgtexttopdf.Line 2: Editing any line here`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: placeholder text was not unique for font TT1 (9277 matches for 12 characters)

### 237. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 2 (`c_shorter`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ` subset Monaco text produced by Apple cgtexttopdf.Line 2: Editing any line here`
- **New text**: `subset Monaco text produced by Apple c`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement
- **Details**: Check B outside_changed=0/1804233; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 238. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 2 (`d_longer`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ` subset Monaco text produced by Apple cgtexttopdf.Line 2: Editing any line here`
- **New text**: ` subset Monaco text produced by Apple cgtexttopdf.Line 2: Editing any line here subsetMo`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT1, after=['TT1']

### 239. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 3 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: `should preserve the Monaco TrueType resource.Line 3: End of memorandum.`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: placeholder text was not unique for font TT1 (9277 matches for 12 characters)

### 240. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 4 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 241. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 5 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 242. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 6 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 243. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 7 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 244. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 8 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 245. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 9 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 246. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 10 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 247. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 11 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 248. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 12 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 249. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 13 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 250. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 14 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 251. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 15 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 252. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 16 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 253. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 17 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 254. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 18 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 255. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 19 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 256. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 20 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 257. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 21 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 258. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 22 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 259. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 23 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 260. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 24 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 261. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 25 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 262. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 26 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 263. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 27 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 264. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 28 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 265. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 29 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 266. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 30 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 267. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 31 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 268. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 32 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 269. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 33 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 270. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 34 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 271. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 35 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 272. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 36 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 273. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 37 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 274. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 38 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 275. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 39 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 276. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 40 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 277. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 41 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 278. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 42 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 279. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 43 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 280. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 44 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 281. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 45 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 282. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 46 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 283. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 47 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 284. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 48 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 285. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 49 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 286. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 50 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 287. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 51 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 288. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 52 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 289. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 53 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 290. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 54 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 291. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 55 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 292. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 56 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 293. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 57 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 294. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 58 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 295. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 59 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 296. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 60 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 297. `fixtures/realworld/10-textutil-cupsfilter.pdf` page 0 span 61 (`b_new_chars`)
- **Font**: /TT1 AAAAAB+Monaco (TrueType, 12.0pt)
- **Old text**: ``
- **New text**: `QZX—`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 298. `fixtures/realworld/11-appkit-print-op.pdf` page 0 span 1 (`d_longer`)
- **Font**: /TT2 AAAAAC+Georgia (TrueType, 12.0pt)
- **Old text**: `This document was rendered through NSTextView and NSPrintOperation.pdfOperation,`
- **New text**: `This document was rendered through NSTextView and NSPrintOperation.pdfOperation, Thisdocu`
- **Outcome**: pres=True, resub=False, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=TT2, after=['TT2']

### 299. `fixtures/realworld/11-appkit-print-op.pdf` page 0 span 5 (`a_reorder`)
- **Font**: /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0pt)
- **Old text**: `7pt fine print generated via AppKit NSPrintOperation.`
- **New text**: `.no itar epOtn irPSNtiKp pAa ivdeta renegtnirpeniftp7`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be matched in its content stream

### 300. `fixtures/realworld/11-appkit-print-op.pdf` page 0 span 5 (`b_new_chars`)
- **Font**: /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0pt)
- **Old text**: `7pt fine print generated via AppKit NSPrintOperation.`
- **New text**: `QZXJWV89?—’€`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be re-subset uniquely (0 matches)

### 301. `fixtures/realworld/11-appkit-print-op.pdf` page 0 span 5 (`c_shorter`)
- **Font**: /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0pt)
- **Old text**: `7pt fine print generated via AppKit NSPrintOperation.`
- **New text**: `7pt fine print generated v`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be matched in its content stream

### 302. `fixtures/realworld/11-appkit-print-op.pdf` page 0 span 5 (`d_longer`)
- **Font**: /TT5 AAAAAF+HelveticaNeue (TrueType, 7.0pt)
- **Old text**: `7pt fine print generated via AppKit NSPrintOperation.`
- **New text**: `7pt fine print generated via AppKit NSPrintOperation. 7ptfinep`
- **Outcome**: edit_err
- **Reason**: edit_span: the selected text could not be matched in its content stream

### 303. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 0 (`b_new_chars`)
- **Font**: /F1 KLMNOP+Georgia-Bold (Type0Cid, 24.0pt)
- **Old text**: `STATEMENT #INV-904`
- **New text**: `QZXJKW78?—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: 5285 pixels changed outside edited span union bbox
- **Details**: Check B outside_changed=5285/1899678; Check C empty_boxes=[]; Check D before=F1, after=['F1']

### 304. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 1 (`b_new_chars`)
- **Font**: /F2 QRSTUV+Georgia (Type0Cid, 12.0pt)
- **Old text**: `Client: Cascade Typography Labs`
- **New text**: `QZXJKWV78—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F2, after=[]

### 305. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 2 (`b_new_chars`)
- **Font**: /F2 QRSTUV+Georgia (Type0Cid, 12.0pt)
- **Old text**: `Line Item A — Subset Font Engineering`
- **New text**: `QZXJKWV78’€–`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F2, after=[]

### 306. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 4 (`b_new_chars`)
- **Font**: /F2 QRSTUV+Georgia (Type0Cid, 12.0pt)
- **Old text**: `Line Item B — Kerned PDF Output`
- **New text**: `QZXJWV789’€–`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F2, after=[]

### 307. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 6 (`b_new_chars`)
- **Font**: /F1 KLMNOP+Georgia-Bold (Type0Cid, 14.0pt)
- **Old text**: `TOTAL DUE: $1,840.00`
- **New text**: `QZXJKWV79—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F1, after=[]

### 308. `fixtures/realworld/12-cid2-type0-invoice.pdf` page 0 span 8 (`b_new_chars`)
- **Font**: /F2 QRSTUV+Georgia (Type0Cid, 7.0pt)
- **Old text**: `7pt note: Generated with 2-byte CIDFontType2 Identity-H and TJ kerning.`
- **New text**: `QZXKWV89?—’€`
- **Outcome**: pres=True, resub=True, sub=0
- **Reason**: A: after page text differs from expected replacement; B: could not locate PDFSelection for old or new text; C: new text selection not found on after page; D: new text is not drawn in after.pdf page content stream (e.g., drawn by an annotation)
- **Details**: Check B outside_changed=-1/0; Check C empty_boxes=[]; Check D before=F2, after=[]
