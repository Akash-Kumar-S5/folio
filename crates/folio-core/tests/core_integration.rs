use folio_core::{
    Annotation, Color, CompressLevel, FontFamily, ImageFormat, PdfDocument, PdfRect, SplitMode,
    WatermarkSpec, convert, ops,
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);
fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample.pdf")
}
fn scratch(label: &str) -> PathBuf {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/tmp/folio-core-tests")
        .join(format!("{label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn document_open_measure_render_and_text() {
    let d = PdfDocument::open(&fixture()).unwrap();
    assert_eq!(d.page_count(), 3);
    assert!(d.page_size(0).unwrap().width > 0.0);
    assert!(d.page_size(0).unwrap().height > 0.0);
    let image = d.render_page(0, 0.5).unwrap();
    assert!(image.width > 0 && image.height > 0);
    assert_eq!(
        image.rgba.len(),
        image.width as usize * image.height as usize * 4
    );
    let first_dark_row = (0..image.height as usize)
        .find(|&y| {
            image.rgba[y * image.width as usize * 4..(y + 1) * image.width as usize * 4]
                .chunks_exact(4)
                .any(|px| px[0] < 96 && px[1] < 96 && px[2] < 96)
        })
        .expect("sample page should contain dark text");
    assert!(
        first_dark_row < image.height as usize / 4,
        "first dark row {first_dark_row} is not in the top quarter"
    );
    assert!(d.page_text(0).is_ok());
    assert!(d.text_runs(0).is_ok());
    assert!(d.page_size(99).is_err());
    let bytes = std::fs::read(fixture()).unwrap();
    assert_eq!(PdfDocument::open_bytes(&bytes).unwrap().page_count(), 3);
}

#[test]
fn annotations_save_and_reopen() {
    let out = scratch("annotations").join("edited.pdf");
    let mut d = PdfDocument::open(&fixture()).unwrap();
    let mut image_bytes = std::io::Cursor::new(Vec::new());
    let image = image::RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 128]));
    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut image_bytes, image::ImageFormat::Png)
        .unwrap();
    let annotations = [
        Annotation::Text {
            page: 0,
            rect: PdfRect::new(20., 30., 180., 32.),
            text: "Folio integration test".into(),
            font_size: 18.,
            color: Color::BLUE,
            font: FontFamily::Helvetica,
            bold: true,
            italic: false,
        },
        Annotation::Whiteout {
            page: 0,
            rect: PdfRect::new(20., 80., 100., 24.),
            color: Color::WHITE,
        },
        Annotation::Highlight {
            page: 0,
            rect: PdfRect::new(20., 110., 100., 20.),
            color: Color::YELLOW,
        },
        Annotation::Rect {
            page: 0,
            rect: PdfRect::new(20., 150., 100., 50.),
            stroke: Color::RED,
            fill: None,
            width: 2.,
        },
        Annotation::Ellipse {
            page: 0,
            rect: PdfRect::new(140., 150., 100., 50.),
            stroke: Color::BLUE,
            fill: None,
            width: 2.,
        },
        Annotation::Line {
            page: 0,
            from: (20., 220.),
            to: (180., 240.),
            color: Color::BLACK,
            width: 2.,
        },
        Annotation::Ink {
            page: 0,
            strokes: vec![vec![(20., 270.), (40., 260.), (60., 280.)]],
            color: Color::BLACK,
            width: 2.,
        },
        Annotation::FormField {
            page: 0,
            rect: PdfRect::new(20., 320., 150., 26.),
            kind: folio_core::FieldKind::Text,
            name: "integration-name".into(),
            value: "initial".into(),
        },
        Annotation::Image {
            page: 0,
            rect: PdfRect::new(200., 320., 100., 100.),
            bytes: image_bytes.into_inner(),
        },
    ];
    d.apply_annotations(&annotations).unwrap();
    d.save(&out).unwrap();
    let mut reopened = PdfDocument::open(&out).unwrap();
    assert_eq!(reopened.page_count(), 3);
    assert!(
        reopened
            .form_fields()
            .unwrap()
            .iter()
            .any(|f| f.name == "integration-name")
    );
    reopened
        .set_form_value("integration-name", "updated")
        .unwrap();
    reopened.save(&out).unwrap();
    assert_eq!(
        PdfDocument::open(&out)
            .unwrap()
            .form_fields()
            .unwrap()
            .iter()
            .find(|f| f.name == "integration-name")
            .unwrap()
            .value,
        "updated"
    );
    assert!(reopened.render_page(0, 0.25).is_ok());
    let rendered = PdfDocument::open(&out)
        .unwrap()
        .render_page(0, 1.0)
        .unwrap();
    let center = ((370 * rendered.width as usize) + 250) * 4;
    assert!(rendered.rgba[center] > 245);
    assert!(
        (100..=160).contains(&rendered.rgba[center + 1]),
        "pixel: {:?}",
        &rendered.rgba[center..center + 4]
    );
    assert!(
        (100..=160).contains(&rendered.rgba[center + 2]),
        "pixel: {:?}",
        &rendered.rgba[center..center + 4]
    );
}

#[test]
fn page_operations_and_save() {
    let out = scratch("pages").join("pages.pdf");
    let mut d = PdfDocument::open(&fixture()).unwrap();
    let original_size = d.page_size(0).unwrap();
    d.rotate_page(0, 90).unwrap();
    let rotated_size = d.page_size(0).unwrap();
    assert!((rotated_size.width - original_size.height).abs() < 1.0);
    assert!((rotated_size.height - original_size.width).abs() < 1.0);
    for run in d.text_runs(0).unwrap() {
        assert!(run.rect.x >= 0.0 && run.rect.y >= 0.0, "{run:?}");
        assert!(
            run.rect.x + run.rect.w <= rotated_size.width + 1.0,
            "{run:?}"
        );
        assert!(
            run.rect.y + run.rect.h <= rotated_size.height + 1.0,
            "{run:?}"
        );
    }
    let rendered = d.render_page(0, 0.5).unwrap();
    assert_eq!(rendered.width, (rotated_size.width * 0.5).round() as u32);
    assert_eq!(rendered.height, (rotated_size.height * 0.5).round() as u32);
    d.move_page(0, 2).unwrap();
    d.insert_blank_page(1).unwrap();
    assert_eq!(d.page_count(), 4);
    d.delete_page(1).unwrap();
    assert_eq!(d.page_count(), 3);
    d.save(&out).unwrap();
    assert_eq!(PdfDocument::open(&out).unwrap().page_count(), 3);
}

#[test]
fn rotated_annotations_use_displayed_top_left_coordinates() {
    let mut d = PdfDocument::open(&fixture()).unwrap();
    d.rotate_page(0, 90).unwrap();
    let size = d.page_size(0).unwrap();
    d.apply_annotations(&[Annotation::Rect {
        page: 0,
        rect: PdfRect::new(12., 18., 30., 24.),
        stroke: Color::RED,
        fill: Some(Color::RED),
        width: 0.,
    }])
    .unwrap();
    let image = d.render_page(0, 1.0).unwrap();
    assert_eq!(image.width, size.width.round() as u32);
    let pixel = ((30 * image.width as usize) + 24) * 4;
    assert!(
        image.rgba[pixel] > 170,
        "pixel: {:?}",
        &image.rgba[pixel..pixel + 4]
    );
    assert!(
        image.rgba[pixel + 1] < 100,
        "pixel: {:?}",
        &image.rgba[pixel..pixel + 4]
    );
}

#[test]
fn file_operations() {
    let dir = scratch("ops");
    let merged = dir.join("merged.pdf");
    ops::merge(&[fixture(), fixture()], &merged).unwrap();
    assert_eq!(ops::page_count(&merged).unwrap(), 6);
    let split = ops::split(&fixture(), &SplitMode::EveryN(2), &dir.join("split")).unwrap();
    assert_eq!(split.len(), 2);
    assert_eq!(ops::page_count(&split[0]).unwrap(), 2);
    let rotated = dir.join("rotated.pdf");
    ops::rotate(&fixture(), 90, Some(&[1]), &rotated).unwrap();
    assert_eq!(ops::page_count(&rotated).unwrap(), 3);
    let compressed = dir.join("compressed.pdf");
    let report = ops::compress(&fixture(), CompressLevel::High, &compressed).unwrap();
    assert!(report.bytes_before > 0 && report.bytes_after > 0);
    assert_eq!(ops::page_count(&compressed).unwrap(), 3);
    let marked = dir.join("marked.pdf");
    ops::watermark(&fixture(), &WatermarkSpec::default(), &marked).unwrap();
    assert_eq!(ops::page_count(&marked).unwrap(), 3);
    let horizontal = dir.join("horizontal.pdf");
    let mut horizontal_spec = WatermarkSpec::default();
    horizontal_spec.angle_deg = 0.0;
    ops::watermark(&fixture(), &horizontal_spec, &horizontal).unwrap();
    assert_ne!(
        std::fs::read(&marked).unwrap(),
        std::fs::read(&horizontal).unwrap()
    );
    assert!(ops::rotate(&fixture(), 45, None, &rotated).is_err());

    let mut image = image::RgbImage::new(160, 160);
    let mut seed = 1u32;
    for pixel in image.pixels_mut() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        *pixel = image::Rgb([(seed >> 24) as u8, (seed >> 16) as u8, (seed >> 8) as u8]);
    }
    let source_image = dir.join("noise.png");
    image.save(&source_image).unwrap();
    let image_pdf = dir.join("noise.pdf");
    convert::images_to_pdf(&[source_image], &image_pdf).unwrap();
    let mut compressed_sizes = Vec::new();
    for (name, level) in [
        ("low", CompressLevel::Low),
        ("medium", CompressLevel::Medium),
        ("high", CompressLevel::High),
    ] {
        let output = dir.join(format!("{name}.pdf"));
        compressed_sizes.push(
            ops::compress(&image_pdf, level, &output)
                .unwrap()
                .bytes_after,
        );
    }
    assert!(compressed_sizes[0] > compressed_sizes[1]);
    assert!(compressed_sizes[1] > compressed_sizes[2]);
}

#[test]
fn conversions() {
    let dir = scratch("convert");
    let pngs =
        convert::pdf_to_images(&fixture(), ImageFormat::Png, 0.25, &dir.join("pngs")).unwrap();
    assert_eq!(pngs.len(), 3);
    assert_eq!(
        convert::pdf_to_images(&fixture(), ImageFormat::Jpeg, 0.25, &dir.join("jpgs"))
            .unwrap()
            .len(),
        3
    );
    let image_pdf = dir.join("images.pdf");
    convert::images_to_pdf(&pngs, &image_pdf).unwrap();
    assert_eq!(ops::page_count(&image_pdf).unwrap(), 3);
    let docx = dir.join("text.docx");
    convert::pdf_to_docx(&fixture(), &docx).unwrap();
    assert!(std::fs::metadata(docx).unwrap().len() > 0);
    let txt = dir.join("office.txt");
    std::fs::write(&txt, "Folio conversion test").unwrap();
    let office = dir.join("office.pdf");
    #[cfg(target_os = "macos")]
    {
        convert::office_to_pdf(&txt, &office).unwrap();
        assert!(ops::page_count(&office).unwrap() > 0);
    }
    #[cfg(not(target_os = "macos"))]
    {
        assert!(convert::office_to_pdf(&txt, &office).is_err());
    }
    assert!(Path::new(&office).parent().unwrap().exists());
    #[cfg(target_os = "macos")]
    {
        let signature = convert::signature_png("Ada Lovelace", 36.0, Color::BLUE).unwrap();
        let signature = image::load_from_memory(&signature).unwrap().to_rgba8();
        assert!(signature.width() > 40 && signature.height() > 20);
        assert!(signature.pixels().any(|px| px[3] > 0));
        assert!(signature.pixels().any(|px| px[3] == 0));
    }
}
