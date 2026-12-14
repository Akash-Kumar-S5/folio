//! Format conversions. Safe to call from a background thread (PDFKit objects are local).
use crate::{PdfDocument, model::*};
use std::path::{Path, PathBuf};

fn stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document")
        .to_owned()
}

/// One image per page, `<stem>-<n>.png|jpg` in out_dir. scale 1.0 = 72 dpi (use ~2.0).
pub fn pdf_to_images(
    input: &Path,
    format: ImageFormat,
    scale: f32,
    out_dir: &Path,
) -> Result<Vec<PathBuf>> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err(FolioError::Other("image scale must be positive".into()));
    }
    std::fs::create_dir_all(out_dir)?;
    let doc = PdfDocument::open(input)?;
    let mut paths = Vec::new();
    for page in 0..doc.page_count() {
        let rendered = doc.render_page(page, scale)?;
        let rgba = image::RgbaImage::from_raw(rendered.width, rendered.height, rendered.rgba)
            .ok_or_else(|| FolioError::Other("PDF renderer returned invalid pixel data".into()))?;
        let ext = if format == ImageFormat::Png {
            "png"
        } else {
            "jpg"
        };
        let path = out_dir.join(format!("{}-{}.{}", stem(input), page + 1, ext));
        match format {
            ImageFormat::Png => image::DynamicImage::ImageRgba8(rgba)
                .save_with_format(&path, image::ImageFormat::Png),
            ImageFormat::Jpeg => image::DynamicImage::ImageRgba8(rgba)
                .to_rgb8()
                .save_with_format(&path, image::ImageFormat::Jpeg),
        }
        .map_err(|e| FolioError::Other(e.to_string()))?;
        paths.push(path);
    }
    Ok(paths)
}

/// JPG / PNG / TIFF (multi-page TIFF => multiple pages) into one PDF, one image per page.
pub fn images_to_pdf(inputs: &[PathBuf], output: &Path) -> Result<()> {
    if inputs.is_empty() {
        return Err(FolioError::Other("at least one image is required".into()));
    }
    use lopdf::{Object, Stream, dictionary};
    let mut doc = lopdf::Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut page_refs = Vec::new();
    for path in inputs {
        let img = image::open(path).map_err(|e| {
            FolioError::Other(format!("could not read image {}: {e}", path.display()))
        })?;
        let rgb = img.to_rgb8();
        let (w, h) = rgb.dimensions();
        if w == 0 || h == 0 {
            return Err(FolioError::Other("image has zero dimensions".into()));
        }
        let mut stream = Stream::new(
            dictionary! {"Type"=>"XObject","Subtype"=>"Image","Width"=>w as i64,"Height"=>h as i64,"ColorSpace"=>"DeviceRGB","BitsPerComponent"=>8},
            rgb.into_raw(),
        );
        let _ = stream.compress();
        let image_id = doc.add_object(stream);
        let content = format!("q\n{} 0 0 {} 0 0 cm\n/Im0 Do\nQ\n", w, h).into_bytes();
        let content_id = doc.add_object(Stream::new(dictionary! {}, content));
        let page_id = doc.new_object_id();
        let resources = dictionary! {"XObject"=>dictionary!{"Im0"=>image_id}};
        let page = dictionary! {"Type"=>"Page","Parent"=>pages_id,"MediaBox"=>vec![0.into(),0.into(),(w as i64).into(),(h as i64).into()],"Resources"=>resources,"Contents"=>content_id};
        doc.objects.insert(page_id, Object::Dictionary(page));
        page_refs.push(Object::Reference(page_id));
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(
            dictionary! {"Type"=>"Pages","Kids"=>page_refs.clone(),"Count"=>page_refs.len() as i64},
        ),
    );
    let catalog = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>pages_id});
    doc.trailer.set("Root", catalog);
    doc.save(output)
        .map_err(|e| FolioError::Other(e.to_string()))?;
    Ok(())
}

/// Text-flow .docx from the PDF's text (paragraphs per page, page breaks between pages).
pub fn pdf_to_docx(input: &Path, output: &Path) -> Result<()> {
    use docx_rs::{BreakType, Docx, Paragraph, Run};
    let doc = PdfDocument::open(input)?;
    let mut result = Docx::new();
    for page in 0..doc.page_count() {
        let text = doc.page_text(page)?;
        for line in text.lines() {
            if !line.trim().is_empty() {
                result = result.add_paragraph(Paragraph::new().add_run(Run::new().add_text(line)));
            }
        }
        if page + 1 < doc.page_count() {
            result = result
                .add_paragraph(Paragraph::new().add_run(Run::new().add_break(BreakType::Page)));
        }
    }
    let file = std::fs::File::create(output)?;
    result
        .pack(file)
        .map_err(|e| FolioError::Other(e.to_string()))?;
    Ok(())
}

/// Render typed signature text into a transparent, tightly cropped PNG.
///
/// Uses the system script fonts in the requested order and falls back to
/// Helvetica Oblique when neither script font is installed.
pub fn signature_png(text: &str, font_size: f32, color: Color) -> Result<Vec<u8>> {
    if text.is_empty() || !font_size.is_finite() || font_size <= 0.0 {
        return Err(FolioError::Other(
            "signature text must be non-empty and font size must be positive".into(),
        ));
    }
    #[cfg(target_os = "macos")]
    {
        use objc2::{AnyThread, rc::Retained, runtime::AnyObject};
        use objc2_app_kit::{
            NSBitmapImageFileType, NSBitmapImageRep, NSCalibratedRGBColorSpace, NSColor, NSFont,
            NSFontAttributeName, NSForegroundColorAttributeName, NSGraphicsContext,
            NSStringDrawing,
        };
        use objc2_foundation::{NSAttributedStringKey, NSData, NSDictionary, NSPoint, NSString};

        let names = ["Snell Roundhand", "Zapfino", "Helvetica-Oblique"];
        let mut font: Option<Retained<NSFont>> = None;
        for name in names {
            let name = NSString::from_str(name);
            font = NSFont::fontWithName_size(&name, font_size as f64);
            if font.is_some() {
                break;
            }
        }
        let font =
            font.ok_or_else(|| FolioError::Other("no signature font is available".into()))?;
        let foreground = NSColor::colorWithSRGBRed_green_blue_alpha(
            color.r as f64 / 255.0,
            color.g as f64 / 255.0,
            color.b as f64 / 255.0,
            color.a as f64 / 255.0,
        );
        let keys: [&NSAttributedStringKey; 2] =
            unsafe { [NSFontAttributeName, NSForegroundColorAttributeName] };
        let values: [&AnyObject; 2] = [&font, &foreground];
        let attributes = NSDictionary::from_slices(&keys, &values);
        let label = NSString::from_str(text);
        let measured = unsafe { label.sizeWithAttributes(Some(&attributes)) };
        let pad = (font_size as f64 * 0.15).ceil().max(1.0);
        let width = (measured.width.ceil() + pad * 2.0).max(1.0) as isize;
        let height = (measured.height.ceil() + pad * 2.0).max(1.0) as isize;
        let bitmap = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                width,
                height,
                8,
                4,
                true,
                false,
                NSCalibratedRGBColorSpace,
                width * 4,
                32,
            )
        }
        .ok_or_else(|| FolioError::Other("could not allocate signature bitmap".into()))?;
        let context =
            NSGraphicsContext::graphicsContextWithBitmapImageRep(&bitmap).ok_or_else(|| {
                FolioError::Other("could not create signature graphics context".into())
            })?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&context));
        unsafe {
            label.drawAtPoint_withAttributes(NSPoint::new(pad, pad), Some(&attributes));
        }
        NSGraphicsContext::restoreGraphicsState_class();
        let empty = NSDictionary::<objc2_app_kit::NSBitmapImageRepPropertyKey, AnyObject>::new();
        let png = unsafe {
            bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &empty)
        }
        .ok_or_else(|| FolioError::Other("could not encode signature PNG".into()))?;
        let bytes: &NSData = &png;
        Ok(bytes.to_vec())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (text, font_size, color);
        Err(FolioError::Unsupported(
            "signature rendering requires macOS AppKit".into(),
        ))
    }
}

/// Convert supported office formats using Apple's textutil and cupsfilter, or LibreOffice.
pub fn office_to_pdf(input: &Path, output: &Path) -> Result<()> {
    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !input.exists() {
        return Err(FolioError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("input not found: {}", input.display()),
        )));
    }
    if ["pptx", "xlsx", "xls"].contains(&ext.as_str()) {
        let soffice = std::env::var_os("PATH")
            .and_then(|p| {
                std::env::split_paths(&p)
                    .map(|d| d.join("soffice"))
                    .find(|p| p.is_file())
            })
            .or_else(|| {
                let p = PathBuf::from("/Applications/LibreOffice.app/Contents/MacOS/soffice");
                p.exists().then_some(p)
            });
        let Some(soffice) = soffice else {
            return Err(FolioError::Unsupported(
                "Install LibreOffice to convert PowerPoint and Excel files".into(),
            ));
        };
        let parent = output.parent().unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent)?;
        let result = std::process::Command::new(soffice)
            .arg("--headless")
            .arg("--convert-to")
            .arg("pdf")
            .arg("--outdir")
            .arg(parent)
            .arg(input)
            .output()?;
        if !result.status.success() {
            return Err(FolioError::Other(
                String::from_utf8_lossy(&result.stderr).into_owned(),
            ));
        }
        let produced = parent.join(format!("{}.pdf", stem(input)));
        if produced != output {
            std::fs::rename(produced, output)?;
        }
        return Ok(());
    }
    if !["docx", "doc", "rtf", "txt", "html", "htm", "odt"].contains(&ext.as_str()) {
        return Err(FolioError::Unsupported(format!(
            "unsupported office file type: .{ext}"
        )));
    }
    #[cfg(target_os = "macos")]
    {
        let html = std::process::Command::new("textutil")
            .args(["-convert", "html", "-stdout"])
            .arg(input)
            .output()?;
        if !html.status.success() {
            return Err(FolioError::Other(
                String::from_utf8_lossy(&html.stderr).into_owned(),
            ));
        }
        let mut child = std::process::Command::new("cupsfilter")
            .args(["-i", "text/html", "-m", "application/pdf"])
            .arg("-")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;
        use std::io::Write;
        child
            .stdin
            .take()
            .ok_or_else(|| FolioError::Other("cupsfilter stdin unavailable".into()))?
            .write_all(&html.stdout)?;
        let result = child.wait_with_output()?;
        if !result.status.success() {
            // Some macOS installs omit the HTML-to-PDF CUPS filter. Keep a useful text-flow
            // conversion available through textutil and the native PDF writer.
            let plain = std::process::Command::new("textutil")
                .args(["-convert", "txt", "-stdout"])
                .arg(input)
                .output()?;
            if !plain.status.success() {
                return Err(FolioError::Other(
                    String::from_utf8_lossy(&plain.stderr).into_owned(),
                ));
            }
            return text_to_pdf(&String::from_utf8_lossy(&plain.stdout), output);
        }
        std::fs::write(output, result.stdout)?;
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (input, output);
        Err(FolioError::Unsupported(
            "office_to_pdf requires macOS textutil and cupsfilter".into(),
        ))
    }
}

fn text_to_pdf(text: &str, output: &Path) -> Result<()> {
    use lopdf::{Document, Object, Stream, dictionary};
    let mut doc = Document::with_version("1.4");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding"
    });
    let resources = dictionary! { "Font" => dictionary! { "F1" => font_id } };
    let mut pages = Vec::<String>::new();
    let mut commands = String::from("BT\n/F1 11 Tf\n48 744 Td\n14 TL\n");
    let mut line_no = 0usize;
    for line in text.lines() {
        let wrapped = line
            .as_bytes()
            .chunks(95)
            .map(|chunk| String::from_utf8_lossy(chunk).to_string())
            .collect::<Vec<_>>();
        for part in wrapped
            .iter()
            .map(String::as_str)
            .chain(if wrapped.is_empty() { Some("") } else { None })
        {
            if line_no == 49 {
                commands.push_str("ET\n");
                pages.push(commands);
                commands = String::from("BT\n/F1 11 Tf\n48 744 Td\n14 TL\n");
                line_no = 0;
            }
            let encoded = part
                .chars()
                .map(|c| if c.is_ascii() { c } else { '?' })
                .collect::<String>()
                .replace('\\', "\\\\")
                .replace('(', "\\(")
                .replace(')', "\\)");
            commands.push('(');
            commands.push_str(&encoded);
            commands.push_str(") Tj T*\n");
            line_no += 1;
        }
    }
    commands.push_str("ET\n");
    pages.push(commands);
    let mut kids = Vec::new();
    for content in pages {
        let stream_id = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
        let page_id = doc.new_object_id();
        doc.objects.insert(page_id, Object::Dictionary(dictionary! {
            "Type" => "Page", "Parent" => pages_id, "MediaBox" => vec![0.into(),0.into(),612.into(),792.into()],
            "Resources" => resources.clone(), "Contents" => stream_id
        }));
        kids.push(Object::Reference(page_id));
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(
            dictionary! {"Type"=>"Pages","Kids"=>kids.clone(),"Count"=>kids.len() as i64},
        ),
    );
    let root = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>pages_id});
    doc.trailer.set("Root", root);
    doc.save(output)
        .map_err(|e| FolioError::Other(e.to_string()))?;
    Ok(())
}
