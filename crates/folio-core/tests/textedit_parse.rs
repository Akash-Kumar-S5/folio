//! P3 — parse & decode robustness for `PdfDocument::text_spans`.
//!
//! Every PDF here is built in the test with lopdf so the tricky structure is
//! explicit. Each test checks two things:
//!   1. the fixture is sane: PDFKit (`page_text`) extracts the expected text;
//!   2. `text_spans` decodes the same text, at the right place and size.
//!
//! Written before the textedit split as failing tests; implementation lands
//! in `textedit/parse.rs` and `textedit/decode.rs`.

use folio_core::{PdfDocument, textedit::FontKind, textedit::TextSpan};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};

const PAGE_H: f32 = 792.0;

// ---------------------------------------------------------------- builders

struct Builder {
    doc: Document,
    pages_id: ObjectId,
}

impl Builder {
    fn new(version: &str) -> Self {
        let mut doc = Document::with_version(version);
        let pages_id = doc.new_object_id();
        Self { doc, pages_id }
    }

    fn helvetica(&mut self) -> ObjectId {
        self.doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
            "Encoding" => "WinAnsiEncoding",
        })
    }

    fn stream(&mut self, dict: Dictionary, content: &str) -> ObjectId {
        self.doc
            .add_object(Stream::new(dict, content.as_bytes().to_vec()))
    }

    /// Add one page; `contents` is one or more content streams.
    fn page(&mut self, resources: Dictionary, contents: &[&str]) -> ObjectId {
        let ids: Vec<Object> = contents
            .iter()
            .map(|c| Object::Reference(self.stream(Dictionary::new(), c)))
            .collect();
        let contents = if ids.len() == 1 {
            ids[0].clone()
        } else {
            Object::Array(ids)
        };
        let resources_id = self.doc.add_object(resources);
        self.doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => self.pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => resources_id,
            "Contents" => contents,
        })
    }

    fn finish(mut self, pages: &[ObjectId]) -> Document {
        let kids: Vec<Object> = pages.iter().map(|id| Object::Reference(*id)).collect();
        self.doc.objects.insert(
            self.pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => kids,
                "Count" => pages.len() as i64,
            }),
        );
        let catalog = self.doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => self.pages_id,
        });
        self.doc.trailer.set("Root", catalog);
        self.doc.trailer.set(
            "ID",
            Object::Array(vec![
                Object::string_literal(b"folio-p3-fixture-id".to_vec()),
                Object::string_literal(b"folio-p3-fixture-id".to_vec()),
            ]),
        );
        self.doc
    }
}

fn fonts(entries: &[(&str, ObjectId)]) -> Dictionary {
    let mut font = Dictionary::new();
    for (name, id) in entries {
        font.set(name.as_bytes().to_vec(), Object::Reference(*id));
    }
    dictionary! { "Font" => font }
}

fn save(mut doc: Document) -> Vec<u8> {
    let mut out = Vec::new();
    doc.save_to(&mut out).unwrap();
    out
}

fn open(bytes: &[u8]) -> PdfDocument {
    PdfDocument::open_bytes(bytes).expect("PDFKit should open the fixture")
}

fn scratch_write(name: &str, bytes: &[u8]) {
    // Keep a copy of every fixture for manual inspection on failure.
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/tmp/textedit_parse");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join(name), bytes);
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Fixture sanity: PDFKit itself extracts `expected` from the page.
fn assert_pdfkit_has(doc: &PdfDocument, page: usize, expected: &str) {
    let text = normalize(&doc.page_text(page).unwrap());
    assert!(
        text.contains(&normalize(expected)),
        "fixture problem: PDFKit text {text:?} does not contain {expected:?}"
    );
}

/// The span whose text equals `expected` (whitespace-normalised).
fn span_with<'a>(spans: &'a [TextSpan], expected: &str) -> &'a TextSpan {
    let want = normalize(expected);
    spans
        .iter()
        .find(|s| normalize(&s.text) == want)
        .unwrap_or_else(|| {
            panic!(
                "no span with text {expected:?}; spans were {:?}",
                spans.iter().map(|s| &s.text).collect::<Vec<_>>()
            )
        })
}

fn assert_near(actual: f32, expected: f32, tolerance: f32, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: expected {expected} ± {tolerance}, got {actual}"
    );
}

/// Every expected string is extracted by PDFKit and decoded as one span.
fn assert_decodes_like_pdfkit(bytes: &[u8], page: usize, expected: &[&str]) -> Vec<TextSpan> {
    let doc = open(bytes);
    for line in expected {
        assert_pdfkit_has(&doc, page, line);
    }
    let spans = doc.text_spans(page).expect("text_spans should succeed");
    for line in expected {
        span_with(&spans, line);
    }
    spans
}

// ------------------------------------------------------- Form XObjects

#[test]
fn form_xobject_text_is_decoded_and_placed_by_cm() {
    let mut b = Builder::new("1.5");
    let f1 = b.helvetica();
    let form = b.stream(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Form",
            "BBox" => vec![0.into(), 0.into(), 300.into(), 100.into()],
            "Resources" => fonts(&[("F1", f1)]),
        },
        "BT /F1 14 Tf 10 20 Td (Inside the form) Tj ET",
    );
    let mut resources = fonts(&[("F1", f1)]);
    resources.set("XObject", dictionary! { "Fm1" => form });
    let page = b.page(
        resources,
        &["BT /F1 12 Tf 72 720 Td (Page body text) Tj ET q 1 0 0 1 100 400 cm /Fm1 Do Q"],
    );
    let bytes = save(b.finish(&[page]));
    scratch_write("form_xobject.pdf", &bytes);

    let spans = assert_decodes_like_pdfkit(&bytes, 0, &["Page body text", "Inside the form"]);
    let span = span_with(&spans, "Inside the form");
    // Origin = cm (100,400) + Td (10,20) = (110, 420) in PDF space.
    assert_near(span.rect.x, 110.0, 2.0, "form span x");
    assert_near(span.baseline, PAGE_H - 420.0, 3.0, "form span baseline");
    assert_near(span.size, 14.0, 0.2, "form span size");
    assert_eq!(span.font.resource, "F1");
    let page_span = span_with(&spans, "Page body text");
    assert_ne!(span.id, page_span.id, "form span needs its own id");
}

#[test]
fn nested_form_xobjects_compose_form_matrix_and_cm() {
    let mut b = Builder::new("1.5");
    let f1 = b.helvetica();
    let inner = b.stream(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Form",
            "BBox" => vec![0.into(), 0.into(), 200.into(), 50.into()],
            "Resources" => fonts(&[("F9", f1)]),
        },
        "BT /F9 10 Tf 0 0 Td (Deep inner text) Tj ET",
    );
    let outer = b.stream(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Form",
            "BBox" => vec![0.into(), 0.into(), 300.into(), 300.into()],
            // Form /Matrix scales the whole form by 2.
            "Matrix" => vec![2.into(), 0.into(), 0.into(), 2.into(), 0.into(), 0.into()],
            "Resources" => dictionary! { "XObject" => dictionary! { "Inner" => inner } },
        },
        "q 1 0 0 1 5 10 cm /Inner Do Q",
    );
    let mut resources = fonts(&[("F1", f1)]);
    resources.set("XObject", dictionary! { "Outer" => outer });
    let page = b.page(resources, &["q 1 0 0 1 50 300 cm /Outer Do Q"]);
    let bytes = save(b.finish(&[page]));
    scratch_write("nested_form.pdf", &bytes);

    let spans = assert_decodes_like_pdfkit(&bytes, 0, &["Deep inner text"]);
    let span = span_with(&spans, "Deep inner text");
    // CTM = [1 0 0 1 5 10] x Matrix[2] x [1 0 0 1 50 300] → origin (60, 320), scale 2.
    assert_near(span.rect.x, 60.0, 2.0, "nested form x");
    assert_near(span.baseline, PAGE_H - 320.0, 3.0, "nested form baseline");
    assert_near(span.size, 20.0, 0.3, "nested form effective size");
    // The font resource lives in the inner form's dictionary, not the page.
    assert_eq!(span.font.resource, "F9");
    assert_eq!(span.font.base_font, "Helvetica");
}

// ------------------------------------------------------- q/Q and cm

#[test]
fn nested_q_q_and_cm_set_position_and_effective_size() {
    let mut b = Builder::new("1.4");
    let f1 = b.helvetica();
    let page = b.page(
        fonts(&[("F1", f1)]),
        &[concat!(
            "q 2 0 0 2 50 50 cm ",
            "q 1 0 0 1 10 10 cm BT /F1 10 Tf 0 0 Td (Scaled nested) Tj ET Q ",
            "Q ",
            "BT /F1 10 Tf 72 700 Td (Outer unscaled) Tj ET",
        )],
    );
    let bytes = save(b.finish(&[page]));
    scratch_write("nested_q_cm.pdf", &bytes);

    let spans = assert_decodes_like_pdfkit(&bytes, 0, &["Scaled nested", "Outer unscaled"]);
    let nested = span_with(&spans, "Scaled nested");
    // (10,10) inside scale-2 at (50,50) → (70,70); effective size 20.
    assert_near(nested.rect.x, 70.0, 2.0, "nested x");
    assert_near(nested.baseline, PAGE_H - 70.0, 3.0, "nested baseline");
    assert_near(nested.size, 20.0, 0.3, "nested effective size");
    let outer = span_with(&spans, "Outer unscaled");
    // Q restored the identity CTM.
    assert_near(outer.rect.x, 72.0, 2.0, "outer x");
    assert_near(outer.baseline, PAGE_H - 700.0, 3.0, "outer baseline");
    assert_near(outer.size, 10.0, 0.2, "outer size");
}

#[test]
fn graphics_state_carries_across_content_stream_array() {
    let mut b = Builder::new("1.4");
    let f1 = b.helvetica();
    // q + cm in stream 0, text in stream 1, Q in stream 2 — PDF concatenates them.
    let page = b.page(
        fonts(&[("F1", f1)]),
        &[
            "q 1 0 0 1 200 300 cm",
            "BT /F1 11 Tf 0 0 Td (Split stream text) Tj ET",
            "Q BT /F1 11 Tf 72 72 Td (After restore) Tj ET",
        ],
    );
    let bytes = save(b.finish(&[page]));
    scratch_write("stream_array.pdf", &bytes);

    let spans = assert_decodes_like_pdfkit(&bytes, 0, &["Split stream text", "After restore"]);
    let split = span_with(&spans, "Split stream text");
    assert_near(split.rect.x, 200.0, 2.0, "split x");
    assert_near(split.baseline, PAGE_H - 300.0, 3.0, "split baseline");
    let after = span_with(&spans, "After restore");
    assert_near(after.rect.x, 72.0, 2.0, "after-restore x");
}

#[test]
fn tm_scale_and_tz_and_ts_feed_effective_size() {
    let mut b = Builder::new("1.4");
    let f1 = b.helvetica();
    // Tf 1 with a Tm scale of 18 is how Quartz/Word often write text.
    let page = b.page(
        fonts(&[("F1", f1)]),
        &["BT /F1 1 Tf 18 0 0 18 90 500 Tm (Matrix sized) Tj ET"],
    );
    let bytes = save(b.finish(&[page]));
    scratch_write("tm_scale.pdf", &bytes);

    let spans = assert_decodes_like_pdfkit(&bytes, 0, &["Matrix sized"]);
    let span = span_with(&spans, "Matrix sized");
    assert_near(span.size, 18.0, 0.2, "Tm-scaled size");
    assert_near(span.rect.x, 90.0, 2.0, "Tm x");
    assert_near(span.baseline, PAGE_H - 500.0, 3.0, "Tm baseline");
}

// ------------------------------------------------------- Type3 fonts

fn type3_fixture() -> Vec<u8> {
    let mut b = Builder::new("1.4");
    // Two glyphs drawn as filled boxes; codes 97/98 are named /a and /b.
    let glyph_a = b.stream(Dictionary::new(), "750 0 d0 0 0 750 750 re f");
    let glyph_b = b.stream(Dictionary::new(), "750 0 d0 0 0 750 375 re f");
    let t3_cmap = b.stream(
        Dictionary::new(),
        "/CIDInit /ProcSet findresource begin 12 dict begin begincmap
/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def
/CMapName /Folio-T3-UCS def /CMapType 2 def
1 begincodespacerange <00> <FF> endcodespacerange
1 beginbfrange <61> <62> <0061> endbfrange
endcmap CMapName currentdict /CMap defineresource pop end end
",
    );
    let t3 = b.doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type3",
        "FontBBox" => vec![0.into(), 0.into(), 750.into(), 750.into()],
        "FontMatrix" => vec![0.001.into(), 0.into(), 0.into(), 0.001.into(), 0.into(), 0.into()],
        "CharProcs" => dictionary! { "a" => glyph_a, "b" => glyph_b },
        "Encoding" => dictionary! {
            "Type" => "Encoding",
            "Differences" => vec![97.into(), Object::Name(b"a".to_vec()), Object::Name(b"b".to_vec())],
        },
        "FirstChar" => 97,
        "LastChar" => 98,
        "Widths" => vec![750.into(), 750.into()],
        "Resources" => Dictionary::new(),
        // Glyph names alone give PDFKit nothing to extract; real Type3
        // producers (TeX bitmap fonts) ship a ToUnicode CMap.
        "ToUnicode" => t3_cmap,
    });
    let f1 = b.helvetica();
    let page = b.page(
        fonts(&[("T3", t3), ("F1", f1)]),
        &["BT /T3 20 Tf 100 600 Td (abba) Tj ET BT /F1 12 Tf 100 500 Td (Plain line) Tj ET"],
    );
    save(b.finish(&[page]))
}

#[test]
fn type3_font_is_detected_and_decoded() {
    let bytes = type3_fixture();
    scratch_write("type3.pdf", &bytes);
    // PDFKit (macOS 26) extracts no text from Type3 fonts, even with a
    // ToUnicode CMap, so the ground truth here is the CMap itself: a→a, b→b.
    let spans = assert_decodes_like_pdfkit(&bytes, 0, &["Plain line"]);
    let span = span_with(&spans, "abba");
    assert_eq!(span.font.kind, FontKind::Type3);
    assert_eq!(span.font.resource, "T3");
    assert_near(span.size, 20.0, 0.2, "type3 size");
    assert_near(span.rect.x, 100.0, 2.0, "type3 x");
    // 4 glyphs × 750/1000 × 20pt = 60pt wide.
    assert_near(
        span.rect.w,
        60.0,
        4.0,
        "type3 width from FontMatrix + Widths",
    );
}

#[test]
fn type3_spans_are_read_only() {
    let bytes = type3_fixture();
    let mut doc = open(&bytes);
    let spans = doc.text_spans(0).unwrap();
    let id = span_with(&spans, "abba").id.clone();
    assert!(
        doc.preview_edit(&id, "baab").is_err(),
        "Type3 spans must refuse edits (read-only)"
    );
    assert!(doc.edit_span(&id, "baab").is_err());
    // The refused edit leaves the document untouched.
    let after = doc.text_spans(0).unwrap();
    span_with(&after, "abba");
    span_with(&after, "Plain line");
}

// ------------------------------------------------------- ToUnicode CMaps

const SIMPLE_TOUNICODE: &str = "/CIDInit /ProcSet findresource begin
12 dict begin
begincmap
/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def
/CMapName /Folio-Test-UCS def
/CMapType 2 def
1 begincodespacerange
<00> <FF>
endcodespacerange
2 beginbfrange
<41> <43> [<0058> <0059> <005A>]
<61> <63> <0070>
endbfrange
2 beginbfchar
<66> <00660069>
<21> <D83DDE00>
endbfchar
endcmap
CMapName currentdict /CMap defineresource pop
end
end
";

#[test]
fn tounicode_bfrange_arrays_bfchar_ligatures_and_surrogates() {
    let mut b = Builder::new("1.4");
    let cmap = b.stream(Dictionary::new(), SIMPLE_TOUNICODE);
    let font = b.doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
        "ToUnicode" => cmap,
    });
    // ABC → XYZ via the array form; abc → pqr via the incrementing form;
    // f → "fi" (one code, two chars); ! → U+1F600 (surrogate pair).
    let page = b.page(
        fonts(&[("F1", font)]),
        &["BT /F1 12 Tf 72 700 Td (ABCabcf!) Tj ET"],
    );
    let bytes = save(b.finish(&[page]));
    scratch_write("tounicode_simple.pdf", &bytes);

    assert_decodes_like_pdfkit(&bytes, 0, &["XYZpqrfi\u{1F600}"]);
}

const IDENTITY_TOUNICODE: &str = "/CIDInit /ProcSet findresource begin
12 dict begin
begincmap
/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def
/CMapName /Folio-Test-Identity-UCS def
/CMapType 2 def
1 begincodespacerange
<0000> <FFFF>
endcodespacerange
2 beginbfrange
<0010> <0012> [<0048> <0069> <0021>]
<0020> <0024> <0061>
endbfrange
2 beginbfchar
<0030> <0020>
<0040> <00660066>
endbfchar
endcmap
CMapName currentdict /CMap defineresource pop
end
end
";

#[test]
fn type0_identity_h_tounicode_two_byte_codes() {
    let mut b = Builder::new("1.4");
    let cmap = b.stream(Dictionary::new(), IDENTITY_TOUNICODE);
    let descriptor = b.doc.add_object(dictionary! {
        "Type" => "FontDescriptor",
        "FontName" => "Helvetica",
        "Flags" => 32,
        "FontBBox" => vec![(-166).into(), (-225).into(), 1000.into(), 931.into()],
        "ItalicAngle" => 0,
        "Ascent" => 718,
        "Descent" => -207,
        "CapHeight" => 718,
        "StemV" => 88,
    });
    let cid = b.doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "CIDFontType2",
        "BaseFont" => "Helvetica",
        "CIDSystemInfo" => dictionary! {
            "Registry" => Object::string_literal("Adobe"),
            "Ordering" => Object::string_literal("Identity"),
            "Supplement" => 0,
        },
        "FontDescriptor" => descriptor,
        "DW" => 600,
        // /W with both forms: c [w1 w2 ...] and c_first c_last w.
        "W" => vec![
            0x10.into(), vec![700.into(), 250.into(), 300.into()].into(),
            0x20.into(), 0x24.into(), 550.into(),
        ],
        "CIDToGIDMap" => "Identity",
    });
    let type0 = b.doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type0",
        "BaseFont" => "Helvetica",
        "Encoding" => "Identity-H",
        "DescendantFonts" => vec![Object::Reference(cid)],
        "ToUnicode" => cmap,
    });
    // 0010 0011 0012 → "Hi!" (array range); 0030 → space;
    // 0020..0024 → "abcde"; 0040 → "ff" (one code, two chars).
    let page = b.page(
        fonts(&[("C0", type0)]),
        &[concat!(
            "BT /C0 12 Tf 72 650 Td <",
            "0010 0011 0012 0030 0020 0021 0022 0023 0024 0030 0040",
            "> Tj ET",
        )],
    );
    let bytes = save(b.finish(&[page]));
    scratch_write("tounicode_identity_h.pdf", &bytes);

    let spans = assert_decodes_like_pdfkit(&bytes, 0, &["Hi! abcde ff"]);
    let span = span_with(&spans, "Hi! abcde ff");
    assert_eq!(span.font.kind, FontKind::Type0Cid);
    // Widths from /W: 700+250+300 + 600(DW for 0x30) + 5×550 + 600 + 600(DW for 0x40)
    // = 5800 → 5.8 em × 12pt = 69.6pt.
    assert_near(span.rect.w, 69.6, 5.0, "CID width from /W + /DW");
}

// ------------------------------------------------------- Encoding fallback

#[test]
fn encoding_differences_and_winansi_without_tounicode() {
    let mut b = Builder::new("1.4");
    let diff_font = b.doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Times-Roman",
        "Encoding" => dictionary! {
            "Type" => "Encoding",
            "BaseEncoding" => "WinAnsiEncoding",
            // Remap A and B to quoteright and endash.
            "Differences" => vec![65.into(), Object::Name(b"quoteright".to_vec()), Object::Name(b"endash".to_vec())],
        },
    });
    let winansi = b.helvetica();
    let mac = b.doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Courier",
        "Encoding" => "MacRomanEncoding",
    });
    let page = b.page(
        fonts(&[("FD", diff_font), ("FW", winansi), ("FM", mac)]),
        &[concat!(
            "BT /FD 12 Tf 72 700 Td (itAs xBy) Tj ET ",
            // WinAnsi: 0x93 “ 0xE9 é 0x94 ” 0x80 €
            "BT /FW 12 Tf 72 650 Td <93636166E9942080> Tj ET ",
            // MacRoman: 0xD2 “ M a c 0xD3 ” space 0x8E é
            "BT /FM 12 Tf 72 600 Td <D24D6163D3208E> Tj ET",
        )],
    );
    let bytes = save(b.finish(&[page]));
    scratch_write("encodings.pdf", &bytes);

    assert_decodes_like_pdfkit(&bytes, 0, &["it’s x–y", "“café” €", "“Mac” é"]);
}

// ------------------------------------------------------- object streams

#[test]
fn object_stream_pdf_decodes() {
    let mut b = Builder::new("1.5");
    let f1 = b.helvetica();
    let page = b.page(
        fonts(&[("F1", f1)]),
        &["BT /F1 13 Tf 80 640 Td (Stored in object streams) Tj ET"],
    );
    let mut doc = b.finish(&[page]);
    let mut bytes = Vec::new();
    doc.save_with_options(
        &mut bytes,
        lopdf::SaveOptions::builder()
            .use_object_streams(true)
            .build(),
    )
    .unwrap();
    assert!(
        bytes.windows(7).any(|w| w == b"/ObjStm"),
        "fixture should really use object streams"
    );
    scratch_write("object_streams.pdf", &bytes);

    let spans = assert_decodes_like_pdfkit(&bytes, 0, &["Stored in object streams"]);
    let span = span_with(&spans, "Stored in object streams");
    assert_eq!(span.font.base_font, "Helvetica");
    assert_near(span.size, 13.0, 0.2, "objstm size");
}

#[test]
fn object_stream_pdf_edit_round_trips() {
    let mut b = Builder::new("1.5");
    let f1 = b.helvetica();
    let page = b.page(
        fonts(&[("F1", f1)]),
        &["BT /F1 13 Tf 80 640 Td (Edit me please) Tj ET BT /F1 13 Tf 80 600 Td (Keep me) Tj ET"],
    );
    let mut doc = b.finish(&[page]);
    let mut bytes = Vec::new();
    doc.save_with_options(
        &mut bytes,
        lopdf::SaveOptions::builder()
            .use_object_streams(true)
            .build(),
    )
    .unwrap();

    let mut pdf = open(&bytes);
    let spans = pdf.text_spans(0).unwrap();
    let id = span_with(&spans, "Edit me please").id.clone();
    pdf.edit_span(&id, "Edited ok").unwrap();
    assert_pdfkit_has(&pdf, 0, "Edited ok");
    assert_pdfkit_has(&pdf, 0, "Keep me");
    let after = pdf.text_spans(0).unwrap();
    span_with(&after, "Edited ok");
    span_with(&after, "Keep me");
}

// ------------------------------------------------------- incremental update

fn incremental_fixture() -> Vec<u8> {
    let mut b = Builder::new("1.4");
    let f1 = b.helvetica();
    let page = b.page(
        fonts(&[("F1", f1)]),
        &["BT /F1 12 Tf 72 700 Td (Original revision) Tj ET"],
    );
    let doc = b.finish(&[page]);
    let original = save(doc);

    let prev = Document::load_mem(&original).unwrap();
    let page_id = *prev.get_pages().values().next().unwrap();
    let content_id = prev
        .get_object(page_id)
        .unwrap()
        .as_dict()
        .unwrap()
        .get(b"Contents")
        .unwrap()
        .as_reference()
        .unwrap();
    let mut inc = lopdf::IncrementalDocument::create_from(original.clone(), prev);
    inc.new_document.set_object(
        content_id,
        Stream::new(
            Dictionary::new(),
            b"BT /F1 12 Tf 72 700 Td (Updated revision) Tj ET BT /F1 12 Tf 72 680 Td (Added later) Tj ET"
                .to_vec(),
        ),
    );
    let mut bytes = Vec::new();
    inc.save_to(&mut bytes).unwrap();
    assert!(
        bytes.starts_with(&original),
        "must be a real appended update"
    );
    assert!(
        bytes.windows(5).filter(|w| w == b"%%EOF").count() >= 2,
        "incremental file has two revisions"
    );
    bytes
}

#[test]
fn incremental_update_decodes_latest_revision_only() {
    let bytes = incremental_fixture();
    scratch_write("incremental.pdf", &bytes);
    let spans = assert_decodes_like_pdfkit(&bytes, 0, &["Updated revision", "Added later"]);
    assert!(
        spans.iter().all(|s| !s.text.contains("Original revision")),
        "stale revision text leaked into spans: {:?}",
        spans.iter().map(|s| &s.text).collect::<Vec<_>>()
    );
}

#[test]
fn incremental_update_edit_round_trips() {
    let bytes = incremental_fixture();
    let mut pdf = open(&bytes);
    let spans = pdf.text_spans(0).unwrap();
    let id = span_with(&spans, "Added later").id.clone();
    pdf.edit_span(&id, "Added then edited").unwrap();
    let after = pdf.text_spans(0).unwrap();
    span_with(&after, "Added then edited");
    span_with(&after, "Updated revision");
    assert!(after.iter().all(|s| !s.text.contains("Original revision")));
}

// ------------------------------------------------------- encryption

fn encrypted_fixture() -> Vec<u8> {
    let mut b = Builder::new("1.4");
    let f1 = b.helvetica();
    let page = b.page(
        fonts(&[("F1", f1)]),
        &["BT /F1 12 Tf 72 700 Td (Encrypted but open) Tj ET"],
    );
    let mut doc = b.finish(&[page]);
    let state = lopdf::EncryptionState::try_from(lopdf::EncryptionVersion::V2 {
        document: &doc,
        owner_password: "owner-secret",
        user_password: "",
        key_length: 128,
        permissions: lopdf::Permissions::all(),
    })
    .unwrap();
    doc.encrypt(&state).unwrap();
    let bytes = save(doc);
    assert!(
        bytes.windows(8).any(|w| w == b"/Encrypt"),
        "fixture should be encrypted"
    );
    assert!(
        !bytes
            .windows(b"Encrypted but open".len())
            .any(|w| w == b"Encrypted but open"),
        "content must not be stored in the clear"
    );
    bytes
}

#[test]
fn encrypted_with_empty_user_password_decodes() {
    let bytes = encrypted_fixture();
    scratch_write("encrypted_rc4.pdf", &bytes);
    let spans = assert_decodes_like_pdfkit(&bytes, 0, &["Encrypted but open"]);
    let span = span_with(&spans, "Encrypted but open");
    assert_eq!(span.font.resource, "F1");
    assert_near(span.rect.x, 72.0, 2.0, "encrypted x");
}

// ------------------------------------------------------- inline / odd syntax

#[test]
fn quote_operators_and_tstar_advance_lines() {
    let mut b = Builder::new("1.4");
    let f1 = b.helvetica();
    let page = b.page(
        fonts(&[("F1", f1)]),
        &[concat!(
            "BT /F1 12 Tf 14 TL 72 700 Td (First line) Tj ",
            "(Second via quote) ' ",
            "2 0 (Third via dquote) \" ",
            "T* [(Fou) -250 (rth kerned)] TJ ET",
        )],
    );
    let bytes = save(b.finish(&[page]));
    scratch_write("quote_ops.pdf", &bytes);

    let spans = assert_decodes_like_pdfkit(
        &bytes,
        0,
        &["First line", "Second via quote", "Third via dquote"],
    );
    let first = span_with(&spans, "First line");
    let second = span_with(&spans, "Second via quote");
    let third = span_with(&spans, "Third via dquote");
    assert_near(
        second.baseline - first.baseline,
        14.0,
        1.5,
        "' advances by TL",
    );
    assert_near(
        third.baseline - second.baseline,
        14.0,
        1.5,
        "\" advances by TL",
    );
    // A -250 TJ adjustment at 12pt is a 3pt gap, not a word break in the text.
    assert!(
        spans.iter().any(|s| normalize(&s.text).starts_with("Fou")
            && normalize(&s.text).replace(' ', "") == "Fourthkerned"),
        "kerned TJ line missing: {:?}",
        spans.iter().map(|s| &s.text).collect::<Vec<_>>()
    );
}

// ------------------------------------------------------- WinAnsi hyphen

#[test]
fn winansi_edit_keeps_ascii_hyphen_as_0x2d() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/fonts/std14-helvetica.pdf");
    let mut doc = PdfDocument::open(&path).unwrap();
    let spans = doc.text_spans(0).unwrap();
    let id = span_with(&spans, "Standard-14 Helvetica Heading")
        .id
        .clone();
    doc.edit_span(&id, "Standard-14 He").unwrap();
    // PDFKit must read a real hyphen, not U+00AD.
    let text = doc.page_text(0).unwrap();
    assert!(text.contains("Standard-14 He"), "{text:?}");
    assert!(!text.contains('\u{00AD}'), "soft hyphen leaked: {text:?}");
    // And the content stream carries 0x2D for the F1 strings.
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/tmp/textedit_parse/std14_hyphen.pdf");
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    doc.save(&out).unwrap();
    let pdf = Document::load(&out).unwrap();
    let page_id = *pdf.get_pages().values().next().unwrap();
    let content = pdf.get_page_content(page_id);
    let ops = lopdf::content::Content::decode(&content)
        .unwrap()
        .operations;
    let shown: Vec<u8> = ops
        .iter()
        .filter(|op| op.operator == "Tj")
        .filter_map(|op| op.operands.first()?.as_str().ok().map(<[u8]>::to_vec))
        .flatten()
        .collect();
    assert!(!shown.contains(&0xAD), "0xAD written for '-'");
}

#[test]
fn read_only_reason_explains_type3_and_form_spans() {
    let doc = open(&type3_fixture());
    let spans = doc.text_spans(0).unwrap();
    let type3 = doc
        .span_read_only_reason(&span_with(&spans, "abba").id)
        .unwrap();
    assert!(
        type3
            .as_deref()
            .is_some_and(|reason| reason.contains("Type3")),
        "{type3:?}"
    );
    assert_eq!(
        doc.span_read_only_reason(&span_with(&spans, "Plain line").id)
            .unwrap(),
        None
    );

    let mut b = Builder::new("1.5");
    let f1 = b.helvetica();
    let form = b.stream(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Form",
            "BBox" => vec![0.into(), 0.into(), 300.into(), 100.into()],
            "Resources" => fonts(&[("F1", f1)]),
        },
        "BT /F1 14 Tf 10 20 Td (Inside the form) Tj ET",
    );
    let mut resources = fonts(&[("F1", f1)]);
    resources.set("XObject", dictionary! { "Fm1" => form });
    let page = b.page(
        resources,
        &["BT /F1 12 Tf 72 720 Td (Page body text) Tj ET q 1 0 0 1 100 400 cm /Fm1 Do Q"],
    );
    let doc = open(&save(b.finish(&[page])));
    let spans = doc.text_spans(0).unwrap();
    let form = doc
        .span_read_only_reason(&span_with(&spans, "Inside the form").id)
        .unwrap();
    assert!(
        form.as_deref()
            .is_some_and(|reason| reason.contains("Form XObject")),
        "{form:?}"
    );
    assert_eq!(
        doc.span_read_only_reason(&span_with(&spans, "Page body text").id)
            .unwrap(),
        None
    );
    // A stale id is an error, not "editable".
    let mut stale = span_with(&spans, "Page body text").id.clone();
    stale.first_op_index += 99_999;
    assert!(doc.span_read_only_reason(&stale).is_err());
}

#[test]
fn page_rotation_reports_effective_rotate_including_inheritance() {
    use lopdf::{Document, Object, Stream, dictionary};
    let mut doc = Document::with_version("1.7");
    let pages_id = doc.new_object_id();
    let content = doc.add_object(Stream::new(dictionary! {}, b"".to_vec()));
    let mut kids = Vec::new();
    for rotate in [None, Some(0), Some(-90), Some(450)] {
        let mut page = dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Contents" => content,
        };
        if let Some(rotate) = rotate {
            page.set("Rotate", Object::Integer(rotate));
        }
        kids.push(Object::Reference(doc.add_object(page)));
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => 4,
            "Rotate" => 180,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        }),
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    let pdf = folio_core::PdfDocument::open_bytes(&bytes).unwrap();
    let rotations: Vec<u16> = (0..4).map(|p| pdf.page_rotation(p).unwrap()).collect();
    assert_eq!(rotations, vec![180, 0, 270, 90]);
    assert!(pdf.page_rotation(4).is_err());
}
