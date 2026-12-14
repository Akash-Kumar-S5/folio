//! File-in/file-out PDF tools.
use crate::{PdfDocument, model::*};
use std::path::{Path, PathBuf};

/// Returns the files written, named `<stem>-<n>.pdf` in out_dir.
pub fn split(input: &Path, mode: &SplitMode, out_dir: &Path) -> Result<Vec<PathBuf>> {
    let count = page_count(input)?;
    let ranges: Vec<PageRange> = match mode {
        SplitMode::EveryPage => (0..count).map(|i| PageRange { start: i, end: i }).collect(),
        SplitMode::EveryN(n) if *n > 0 => (0..count)
            .step_by(*n)
            .map(|i| PageRange {
                start: i,
                end: (i + n - 1).min(count - 1),
            })
            .collect(),
        SplitMode::EveryN(_) => {
            return Err(FolioError::Other(
                "split page group size must be greater than zero".into(),
            ));
        }
        SplitMode::Ranges(r) => r.clone(),
    };
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document");
    std::fs::create_dir_all(out_dir)?;
    let mut outputs = Vec::new();
    for (i, range) in ranges.iter().enumerate() {
        if range.start > range.end || range.end >= count {
            return Err(FolioError::Other(format!(
                "invalid page range {}..={}",
                range.start, range.end
            )));
        }
        let mut doc = PdfDocument::open(input)?;
        for p in (0..count).rev() {
            if p < range.start || p > range.end {
                doc.delete_page(p)?;
            }
        }
        let path = out_dir.join(format!("{stem}-{}.pdf", i + 1));
        doc.save(&path)?;
        outputs.push(path);
    }
    Ok(outputs)
}

pub fn rotate(input: &Path, degrees: i32, pages: Option<&[usize]>, output: &Path) -> Result<()> {
    if degrees % 90 != 0 {
        return Err(FolioError::Other(
            "rotation must be a multiple of 90 degrees".into(),
        ));
    }
    let mut doc = PdfDocument::open(input)?;
    let count = doc.page_count();
    if let Some(pages) = pages {
        for &p in pages {
            doc.rotate_page(p, degrees)?;
        }
    } else {
        for p in 0..count {
            doc.rotate_page(p, degrees)?;
        }
    }
    doc.save(output)
}

pub fn compress(input: &Path, level: CompressLevel, output: &Path) -> Result<CompressReport> {
    let before = std::fs::metadata(input)?.len();
    let mut doc = lopdf::Document::load(input).map_err(|e| FolioError::Other(e.to_string()))?;
    recompress_images(&mut doc, level)?;
    doc.compress();
    if level == CompressLevel::High {
        doc.prune_objects();
    }
    doc.save(output)
        .map_err(|e| FolioError::Other(e.to_string()))?;
    let after = std::fs::metadata(output)?.len();
    Ok(CompressReport {
        output: output.to_path_buf(),
        bytes_before: before,
        bytes_after: after,
    })
}

fn recompress_images(doc: &mut lopdf::Document, level: CompressLevel) -> Result<()> {
    use image::{DynamicImage, GrayImage, RgbImage};
    use lopdf::{Object, Stream};
    let quality = match level {
        CompressLevel::Low => 92,
        CompressLevel::Medium => 76,
        CompressLevel::High => 52,
    };
    for object in doc.objects.values_mut() {
        let Ok(stream) = object.as_stream_mut() else {
            continue;
        };
        if stream.dict.get(b"Subtype").and_then(Object::as_name).ok() != Some(b"Image".as_slice()) {
            continue;
        }
        if stream.dict.get(b"Decode").is_ok() {
            continue;
        }
        let dimension = |key: &[u8]| {
            stream
                .dict
                .get(key)
                .ok()
                .and_then(|o| {
                    o.as_i64()
                        .ok()
                        .or_else(|| o.as_float().ok().map(|v| v as i64))
                })
                .and_then(|v| u32::try_from(v).ok())
        };
        let (Some(width), Some(height)) = (dimension(b"Width"), dimension(b"Height")) else {
            continue;
        };
        let color_space = stream
            .dict
            .get(b"ColorSpace")
            .and_then(Object::as_name)
            .ok();
        if !matches!(color_space, Some(b"DeviceRGB" | b"DeviceGray")) {
            continue;
        }
        let filter = stream
            .dict
            .get(b"Filter")
            .ok()
            .and_then(|o| o.as_name().ok());
        let image = if filter == Some(b"DCTDecode") {
            image::load_from_memory(&stream.content).ok()
        } else if filter.is_none() || filter == Some(b"FlateDecode") {
            let decoded = stream.decompressed_content().ok();
            match (decoded, color_space) {
                (Some(bytes), Some(b"DeviceRGB")) => {
                    RgbImage::from_raw(width, height, bytes).map(DynamicImage::ImageRgb8)
                }
                (Some(bytes), Some(b"DeviceGray")) => {
                    GrayImage::from_raw(width, height, bytes).map(DynamicImage::ImageLuma8)
                }
                _ => None,
            }
        } else {
            None
        };
        let Some(image) = image else { continue };
        let rgb = image.to_rgb8();
        let mut encoded = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut encoded, quality)
            .encode_image(&DynamicImage::ImageRgb8(rgb))
            .map_err(|e| FolioError::Other(format!("JPEG image compression failed: {e}")))?;
        stream.content = encoded;
        stream
            .dict
            .set("Filter", Object::Name(b"DCTDecode".to_vec()));
        stream.dict.remove(b"DecodeParms");
    }
    Ok(())
}

pub fn watermark(input: &Path, spec: &WatermarkSpec, output: &Path) -> Result<()> {
    use lopdf::{Dictionary, Object, Stream, dictionary};
    let mut pdf = lopdf::Document::load(input).map_err(|e| FolioError::Other(e.to_string()))?;
    let page_ids: Vec<_> = pdf.get_pages().values().copied().collect();
    for page_id in page_ids {
        let (x, y, width, height, rotation) = pdf_page_geometry(&pdf, page_id)?;
        let font_size = spec.font_size.max(1.0);
        // PDF page rotation is clockwise when displayed; counter-rotate the content matrix
        // so angle_deg is measured in the displayed coordinate system.
        let page_angle = (spec.angle_deg + rotation as f32).to_radians();
        let cosine = page_angle.cos();
        let sine = page_angle.sin();
        let text_width = spec.text.chars().count() as f64 * font_size as f64 * 0.55;
        let center_x = x + width / 2.0;
        let center_y = y + height / 2.0;
        let text = spec
            .text
            .chars()
            .map(|c| if c.is_ascii() { c } else { '?' })
            .collect::<String>()
            .replace('\\', "\\\\")
            .replace('(', "\\(")
            .replace(')', "\\)");
        let fill_alpha = spec.opacity.clamp(0.0, 1.0);
        let font_id = pdf.add_object(dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica-Bold","Encoding"=>"WinAnsiEncoding"});
        let state_id =
            pdf.add_object(dictionary! {"Type"=>"ExtGState","ca"=>fill_alpha,"CA"=>fill_alpha});
        let (direct, resource_ids) = pdf
            .get_page_resources(page_id)
            .map_err(|e| FolioError::Other(e.to_string()))?;
        let mut resources = Dictionary::new();
        for id in resource_ids.iter().rev() {
            if let Ok(dict) = pdf.get_object(*id).and_then(Object::as_dict) {
                for (key, value) in dict.iter() {
                    resources.set(key.clone(), value.clone());
                }
            }
        }
        if let Some(dict) = direct {
            for (key, value) in dict.iter() {
                resources.set(key.clone(), value.clone());
            }
        }
        let mut fonts = resource_subdictionary(&pdf, &resources, b"Font")?;
        fonts.set("FolioWatermark", Object::Reference(font_id));
        resources.set("Font", Object::Dictionary(fonts));
        let mut states = resource_subdictionary(&pdf, &resources, b"ExtGState")?;
        states.set("FolioWatermark", Object::Reference(state_id));
        resources.set("ExtGState", Object::Dictionary(states));
        pdf.get_object_mut(page_id)
            .and_then(Object::as_dict_mut)
            .map_err(|e| FolioError::Other(e.to_string()))?
            .set("Resources", Object::Dictionary(resources));
        let tx = center_x - cosine as f64 * text_width / 2.0;
        let ty = center_y - sine as f64 * text_width / 2.0;
        let content = format!(
            "q /FolioWatermark gs {} {} {} rg BT /FolioWatermark {} Tf {} {} {} {} {} {} Tm ({}) Tj ET Q\n",
            spec.color.r as f64 / 255.0,
            spec.color.g as f64 / 255.0,
            spec.color.b as f64 / 255.0,
            font_size,
            cosine,
            sine,
            -sine,
            cosine,
            tx,
            ty,
            text
        );
        let stream_id = pdf.add_object(Stream::new(dictionary! {}, content.into_bytes()));
        let page_dict = pdf
            .get_object_mut(page_id)
            .and_then(Object::as_dict_mut)
            .map_err(|e| FolioError::Other(e.to_string()))?;
        match page_dict.get(b"Contents").cloned() {
            Ok(Object::Array(mut content_ids)) => {
                content_ids.push(Object::Reference(stream_id));
                page_dict.set("Contents", Object::Array(content_ids));
            }
            Ok(old) => page_dict.set(
                "Contents",
                Object::Array(vec![old, Object::Reference(stream_id)]),
            ),
            Err(_) => page_dict.set("Contents", Object::Reference(stream_id)),
        }
    }
    pdf.save(output)
        .map_err(|e| FolioError::Other(e.to_string()))?;
    Ok(())
}

fn resource_subdictionary(
    pdf: &lopdf::Document,
    resources: &lopdf::Dictionary,
    name: &[u8],
) -> Result<lopdf::Dictionary> {
    use lopdf::Object;
    match resources.get(name) {
        Ok(Object::Dictionary(dict)) => Ok(dict.clone()),
        Ok(Object::Reference(id)) => Ok(pdf
            .get_object(*id)
            .and_then(Object::as_dict)
            .map_err(|e| FolioError::Other(e.to_string()))?
            .clone()),
        _ => Ok(lopdf::Dictionary::new()),
    }
}

fn pdf_page_geometry(
    pdf: &lopdf::Document,
    page_id: lopdf::ObjectId,
) -> Result<(f64, f64, f64, f64, i32)> {
    let mut current = page_id;
    let mut media = None;
    let mut rotation = None;
    for _ in 0..32 {
        let dict = pdf
            .get_object(current)
            .and_then(lopdf::Object::as_dict)
            .map_err(|e| FolioError::Other(e.to_string()))?;
        if media.is_none() {
            if let Ok(value) = dict.get(b"MediaBox") {
                let resolved = match value {
                    lopdf::Object::Reference(id) => pdf.get_object(*id).ok(),
                    other => Some(other),
                };
                if let Some(Ok(values)) = resolved.map(lopdf::Object::as_array) {
                    if values.len() >= 4 {
                        let n = |index: usize| {
                            values[index]
                                .as_float()
                                .or_else(|_| values[index].as_i64().map(|v| v as f32))
                                .unwrap_or(0.) as f64
                        };
                        media = Some((n(0), n(1), n(2) - n(0), n(3) - n(1)));
                    }
                }
            }
        }
        if rotation.is_none() {
            rotation = dict
                .get(b"Rotate")
                .ok()
                .and_then(|o| o.as_i64().ok())
                .map(|r| (r as i32).rem_euclid(360));
        }
        if let Ok(parent) = dict.get(b"Parent").and_then(lopdf::Object::as_reference) {
            current = parent;
        } else {
            break;
        }
    }
    let (x, y, w, h) = media.unwrap_or((0., 0., 612., 792.));
    Ok((x, y, w, h, rotation.unwrap_or(0)))
}

pub fn page_count(input: &Path) -> Result<usize> {
    Ok(PdfDocument::open(input)?.page_count())
}

#[cfg(target_os = "macos")]
pub fn merge(inputs: &[PathBuf], output: &Path) -> Result<()> {
    use objc2::{AnyThread, rc::Retained};
    use objc2_foundation::{NSString, NSURL};
    use objc2_pdf_kit::{PDFDocument, PDFPage};
    if inputs.is_empty() {
        return Err(FolioError::Other(
            "merge requires at least one input PDF".into(),
        ));
    }
    let dest = unsafe { PDFDocument::init(PDFDocument::alloc()) };
    let mut at = 0usize;
    for path in inputs {
        let url = unsafe { NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy())) };
        let src = unsafe { PDFDocument::initWithURL(PDFDocument::alloc(), &url) }
            .ok_or_else(|| FolioError::Open(path.clone()))?;
        for i in 0..unsafe { src.pageCount() } {
            let p: Retained<PDFPage> =
                unsafe { src.pageAtIndex(i) }.ok_or(FolioError::PageOutOfRange(i as usize))?;
            unsafe { dest.insertPage_atIndex(&p, at) };
            at += 1;
        }
    }
    if unsafe { dest.writeToFile(&NSString::from_str(&output.to_string_lossy())) } {
        Ok(())
    } else {
        Err(FolioError::Other(
            "PDFKit failed to write merged PDF".into(),
        ))
    }
}
#[cfg(not(target_os = "macos"))]
pub fn merge(inputs: &[PathBuf], output: &Path) -> Result<()> {
    let _ = (inputs, output);
    Err(FolioError::Unsupported(
        "PDF merge requires macOS PDFKit".into(),
    ))
}

/// Resolve the effective media box for a lopdf page, including inherited page-tree values.
#[cfg(not(target_os = "macos"))]
pub(crate) fn size_at(doc: &lopdf::Document, page: usize) -> Result<(f32, f32)> {
    let id = *doc
        .get_pages()
        .values()
        .nth(page)
        .ok_or(FolioError::PageOutOfRange(page))?;
    let mut current = id;
    for _ in 0..32 {
        let dict = doc
            .get_object(current)
            .and_then(lopdf::Object::as_dict)
            .map_err(|e| FolioError::Other(e.to_string()))?;
        if let Ok(b) = dict.get(b"MediaBox").and_then(lopdf::Object::as_array) {
            if b.len() >= 4 {
                let num = |i: usize| -> f32 {
                    b[i].as_float()
                        .or_else(|_| b[i].as_i64().map(|v| v as f32))
                        .unwrap_or(0.)
                };
                return Ok(((num(2) - num(0)).abs(), (num(3) - num(1)).abs()));
            }
        }
        match dict.get(b"Parent").and_then(lopdf::Object::as_reference) {
            Ok(id) => current = id,
            Err(_) => break,
        }
    }
    Ok((612., 792.))
}
