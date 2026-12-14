# `fixtures/realworld/` Real-World PDF Corpus Manifest

12 real-world PDFs produced locally on macOS using 6 distinct producers (Google Chrome Headless/Skia, Apple Safari/WebKit `WKWebView.createPDF`, Swift `CGPDFContext`/CoreText, Apple PDFKit, AppKit `NSPrintOperation`, `textutil` + `cupsfilter`, plus Python stdlib TTF-subsetted `Type0/CIDFontType2`).

Re-inspect all fonts at any time with:

```zsh
python3 -I scripts/fontcheck.py fixtures/realworld/*.pdf
```

---

## Summary Matrix

| File | Producer | Pages | Key Features Exercised |
|---|---|---|---|
| `01-chrome-article.pdf` | Chrome Headless 157 (Skia) | 2 | `Type0/CIDFontType2` `Identity-H`, 26pt heading, bold/italic/mono, coloured callout, 7pt footer, multi-page |
| `02-chrome-two-column.pdf` | Chrome Headless 157 (Skia) | 1 | 2-column CSS grid, `TJ` kerning (`T wo-Column`), monospace, 7pt footer |
| `03-chrome-ligatures-kerning.pdf` | Chrome Headless 157 (Skia) | 1 | `fi`/`fl`/`ffi`/`ffl` ligatures, pairwise kerning, 30pt heading, wide letter-spacing, 7pt caption |
| `04-chrome-invoice-form.pdf` | Chrome Headless + PDFKit | 1 | Form-heavy invoice, 4 AcroForm widgets (3 text + 1 checkbox), `font0000000030d011ef` Skia/PDFKit rewrite, right-aligned monospace numbers, 7pt terms |
| `05-webkit-report.pdf` | Safari / WebKit (`WKWebView.createPDF`) | 1 | Variable `.SFNS-Regular_wdth_opsz...` system font, Georgia, Courier New, 26pt heading, ligatures, 7pt caption |
| `06-webkit-two-column.pdf` | Safari / WebKit (`WKWebView.createPDF`) | 1 | WebKit 2-column grid, bold, italic, coloured headings, 7pt footnote |
| `07-coretext-kerned-ligatures.pdf` | Swift `CGPDFContext` + CoreText | 1 | Explicit `.kern` (`+2.5`, `-0.6`), `.ligature: 1`, 30pt heading, 7pt Courier New, coloured text |
| `08-coretext-cid-cjk.pdf` | Swift `CGPDFContext` + CoreText | 1 | `Type0/CIDFontType0` (`AppleSDGothicNeo-Regular`, `HiraginoSans-W3`), `Type1` `CustomDict` (`PingFangSC-Regular`), Hangul/Kanji/Hanzi |
| `09-pdfkit-contract-rotated.pdf` | Swift Quartz + PDFKit | 2 | 3 AcroForm widgets (2 text + 1 checkbox) on Page 1, `/TT6` `ToUnicode=True`, `/Rotate 90` Appendix on Page 2 |
| `10-textutil-cupsfilter.pdf` | `textutil` + `cupsfilter` (`cgtexttopdf`) | 1 | Plain-text pipeline emitting subset `Monaco` TrueType |
| `11-appkit-print-op.pdf` | AppKit `NSTextView` + `NSPrintOperation` | 1 | RTF rendered via macOS Print-to-PDF (`NSPrintOperation.pdfOperation`), 24pt heading, 7pt fine print, italic, coloured mono |
| `12-cid2-type0-invoice.pdf` | Python stdlib + TTF subsetter | 1 | Multi-font `Type0/CIDFontType2` `Identity-H` (`Georgia-Bold`, `Georgia`, `CourierNewPSMT`), `TJ` kerning array (`-40`), 24pt heading, 7pt footer |

---

## Per-File Font Inventory (`scripts/fontcheck.py`)

### `01-chrome-article.pdf`
- **Page 1**:
  - `/F4` `AAAAAA+HelveticaNeue-Bold` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F5` `BAAAAA+Georgia-Italic` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F6` `CAAAAA+Georgia` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F7` `DAAAAA+Georgia-Bold` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F8` `EAAAAA+HelveticaNeue-Bold` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F9` `FAAAAA+CourierNewPSMT` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F10` `GAAAAA+Georgia` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
- **Page 2**:
  - `/F6` `CAAAAA+Georgia`, `/F8` `EAAAAA+HelveticaNeue-Bold`, `/F10` `GAAAAA+Georgia` (all `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`)

### `02-chrome-two-column.pdf`
- **Page 1**:
  - `/F4` `AAAAAA+HelveticaNeue-Bold` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F5` `BAAAAA+Georgia-Bold` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F6` `CAAAAA+HelveticaNeue` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F7` `DAAAAA+CourierNewPSMT` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F8` `EAAAAA+HelveticaNeue` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`

### `03-chrome-ligatures-kerning.pdf`
- **Page 1**:
  - `/F4` `AAAAAA+Georgia-Bold` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F5` `BAAAAA+Georgia` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F6` `CAAAAA+Georgia-Italic` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F7` `DAAAAA+HelveticaNeue` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F8` `EAAAAA+HelveticaNeue` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F9` `FAAAAA+Georgia` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`

### `04-chrome-invoice-form.pdf`
- **Page 1** (4 AcroForm annotations: `client_name`, `po_number`, `approver_note`, `tax_exempt`):
  - `/G1` `AAAAAB+font0000000030d011ef` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/G2` `AAAAAC+font0000000030d011ef` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/G3` `AAAAAD+font0000000030d011ef` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/G4` `AAAAAE+font0000000030d011ef` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/G5` `AAAAAF+font0000000030d011ef` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/G6` `AAAAAG+CourierNewPS-BoldMT` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/G7` `AAAAAH+CourierNewPSMT` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/G8` `AAAAAI+CourierNewPS-BoldMT` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`

### `05-webkit-report.pdf`
- **Page 1**:
  - `/TT1` `AAAAAB+.SFNS-Regular_wdth_opsz22AAA6_GRAD_wght2BC0000` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT2` `AAAAAC+Georgia` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT3` `AAAAAD+CourierNewPSMT` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT4` `AAAAAE+.SFNS-Regular_wdth_opsz110000_GRAD_wght` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`

### `06-webkit-two-column.pdf`
- **Page 1**:
  - `/TT1` `AAAAAB+HelveticaNeue-Bold` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT2` `AAAAAC+Georgia-Bold` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT3` `AAAAAD+Georgia` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT4` `AAAAAE+Georgia-Italic` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`

### `07-coretext-kerned-ligatures.pdf`
- **Page 1**:
  - `/TT1` `AAAAAB+Georgia-Bold` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT2` `AAAAAC+Georgia` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT3` `AAAAAD+HelveticaNeue` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT4` `AAAAAE+CourierNewPSMT` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`

### `08-coretext-cid-cjk.pdf`
- **Page 1**:
  - `/C1` `AAAAAC+AppleSDGothicNeo-Regular` — `Type0/CIDFontType0`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/C2` `AAAAAD+HiraginoSans-W3` — `Type0/CIDFontType0`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT1` `AAAAAB+HelveticaNeue-Bold` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/Ty2` `AAAAAF+PingFangSC-Regular` — `Type1`, `CustomDict`, `embedded=True`, `subset=True`, `ToUnicode=True`

### `09-pdfkit-contract-rotated.pdf`
- **Page 1** (3 AcroForm annotations: `rep_name`, `rep_email`, `accept_terms`):
  - `/TT1` `AAAAAB+Georgia-Bold` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT2` `AAAAAC+Georgia` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT3` `AAAAAD+HelveticaNeue-Bold` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT4` `AAAAAE+HelveticaNeue` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT6` `AAAAAG+HelveticaNeue` — `TrueType`, `-`, `embedded=True`, `subset=True`, `ToUnicode=True`
- **Page 2 (Rotate 90)**:
  - `/TT7` `AAAAAH+Georgia-Bold` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT8` `AAAAAI+HelveticaNeue` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`

### `10-textutil-cupsfilter.pdf`
- **Page 1**:
  - `/TT1` `AAAAAB+Monaco` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`

### `11-appkit-print-op.pdf`
- **Page 1**:
  - `/TT1` `AAAAAB+HelveticaNeue-Bold` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT2` `AAAAAC+Georgia` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT3` `AAAAAD+Georgia-Italic` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT4` `AAAAAE+CourierNewPSMT` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`
  - `/TT5` `AAAAAF+HelveticaNeue` — `TrueType`, `MacRomanEncoding`, `embedded=True`, `subset=True`, `ToUnicode=False`

### `12-cid2-type0-invoice.pdf`
- **Page 1**:
  - `/F1` `KLMNOP+Georgia-Bold` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F2` `QRSTUV+Georgia` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
  - `/F3` `WXYZAB+CourierNewPSMT` — `Type0/CIDFontType2`, `Identity-H`, `embedded=True`, `subset=True`, `ToUnicode=True`
