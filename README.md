# Folio

Folio is a native, offline PDF editor and batch converter for macOS built in Rust with **GPUI** and **Apple PDFKit**. Every operation runs locally on your Mac with no network requests, accounts, or telemetry.

## Features

### Home Screen
- **Quick Open & Drag-and-Drop**: Drop a PDF onto the hero zone or click **Open PDF** to launch straight into the editor.
- **Recent Files**: Tracks recently opened PDFs in `~/Library/Application Support/Folio/recent.json` with quick open, Finder reveal, and cleanup controls.
- **16-Tool Grid**: Grouped into **Edit & Sign**, **Convert**, and **Organize & Optimize**; clicking opens the tool, and dropping files onto a card opens the tool pre-filled.

### PDF Editor & Sign
- **Text & Annotations**: Click existing text lines to edit (whiteout + replacement text), add text boxes, highlight, draw freehand ink, place rectangles/ellipses/lines, whiteout regions, and insert PNG/JPEG images.
- **Signatures**: Draw a signature with the mouse or type your name to stamp a signature onto any page.
- **Form Fields**: Add fillable AcroForm text fields and checkboxes.
- **Page Management**: Thumbnail sidebar to jump to pages, rotate, delete, insert blank pages, and reorder pages.
- **Workflow**: Zoom (`Cmd+=` / `Cmd+-`), Undo/Redo (`Cmd+Z` / `Cmd+Shift+Z`), Save (`Cmd+S`), Save As (`Cmd+Shift+S`), and unsaved-changes guard.

### Batch Tools & Conversions
- **Organize & Optimize**:
  - **Merge PDF** — Combine multiple PDFs in custom order.
  - **Split PDF** — Split every page, every N pages, or by custom page ranges.
  - **Rotate PDF** — Rotate all or selected pages by 90°, 180°, or 270°.
  - **Compress PDF** — Reduce file size (`Low`, `Medium`, `High`) with before/after size reporting.
  - **Watermark PDF** — Stamp text across every page with configurable size, angle, opacity, and color.
- **Convert**:
  - **PDF to Word** (`.docx`)
  - **Word to PDF** (`.docx`, `.doc`, `.rtf`, `.txt`, `.odt`, `.html`)
  - **PowerPoint to PDF** (`.pptx`, `.ppt`, `.odp`)
  - **Excel to PDF** (`.xlsx`, `.xls`, `.ods`, `.csv`)
  - **PDF to JPG** / **PDF to PNG** (configurable render scale 1×–4×)
  - **JPG to PDF** / **PNG to PDF** / **TIFF to PDF** (supports multi-file ordering and multi-page TIFF)

All batch jobs run on a background thread and finish with **Reveal in Finder** and **Open in Folio** (for PDF outputs).

## Build & Run

Requires macOS (13.0+) and a Rust toolchain (Rust 2024 edition). If using Homebrew `rustup`:

```zsh
export PATH=/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH
```

### Run from source
```zsh
cargo run -p folio-app
```

You can also open a PDF directly from the command line:
```zsh
cargo run -p folio-app -- path/to/file.pdf
cargo run -p folio-app -- --sign path/to/file.pdf
```

### Build & Test
```zsh
cargo build
cargo test -p folio-core
cargo test -p folio-app
```

### Package `Folio.app`
```zsh
scripts/bundle.sh          # builds release target/Folio.app
scripts/bundle.sh debug    # builds debug target/Folio.app
```

## Architecture

- **`crates/folio-core`** — PDF engine exposing `model`, `document::PdfDocument`, `ops`, and `convert`. Backed by Apple PDFKit via `objc2` (`objc2-pdf-kit`, `objc2-foundation`, `objc2-app-kit`, `objc2-core-graphics`) alongside pure-Rust helpers (`lopdf`, `docx-rs`, `image`).
- **`crates/folio-app`** — Native GPUI desktop application (`gpui-pre` 0.3.16 + `gpui-component` 0.13.0):
  - `src/app.rs` — `FolioApp` root view and screen navigation (`Home`, `Editor`, `Tool`).
  - `src/home.rs` — `HomeView` hero drop zone, recent files store, and 16-tool grid.
  - `src/editor/` — `EditorView` PDF canvas, annotation overlays, thumbnails, and signature dialog.
  - `src/tools/` — `ToolView`, tool options/parsers, and background runner for all batch tools.

## Known Limits

- **macOS only**: Relies on Apple PDFKit and macOS system utilities.
- **PowerPoint & Excel to PDF**: Requires **LibreOffice** (`soffice` on `PATH` or installed at `/Applications/LibreOffice.app`). Without LibreOffice, those tools surface an `Unsupported` error hinting to install it.
- **Word / Text to PDF**: Uses macOS `textutil` and `cupsfilter`.
- **PDF to Word**: Exports extracted text flow into `.docx` paragraphs (with page breaks between pages); complex multi-column layouts and embedded graphics are not preserved.

## Install

Download `Folio.dmg` from the [latest release](https://github.com/Akash-Kumar-S5/folio/releases/latest), open it and drag Folio into Applications.
The app is ad-hoc signed, not notarized: on first launch right-click Folio → Open (or allow it in System Settings → Privacy & Security).

Build from source with `scripts/release.sh` (needs Rust and Xcode command-line tools on macOS).

## Licence

MIT, see [LICENSE](LICENSE).
