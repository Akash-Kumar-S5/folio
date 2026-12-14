# `fixtures/fonts/` Font Corpus Manifest

Test corpus for Priority 1 (in-place PDF text editing in original fonts). Inspect font resources on any PDF with:

```zsh
python3 -I scripts/fontcheck.py fixtures/fonts/*.pdf
```

---

## 1. `quartz-mixed.pdf`

- **Kind**: macOS Quartz (`CGContext` PDF + CoreText `CTLineDraw`), 1 page (`612 × 792`, `Rotate 0`)
- **Covers**: Embedded subset TrueType fonts in Georgia, Helvetica Neue, and Courier New; regular, bold, italic, and coloured lines.
- **Fonts (Page 1)**:

| Resource | BaseFont | Subset Prefix | Subtype | Encoding | Embedded | ToUnicode |
|---|---|---|---|---|---|---|
| `/TT1` | `AAAAAB+Georgia-Bold` | `AAAAAB` | `TrueType` | `MacRomanEncoding` | Yes | No |
| `/TT2` | `AAAAAC+Georgia` | `AAAAAC` | `TrueType` | `MacRomanEncoding` | Yes | No |
| `/TT3` | `AAAAAD+Georgia-Italic` | `AAAAAD` | `TrueType` | `MacRomanEncoding` | Yes | No |
| `/TT4` | `AAAAAE+HelveticaNeue` | `AAAAAE` | `TrueType` | `MacRomanEncoding` | Yes | No |
| `/TT5` | `AAAAAF+HelveticaNeue-Bold` | `AAAAAF` | `TrueType` | `MacRomanEncoding` | Yes | No |
| `/TT6` | `AAAAAG+CourierNewPSMT` | `AAAAAG` | `TrueType` | `MacRomanEncoding` | Yes | No |
| `/TT7` | `AAAAAH+HelveticaNeue-Italic` | `AAAAAH` | `TrueType` | `MacRomanEncoding` | Yes | No |

- **Exact line strings**:
  1. `Folio Font Specimen` (`/TT1`, Georgia-Bold 22 pt, black)
  2. `Regular Georgia serif line for editing.` (`/TT2`, Georgia 13 pt, black)
  3. `Italic Georgia note with subtle emphasis.` (`/TT3`, Georgia-Italic 13 pt, black)
  4. `Helvetica Neue clean sans-serif body text.` (`/TT4`, HelveticaNeue 13 pt, black)
  5. `Helvetica Neue Bold section label.` (`/TT5`, HelveticaNeue-Bold 13 pt, black)
  6. `Courier New monospace code sample: let x = 42;` (`/TT6`, CourierNewPSMT 12 pt, black)
  7. `Coloured crimson notice in Georgia Bold.` (`/TT1`, Georgia-Bold 13 pt, sRGB `(0.71, 0.14, 0.09)`)
  8. `Coloured teal caption in Helvetica Neue.` (`/TT7`, HelveticaNeue-Italic 12 pt, sRGB `(0.06, 0.46, 0.43)`)

---

## 2. `type0-identity.pdf`

- **Kind**: Type0 composite font with `CIDFontType2` and `Identity-H` encoding, 1 page (`612 × 792`, `Rotate 0`)
- **Covers**: 2-byte glyph IDs (`CIDToGIDMap /Identity`), `/ToUnicode` CMap, `/W` widths array, and an embedded TrueType subset (`/FontFile2` from `/System/Library/Fonts/Supplemental/Georgia.ttf`, unused glyphs zeroed so missing-glyph re-subsetting can be tested).
- **Fonts (Page 1)**:

| Resource | BaseFont | Subset Prefix | Subtype | Encoding | Embedded | ToUnicode |
|---|---|---|---|---|---|---|
| `/F1` | `ABCDEF+Georgia` | `ABCDEF` | `Type0/CIDFontType2` | `Identity-H` | Yes | Yes |

- **Exact line strings**:
  1. `Type0 CIDFontType2 Identity-H Specimen` (`18 pt`, RGB `(0.08, 0.09, 0.11)`)
  2. `Subset Georgia with 2-byte glyph IDs and ToUnicode.` (`13 pt`, black)
  3. `Budget €420.00 — Approved ∑ (Phase α–β)` (`13 pt`, black)
  4. `Coloured Identity-H line in deep teal.` (`13 pt`, RGB `(0.06, 0.46, 0.43)`)

---

## 3. `std14-helvetica.pdf`

- **Kind**: Hand-written raw PDF 1.4 (`%PDF-1.4`), 1 page (`612 × 792`, `Rotate 0`)
- **Covers**: Standard-14 non-embedded `Type1` Helvetica fonts using `WinAnsiEncoding` (no `/FontDescriptor`, no `/FontFile*`).
- **Fonts (Page 1)**:

| Resource | BaseFont | Subset Prefix | Subtype | Encoding | Embedded | ToUnicode |
|---|---|---|---|---|---|---|
| `/F1` | `Helvetica` | — | `Type1` | `WinAnsiEncoding` | No | No |
| `/F2` | `Helvetica-Bold` | — | `Type1` | `WinAnsiEncoding` | No | No |
| `/F3` | `Helvetica-Oblique` | — | `Type1` | `WinAnsiEncoding` | No | No |

- **Exact line strings**:
  1. `Standard-14 Helvetica Heading` (`/F1`, Helvetica 20 pt, RGB `(0.12, 0.14, 0.16)`)
  2. `Plain Helvetica body line without embedded font data.` (`/F1`, Helvetica 13 pt, black)
  3. `Helvetica Bold non-embedded line for style testing.` (`/F2`, Helvetica-Bold 13 pt, black)
  4. `Coloured Helvetica Oblique line in WinAnsi encoding.` (`/F3`, Helvetica-Oblique 13 pt, RGB `(0.06, 0.46, 0.43)`)

---

## 4. `rotated-90.pdf`

- **Kind**: macOS Quartz + PDFKit `/Rotate 90`, 1 page (`MediaBox 612 × 792`, `Rotate 90`)
- **Covers**: Page rotation coordinate mapping (`displayed` top-left points vs PDF user space) with embedded subset TrueType fonts.
- **Fonts (Page 1)**:

| Resource | BaseFont | Subset Prefix | Subtype | Encoding | Embedded | ToUnicode |
|---|---|---|---|---|---|---|
| `/TT1` | `AAAAAB+Georgia-Bold` | `AAAAAB` | `TrueType` | `MacRomanEncoding` | Yes | No |
| `/TT2` | `AAAAAC+HelveticaNeue` | `AAAAAC` | `TrueType` | `MacRomanEncoding` | Yes | No |
| `/TT3` | `AAAAAD+CourierNewPSMT` | `AAAAAD` | `TrueType` | `MacRomanEncoding` | Yes | No |

- **Exact line strings**:
  1. `Rotated Page Heading (90 deg)` (`/TT1`, Georgia-Bold 20 pt, black)
  2. `First line on rotated page in Helvetica Neue.` (`/TT2`, HelveticaNeue 13 pt, black)
  3. `Second line on rotated page in Courier New.` (`/TT3`, CourierNewPSMT 12 pt, black)

---

## 5. `multiline-paragraph.pdf`

- **Kind**: macOS Quartz (`CTFramesetter` wrapped paragraph), 1 page (`612 × 792`, `Rotate 0`)
- **Covers**: Multi-line paragraph layout where each wrapped line is drawn in the same font at distinct baselines, testing single-line edit isolation without disturbing neighbouring lines.
- **Fonts (Page 1)**:

| Resource | BaseFont | Subset Prefix | Subtype | Encoding | Embedded | ToUnicode |
|---|---|---|---|---|---|---|
| `/TT1` | `AAAAAB+Georgia-Bold` | `AAAAAB` | `TrueType` | `MacRomanEncoding` | Yes | No |
| `/TT2` | `AAAAAC+Georgia` | `AAAAAC` | `TrueType` | `MacRomanEncoding` | Yes | No |

- **Exact line strings**:
  1. `Multi-Line Paragraph Sample` (`/TT1`, Georgia-Bold 18 pt, black)
  2. `Folio edits existing PDF lines directly inside the page content stream while` (`/TT2`, Georgia 13 pt, black)
  3. `keeping the original font, point size, colour, and baseline intact. Each wrapped` (`/TT2`, Georgia 13 pt, black)
  4. `line below sits at its own vertical coordinate so click-to-edit targets one line` (`/TT2`, Georgia 13 pt, black)
  5. `cleanly without disturbing neighbouring lines in the paragraph.` (`/TT2`, Georgia 13 pt, black)
