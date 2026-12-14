//! End-to-end smoke run of every engine feature. `cargo run -p folio-core --example e2e`
use folio_core::*;
use std::path::PathBuf;

fn save_png(r: &RenderedPage, p: &PathBuf) {
    image::save_buffer(p, &r.rgba, r.width, r.height, image::ColorType::Rgba8).unwrap();
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let sample = root.join("fixtures/sample.pdf");
    let out = root.join("target/e2e");
    let _ = std::fs::create_dir_all(&out);
    let mut report = vec![];
    let mut check = |name: &str, r: std::result::Result<String, String>| {
        let line = match r {
            Ok(m) => format!("PASS {name}: {m}"),
            Err(e) => format!("FAIL {name}: {e}"),
        };
        println!("{line}");
        report.push(line);
    };

    // Editor annotations
    let mut doc = PdfDocument::open(&sample).unwrap();
    let runs = doc.text_runs(0).unwrap_or_default();
    check(
        "text_runs",
        if runs.is_empty() {
            Err("none".into())
        } else {
            Ok(format!(
                "{} runs, first {:?} at {:?}",
                runs.len(),
                runs[0].text,
                runs[0].rect
            ))
        },
    );
    let sig = convert::signature_png("Akash Kumar", 48.0, Color::BLUE);
    check(
        "signature_png",
        sig.as_ref()
            .map(|b| format!("{} bytes", b.len()))
            .map_err(|e| e.to_string()),
    );
    let mut anns = vec![
        Annotation::Highlight {
            page: 0,
            rect: PdfRect::new(70., 70., 160., 14.),
            color: Color::YELLOW,
        },
        Annotation::Text {
            page: 0,
            rect: PdfRect::new(72., 300., 300., 24.),
            text: "Added with Folio".into(),
            font_size: 18.,
            color: Color::RED,
            font: FontFamily::Helvetica,
            bold: true,
            italic: false,
        },
        Annotation::Rect {
            page: 0,
            rect: PdfRect::new(72., 340., 120., 60.),
            stroke: Color::BLUE,
            fill: None,
            width: 2.,
        },
        Annotation::Ellipse {
            page: 0,
            rect: PdfRect::new(220., 340., 120., 60.),
            stroke: Color::RED,
            fill: None,
            width: 2.,
        },
        Annotation::Line {
            page: 0,
            from: (72., 420.),
            to: (340., 420.),
            color: Color::BLACK,
            width: 3.,
        },
        Annotation::Ink {
            page: 0,
            strokes: vec![vec![(80., 460.), (120., 440.), (160., 470.), (200., 445.)]],
            color: Color::BLUE,
            width: 2.,
        },
        Annotation::FormField {
            page: 0,
            rect: PdfRect::new(72., 500., 200., 22.),
            kind: FieldKind::Text,
            name: "full_name".into(),
            value: "Jane Doe".into(),
        },
        Annotation::FormField {
            page: 0,
            rect: PdfRect::new(290., 500., 18., 18.),
            kind: FieldKind::Checkbox,
            name: "agree".into(),
            value: "Yes".into(),
        },
    ];
    if let Some(r) = runs.iter().find(|r| r.text.contains("12345")) {
        anns.push(Annotation::Whiteout {
            page: 0,
            rect: r.rect,
            color: Color::WHITE,
        });
        anns.push(Annotation::Text {
            page: 0,
            rect: r.rect,
            text: "Invoice number: 67890".into(),
            font_size: r.font_size.max(9.),
            color: Color::BLACK,
            font: FontFamily::Courier,
            bold: false,
            italic: false,
        });
    }
    if let Ok(png) = sig {
        anns.push(Annotation::Image {
            page: 0,
            rect: PdfRect::new(300., 560., 220., 60.),
            bytes: png,
        });
    }
    let edited = out.join("edited.pdf");
    check(
        "apply_annotations+save",
        doc.apply_annotations(&anns)
            .and_then(|_| doc.save(&edited))
            .map(|_| format!("{} annotations", anns.len()))
            .map_err(|e| e.to_string()),
    );
    let re = PdfDocument::open(&edited).unwrap();
    let fields = re.form_fields().unwrap_or_default();
    check(
        "form_fields_reopen",
        if fields.len() >= 2 {
            Ok(format!(
                "{:?}",
                fields.iter().map(|f| &f.name).collect::<Vec<_>>()
            ))
        } else {
            Err(format!("{} fields", fields.len()))
        },
    );
    let t0 = std::time::Instant::now();
    let r = re.render_page(0, 2.0).unwrap();
    check(
        "render_edited",
        Ok(format!("{}x{} in {:?}", r.width, r.height, t0.elapsed())),
    );
    save_png(&r, &out.join("edited-p1.png"));

    // Page ops
    let mut d2 = PdfDocument::open(&sample).unwrap();
    let ok = d2
        .rotate_page(1, 90)
        .and_then(|_| d2.insert_blank_page(3))
        .and_then(|_| d2.move_page(0, 2))
        .and_then(|_| d2.delete_page(3));
    check(
        "page_ops",
        ok.map(|_| {
            format!(
                "{} pages, p0 size {:?}",
                d2.page_count(),
                d2.page_size(0).ok()
            )
        })
        .map_err(|e| e.to_string()),
    );

    // Batch tools
    let sz = |p: &PathBuf| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    let merged = out.join("merged.pdf");
    check(
        "merge",
        ops::merge(&[sample.clone(), sample.clone()], &merged)
            .and_then(|_| ops::page_count(&merged))
            .map(|n| format!("{n} pages"))
            .map_err(|e| e.to_string()),
    );
    check(
        "split",
        ops::split(&merged, &SplitMode::EveryN(2), &out.join("split"))
            .map(|v| format!("{} files", v.len()))
            .map_err(|e| e.to_string()),
    );
    let rot = out.join("rotated.pdf");
    check(
        "rotate",
        ops::rotate(&sample, 90, None, &rot)
            .map(|_| format!("{} bytes", sz(&rot)))
            .map_err(|e| e.to_string()),
    );
    check(
        "compress",
        ops::compress(&merged, CompressLevel::High, &out.join("compressed.pdf"))
            .map(|r| format!("{} -> {} bytes", r.bytes_before, r.bytes_after))
            .map_err(|e| e.to_string()),
    );
    let wm = out.join("watermarked.pdf");
    check(
        "watermark",
        ops::watermark(&sample, &WatermarkSpec::default(), &wm)
            .map(|_| "ok".into())
            .map_err(|e| e.to_string()),
    );
    if let Ok(d) = PdfDocument::open(&wm) {
        if let Ok(r) = d.render_page(0, 1.5) {
            save_png(&r, &out.join("watermarked-p1.png"));
        }
    }
    let imgs = convert::pdf_to_images(&sample, ImageFormat::Jpeg, 2.0, &out.join("jpg"));
    check(
        "pdf_to_jpg",
        imgs.as_ref()
            .map(|v| format!("{} images", v.len()))
            .map_err(|e| e.to_string()),
    );
    check(
        "pdf_to_png",
        convert::pdf_to_images(&sample, ImageFormat::Png, 1.0, &out.join("png"))
            .map(|v| format!("{} images", v.len()))
            .map_err(|e| e.to_string()),
    );
    if let Ok(v) = imgs {
        let p = out.join("from-images.pdf");
        check(
            "jpg_to_pdf",
            convert::images_to_pdf(&v, &p)
                .and_then(|_| ops::page_count(&p))
                .map(|n| format!("{n} pages"))
                .map_err(|e| e.to_string()),
        );
    }
    let docx = out.join("sample.docx");
    check(
        "pdf_to_docx",
        convert::pdf_to_docx(&sample, &docx)
            .map(|_| format!("{} bytes", sz(&docx)))
            .map_err(|e| e.to_string()),
    );
    let txt = out.join("note.txt");
    std::fs::write(&txt, "Hello from a text file.\nSecond line.").unwrap();
    let p = out.join("from-txt.pdf");
    check(
        "txt_to_pdf",
        convert::office_to_pdf(&txt, &p)
            .and_then(|_| ops::page_count(&p))
            .map(|n| format!("{n} pages"))
            .map_err(|e| e.to_string()),
    );
    let p = out.join("from-docx.pdf");
    check(
        "docx_to_pdf",
        convert::office_to_pdf(&docx, &p)
            .and_then(|_| ops::page_count(&p))
            .map(|n| format!("{n} pages"))
            .map_err(|e| e.to_string()),
    );
    let x = out.join("t.xlsx");
    std::fs::write(&x, b"not really").unwrap();
    check(
        "xlsx_to_pdf (expect Unsupported without LibreOffice)",
        match convert::office_to_pdf(&x, &out.join("x.pdf")) {
            Err(FolioError::Unsupported(m)) => Ok(m),
            Ok(_) => Ok("converted".into()),
            Err(e) => Err(e.to_string()),
        },
    );
    std::fs::write(out.join("report.txt"), report.join("\n")).unwrap();
}
