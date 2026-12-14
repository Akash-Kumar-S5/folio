//! An open PDF for the editor. PDFKit objects are intentionally kept on the creating thread.
use crate::model::*;
use std::path::{Path, PathBuf};

#[cfg(target_os = "macos")]
use objc2::{AnyThread, rc::Retained};
#[cfg(target_os = "macos")]
use objc2_app_kit::{NSBezierPath, NSColor, NSFont};
#[cfg(target_os = "macos")]
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
#[cfg(target_os = "macos")]
use objc2_core_graphics::{
    CGBitmapContextCreate, CGBitmapContextGetData, CGColorSpace, CGContext, CGImageAlphaInfo,
    CGImageByteOrderInfo,
};
#[cfg(target_os = "macos")]
use objc2_foundation::{NSData, NSPoint, NSRect, NSSize, NSString, NSURL};
#[cfg(target_os = "macos")]
use objc2_pdf_kit::{
    PDFAnnotation, PDFAnnotationButtonWidget, PDFAnnotationInk, PDFAnnotationLine,
    PDFAnnotationSubtypeWidget, PDFAnnotationTextWidget, PDFAnnotationWidgetSubtypeButton,
    PDFAnnotationWidgetSubtypeText, PDFBorder, PDFDisplayBox, PDFDocument as NativePdfDocument,
    PDFPage, PDFWidgetControlType,
};

pub struct PdfDocument {
    path: Option<PathBuf>,
    /// Original PDF bytes used by content-stream editing before PDFKit rewrites them.
    textedit_source: Vec<u8>,
    textedit_source_is_edited: bool,
    /// Parsed source and per-page spans for text editing (see textedit/cache.rs).
    pub(crate) textedit_cache: crate::textedit::TexteditCache,
    #[cfg(target_os = "macos")]
    native: Retained<NativePdfDocument>,
    #[cfg(not(target_os = "macos"))]
    bytes: Vec<u8>,
}

#[cfg(target_os = "macos")]
fn native_error() -> FolioError {
    FolioError::Other("PDFKit could not read or write this PDF".into())
}

#[cfg(target_os = "macos")]
fn top_left_rect(page: &PDFPage, rect: PdfRect) -> NSRect {
    let b = unsafe { page.boundsForBox(PDFDisplayBox::MediaBox) };
    let x = rect.x as f64;
    let y = rect.y as f64;
    let w = rect.w as f64;
    let h = rect.h as f64;
    let (origin, size) = match (unsafe { page.rotation() } as i32).rem_euclid(360) {
        90 => (
            NSPoint::new(b.origin.x + y, b.origin.y + x),
            NSSize::new(h, w),
        ),
        180 => (
            NSPoint::new(b.origin.x + b.size.width - x - w, b.origin.y + y),
            NSSize::new(w, h),
        ),
        270 => (
            NSPoint::new(
                b.origin.x + b.size.width - y - h,
                b.origin.y + b.size.height - x - w,
            ),
            NSSize::new(h, w),
        ),
        _ => (
            NSPoint::new(b.origin.x + x, b.origin.y + b.size.height - y - h),
            NSSize::new(w, h),
        ),
    };
    NSRect::new(origin, size)
}

#[cfg(target_os = "macos")]
fn displayed_to_pdf_point(page: &PDFPage, x: f32, y: f32) -> NSPoint {
    let b = unsafe { page.boundsForBox(PDFDisplayBox::MediaBox) };
    let (x, y) = (x as f64, y as f64);
    match (unsafe { page.rotation() } as i32).rem_euclid(360) {
        90 => NSPoint::new(b.origin.x + y, b.origin.y + x),
        180 => NSPoint::new(b.origin.x + b.size.width - x, b.origin.y + y),
        270 => NSPoint::new(
            b.origin.x + b.size.width - y,
            b.origin.y + b.size.height - x,
        ),
        _ => NSPoint::new(b.origin.x + x, b.origin.y + b.size.height - y),
    }
}

#[cfg(target_os = "macos")]
fn pdf_rect_to_display(page: &PDFPage, rect: NSRect) -> PdfRect {
    let b = unsafe { page.boundsForBox(PDFDisplayBox::MediaBox) };
    let u = rect.origin.x - b.origin.x;
    let v = rect.origin.y - b.origin.y;
    let w = rect.size.width;
    let h = rect.size.height;
    let (mut x, mut y, mut width, mut height) =
        match (unsafe { page.rotation() } as i32).rem_euclid(360) {
            90 => (v, u, h, w),
            180 => (b.size.width - u - w, v, w, h),
            270 => (b.size.height - v - h, b.size.width - u - w, h, w),
            _ => (u, b.size.height - v - h, w, h),
        };
    // PDFSelection can report text bounds beyond a page edge, especially for rotated text.
    // Text runs are editor hit targets, so expose only the visible displayed-page intersection.
    let rotated = (unsafe { page.rotation() } as i32).rem_euclid(180) == 90;
    let display_width = if rotated { b.size.height } else { b.size.width };
    let display_height = if rotated { b.size.width } else { b.size.height };
    let right = (x + width).clamp(0.0, display_width);
    let bottom = (y + height).clamp(0.0, display_height);
    x = x.clamp(0.0, display_width);
    y = y.clamp(0.0, display_height);
    width = (right - x).max(0.0);
    height = (bottom - y).max(0.0);
    PdfRect::new(x as f32, y as f32, width as f32, height as f32)
}

#[cfg(target_os = "macos")]
fn add_raster_images(
    pdf: &mut lopdf::Document,
    images: &[(usize, PdfRect, Vec<u8>)],
) -> Result<()> {
    use lopdf::{Dictionary, Object, Stream, dictionary};
    for (image_index, (page_index, rect, bytes)) in images.iter().enumerate() {
        let page_id = *pdf
            .get_pages()
            .values()
            .nth(*page_index)
            .ok_or(FolioError::PageOutOfRange(*page_index))?;
        let decoded = image::load_from_memory(bytes)
            .map_err(|e| FolioError::Other(format!("invalid annotation image: {e}")))?
            .into_rgba8();
        let (width, height) = decoded.dimensions();
        let has_alpha = decoded.pixels().any(|pixel| pixel[3] != 255);
        let mut rgb = Vec::with_capacity((width * height * 3) as usize);
        let mut alpha = Vec::with_capacity((width * height) as usize);
        for pixel in decoded.pixels() {
            rgb.extend_from_slice(&pixel.0[..3]);
            alpha.push(pixel[3]);
        }
        let mask_id = if has_alpha {
            let mut mask = Stream::new(
                dictionary! {
                    "Type"=>"XObject", "Subtype"=>"Image", "Width"=>width as i64, "Height"=>height as i64,
                    "ColorSpace"=>"DeviceGray", "BitsPerComponent"=>8
                },
                alpha,
            );
            mask.compress()
                .map_err(|e| FolioError::Other(e.to_string()))?;
            Some(pdf.add_object(mask))
        } else {
            None
        };
        let mut image_dict = dictionary! {
            "Type"=>"XObject", "Subtype"=>"Image", "Width"=>width as i64, "Height"=>height as i64,
            "ColorSpace"=>"DeviceRGB", "BitsPerComponent"=>8
        };
        if let Some(mask_id) = mask_id {
            image_dict.set("SMask", Object::Reference(mask_id));
        }
        let mut stream = Stream::new(image_dict, rgb);
        stream
            .compress()
            .map_err(|e| FolioError::Other(e.to_string()))?;
        let image_id = pdf.add_object(stream);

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
        let mut xobjects = match resources.get(b"XObject") {
            Ok(Object::Dictionary(dict)) => dict.clone(),
            Ok(Object::Reference(id)) => pdf
                .get_object(*id)
                .and_then(Object::as_dict)
                .map_err(|e| FolioError::Other(e.to_string()))?
                .clone(),
            _ => Dictionary::new(),
        };
        let resource_name = format!("FolioImage{image_index}");
        xobjects.set(
            resource_name.as_bytes().to_vec(),
            Object::Reference(image_id),
        );
        resources.set("XObject", Object::Dictionary(xobjects));
        pdf.get_object_mut(page_id)
            .and_then(Object::as_dict_mut)
            .map_err(|e| FolioError::Other(e.to_string()))?
            .set("Resources", Object::Dictionary(resources));
        let (box_x, box_y, box_w, box_h, rotation) = pdf_page_geometry(pdf, page_id)?;
        let (a, b, c, d, e, f) = match rotation {
            90 => (
                0.,
                rect.w,
                -rect.h,
                0.,
                box_x + rect.y as f64 + rect.h as f64,
                box_y + rect.x as f64,
            ),
            180 => (
                -rect.w,
                0.,
                0.,
                -rect.h,
                box_x + box_w - rect.x as f64,
                box_y + rect.y as f64 + rect.h as f64,
            ),
            270 => (
                0.,
                -rect.w,
                rect.h,
                0.,
                box_x + box_w - rect.y as f64 - rect.h as f64,
                box_y + box_h - rect.x as f64,
            ),
            _ => (
                rect.w,
                0.,
                0.,
                rect.h,
                box_x + rect.x as f64,
                box_y + box_h - rect.y as f64 - rect.h as f64,
            ),
        };
        let content = format!("q\n{a} {b} {c} {d} {e} {f} cm\n/{resource_name} Do\nQ\n");
        pdf.add_page_contents(page_id, content.into_bytes())
            .map_err(|e| FolioError::Other(e.to_string()))?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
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
                let value = match value {
                    lopdf::Object::Reference(id) => pdf.get_object(*id).ok(),
                    value => Some(value),
                };
                if let Some(Ok(values)) = value.map(lopdf::Object::as_array) {
                    if values.len() >= 4 {
                        let number = |index: usize| {
                            values[index]
                                .as_float()
                                .or_else(|_| values[index].as_i64().map(|v| v as f32))
                                .unwrap_or(0.) as f64
                        };
                        media = Some((
                            number(0),
                            number(1),
                            number(2) - number(0),
                            number(3) - number(1),
                        ));
                    }
                }
            }
        }
        if rotation.is_none() {
            rotation = dict
                .get(b"Rotate")
                .ok()
                .and_then(|r| r.as_i64().ok())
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

impl PdfDocument {
    pub(crate) fn textedit_source_bytes(&self) -> Vec<u8> {
        self.textedit_source.clone()
    }

    fn refresh_textedit_source(&mut self) -> Result<()> {
        #[cfg(target_os = "macos")]
        {
            let data = unsafe { self.native.dataRepresentation() }.ok_or_else(native_error)?;
            self.textedit_source = data.to_vec();
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.textedit_source = self.bytes.clone();
        }
        self.textedit_source_is_edited = false;
        self.textedit_cache.clear();
        Ok(())
    }

    pub(crate) fn reload_from_pdf_bytes(&mut self, bytes: &[u8]) -> Result<()> {
        self.reload_from_pdf_bytes_keeping_cache(bytes)?;
        self.textedit_cache.clear();
        Ok(())
    }

    fn reload_from_pdf_bytes_keeping_cache(&mut self, bytes: &[u8]) -> Result<()> {
        #[cfg(target_os = "macos")]
        {
            let data = NSData::with_bytes(bytes);
            self.native =
                unsafe { NativePdfDocument::initWithData(NativePdfDocument::alloc(), &data) }
                    .ok_or_else(|| {
                        FolioError::Other("PDFKit could not reload edited PDF data".into())
                    })?;
        }
        #[cfg(not(target_os = "macos"))]
        {
            lopdf::Document::load_mem(bytes).map_err(|e| FolioError::Other(e.to_string()))?;
            self.bytes = bytes.to_vec();
        }
        self.textedit_source = bytes.to_vec();
        self.textedit_source_is_edited = true;
        Ok(())
    }

    /// Like `reload_from_pdf_bytes` after an edit that changed only `page`'s
    /// content streams: other pages keep their cached spans.
    pub(crate) fn reload_after_page_edit(&mut self, bytes: &[u8], page: usize) -> Result<()> {
        self.reload_from_pdf_bytes_keeping_cache(bytes)?;
        self.textedit_cache.invalidate_page(page);
        Ok(())
    }

    /// Borrow the text-edit source without copying it.
    pub(crate) fn textedit_source_ref(&self) -> &[u8] {
        &self.textedit_source
    }

    pub fn open(path: &Path) -> Result<Self> {
        #[cfg(target_os = "macos")]
        {
            let source = std::fs::read(path).map_err(|_| FolioError::Open(path.to_path_buf()))?;
            let url =
                unsafe { NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy())) };
            let native =
                unsafe { NativePdfDocument::initWithURL(NativePdfDocument::alloc(), &url) }
                    .ok_or_else(|| FolioError::Open(path.to_path_buf()))?;
            Ok(Self {
                path: Some(path.to_path_buf()),
                textedit_source: source,
                textedit_source_is_edited: false,
                textedit_cache: Default::default(),
                native,
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            let bytes = std::fs::read(path).map_err(|_| FolioError::Open(path.to_path_buf()))?;
            Ok(Self {
                path: Some(path.to_path_buf()),
                textedit_source: bytes.clone(),
                textedit_source_is_edited: false,
                textedit_cache: Default::default(),
                bytes,
            })
        }
    }
    pub fn open_bytes(bytes: &[u8]) -> Result<Self> {
        #[cfg(target_os = "macos")]
        {
            let data = NSData::with_bytes(bytes);
            let native =
                unsafe { NativePdfDocument::initWithData(NativePdfDocument::alloc(), &data) }
                    .ok_or_else(|| FolioError::Other("invalid PDF data".into()))?;
            Ok(Self {
                path: None,
                textedit_source: bytes.to_vec(),
                textedit_source_is_edited: false,
                textedit_cache: Default::default(),
                native,
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            lopdf::Document::load_mem(bytes).map_err(|e| FolioError::Other(e.to_string()))?;
            Ok(Self {
                path: None,
                textedit_source: bytes.to_vec(),
                textedit_source_is_edited: false,
                textedit_cache: Default::default(),
                bytes: bytes.to_vec(),
            })
        }
    }
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
    pub fn page_count(&self) -> usize {
        #[cfg(target_os = "macos")]
        {
            unsafe { self.native.pageCount() as usize }
        }
        #[cfg(not(target_os = "macos"))]
        {
            lopdf::Document::load_mem(&self.bytes)
                .map(|d| d.get_pages().len())
                .unwrap_or(0)
        }
    }
    pub fn page_size(&self, page: usize) -> Result<PageSize> {
        if page >= self.page_count() {
            return Err(FolioError::PageOutOfRange(page));
        }
        #[cfg(target_os = "macos")]
        {
            let p = unsafe { self.native.pageAtIndex(page as _) }
                .ok_or(FolioError::PageOutOfRange(page))?;
            let r = unsafe { p.boundsForBox(PDFDisplayBox::MediaBox) };
            let rotated = (unsafe { p.rotation() } as i32).rem_euclid(180) == 90;
            Ok(PageSize {
                width: if rotated {
                    r.size.height as f32
                } else {
                    r.size.width as f32
                },
                height: if rotated {
                    r.size.width as f32
                } else {
                    r.size.height as f32
                },
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            let doc = lopdf::Document::load_mem(&self.bytes)
                .map_err(|e| FolioError::Other(e.to_string()))?;
            let (w, h) = crate::ops::size_at(&doc, page)?;
            Ok(PageSize {
                width: w,
                height: h,
            })
        }
    }
    /// Render a page; scale 1.0 = 72 dpi. Annotations already in the file are drawn.
    pub fn render_page(&self, page: usize, scale: f32) -> Result<RenderedPage> {
        if page >= self.page_count() {
            return Err(FolioError::PageOutOfRange(page));
        }
        if !scale.is_finite() || scale <= 0.0 {
            return Err(FolioError::Other("render scale must be positive".into()));
        }
        #[cfg(target_os = "macos")]
        {
            let p = unsafe { self.native.pageAtIndex(page as _) }
                .ok_or(FolioError::PageOutOfRange(page))?;
            let size = self.page_size(page)?;
            let width = ((size.width * scale).ceil() as u32).max(1);
            let height = ((size.height * scale).ceil() as u32).max(1);
            let row_bytes = (width as usize).checked_mul(4).ok_or_else(native_error)?;
            let byte_len = row_bytes
                .checked_mul(height as usize)
                .ok_or_else(native_error)?;
            let color_space = CGColorSpace::new_device_rgb().ok_or_else(native_error)?;
            let bitmap_info =
                CGImageAlphaInfo::PremultipliedLast.0 | CGImageByteOrderInfo::Order32Big.0;
            let context = unsafe {
                CGBitmapContextCreate(
                    std::ptr::null_mut(),
                    width as usize,
                    height as usize,
                    8,
                    row_bytes,
                    Some(&color_space),
                    bitmap_info,
                )
            }
            .ok_or_else(native_error)?;
            CGContext::set_rgb_fill_color(Some(&context), 1., 1., 1., 1.);
            CGContext::fill_rect(
                Some(&context),
                CGRect::new(
                    CGPoint::new(0., 0.),
                    CGSize::new(width as f64, height as f64),
                ),
            );
            // PDFKit adjusts the drawing CTM for PDF page coordinates; in this bitmap context its
            // copied row order is already top-first, so a second vertical flip would invert it.
            CGContext::scale_ctm(Some(&context), scale as f64, scale as f64);
            unsafe { p.drawWithBox_toContext(PDFDisplayBox::MediaBox, &context) };
            let data = CGBitmapContextGetData(Some(&context));
            if data.is_null() {
                return Err(native_error());
            }
            // One contiguous copy replaces the previous TIFF encode/decode and per-pixel ObjC calls.
            let mut rgba =
                unsafe { std::slice::from_raw_parts(data.cast::<u8>(), byte_len) }.to_vec();
            // CoreGraphics stores premultiplied RGBA. Convert in place to the straight RGBA API form.
            for px in rgba.chunks_exact_mut(4) {
                let alpha = px[3] as u16;
                if alpha == 0 {
                    px[0] = 0;
                    px[1] = 0;
                    px[2] = 0;
                } else if alpha < 255 {
                    for channel in &mut px[..3] {
                        *channel = ((*channel as u16 * 255 + alpha / 2) / alpha).min(255) as u8;
                    }
                }
            }
            Ok(RenderedPage {
                width,
                height,
                rgba,
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            Err(FolioError::Unsupported(
                "PDF rendering requires macOS PDFKit".into(),
            ))
        }
    }
    pub fn text_runs(&self, page: usize) -> Result<Vec<TextRun>> {
        if page >= self.page_count() {
            return Err(FolioError::PageOutOfRange(page));
        }
        #[cfg(target_os = "macos")]
        {
            let p = unsafe { self.native.pageAtIndex(page as _) }
                .ok_or(FolioError::PageOutOfRange(page))?;
            let Some(all) = (unsafe { self.native.selectionForEntireDocument() }) else {
                return Ok(vec![]);
            };
            let selection =
                unsafe { p.selectionForRect(unsafe { p.boundsForBox(PDFDisplayBox::MediaBox) }) };
            let Some(selection) = selection else {
                return Ok(vec![]);
            };
            let lines = unsafe { selection.selectionsByLine() };
            let mut out = Vec::new();
            for line in lines.iter() {
                let txt = unsafe { line.string() }
                    .map(|s| s.to_string())
                    .unwrap_or_default()
                    .trim()
                    .to_owned();
                if txt.is_empty() {
                    continue;
                }
                let b = unsafe { line.boundsForPage(&p) };
                let rect = pdf_rect_to_display(&p, b);
                out.push(TextRun {
                    page,
                    rect,
                    text: txt,
                    font_size: b.size.height as f32,
                });
            }
            let _ = all;
            Ok(out)
        }
        #[cfg(not(target_os = "macos"))]
        {
            let doc = lopdf::Document::load_mem(&self.bytes)
                .map_err(|e| FolioError::Other(e.to_string()))?;
            Ok(vec![])
        }
    }
    pub fn page_text(&self, page: usize) -> Result<String> {
        if page >= self.page_count() {
            return Err(FolioError::PageOutOfRange(page));
        }
        #[cfg(target_os = "macos")]
        {
            let p = unsafe { self.native.pageAtIndex(page as _) }
                .ok_or(FolioError::PageOutOfRange(page))?;
            Ok(unsafe { p.string() }
                .map(|s| s.to_string())
                .unwrap_or_default())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let doc = lopdf::Document::load_mem(&self.bytes)
                .map_err(|e| FolioError::Other(e.to_string()))?;
            let pages = doc.get_pages();
            let id = *pages
                .values()
                .nth(page)
                .ok_or(FolioError::PageOutOfRange(page))?;
            Ok(doc.extract_text(&[id.0]).unwrap_or_default())
        }
    }
    pub fn rotate_page(&mut self, page: usize, degrees: i32) -> Result<()> {
        if page >= self.page_count() {
            return Err(FolioError::PageOutOfRange(page));
        }
        if degrees % 90 != 0 {
            return Err(FolioError::Other(
                "rotation must be a multiple of 90 degrees".into(),
            ));
        }
        #[cfg(target_os = "macos")]
        {
            let p = unsafe { self.native.pageAtIndex(page as _) }
                .ok_or(FolioError::PageOutOfRange(page))?;
            let v = (unsafe { p.rotation() } as i32 + degrees).rem_euclid(360);
            unsafe { p.setRotation(v as _) };
            self.refresh_textedit_source()?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let mut d = lopdf::Document::load_mem(&self.bytes)
                .map_err(|e| FolioError::Other(e.to_string()))?;
            let id = *d
                .get_pages()
                .values()
                .nth(page)
                .ok_or(FolioError::PageOutOfRange(page))?;
            d.add_page_contents(id, format!("% Folio rotation {degrees}\n").into_bytes());
            self.bytes = d.to_vec().map_err(|e| FolioError::Other(e.to_string()))?;
            Ok(())
        }
    }
    pub fn delete_page(&mut self, page: usize) -> Result<()> {
        if page >= self.page_count() {
            return Err(FolioError::PageOutOfRange(page));
        }
        #[cfg(target_os = "macos")]
        {
            unsafe { self.native.removePageAtIndex(page as _) };
            self.refresh_textedit_source()?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            Err(FolioError::Unsupported(
                "page editing requires macOS PDFKit".into(),
            ))
        }
    }
    pub fn move_page(&mut self, from: usize, to: usize) -> Result<()> {
        if from >= self.page_count() {
            return Err(FolioError::PageOutOfRange(from));
        }
        if to >= self.page_count() {
            return Err(FolioError::PageOutOfRange(to));
        }
        #[cfg(target_os = "macos")]
        {
            let p = unsafe { self.native.pageAtIndex(from as _) }
                .ok_or(FolioError::PageOutOfRange(from))?;
            unsafe {
                self.native.removePageAtIndex(from as _);
                self.native.insertPage_atIndex(&p, to as _)
            };
            self.refresh_textedit_source()?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            Err(FolioError::Unsupported(
                "page editing requires macOS PDFKit".into(),
            ))
        }
    }
    pub fn insert_blank_page(&mut self, at: usize) -> Result<()> {
        if at > self.page_count() {
            return Err(FolioError::PageOutOfRange(at));
        }
        #[cfg(target_os = "macos")]
        {
            let size = if self.page_count() > 0 {
                self.page_size(at.min(self.page_count() - 1))?
            } else {
                PageSize {
                    width: 612.0,
                    height: 792.0,
                }
            };
            let p = unsafe { PDFPage::init(PDFPage::alloc()) };
            unsafe {
                p.setBounds_forBox(
                    NSRect::new(
                        NSPoint::new(0., 0.),
                        NSSize::new(size.width as f64, size.height as f64),
                    ),
                    PDFDisplayBox::MediaBox,
                );
                self.native.insertPage_atIndex(&p, at as _)
            };
            self.refresh_textedit_source()?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            Err(FolioError::Unsupported(
                "page editing requires macOS PDFKit".into(),
            ))
        }
    }
    pub fn form_fields(&self) -> Result<Vec<FormFieldInfo>> {
        #[cfg(target_os = "macos")]
        {
            let mut fields = Vec::new();
            for page_index in 0..self.page_count() {
                let page = unsafe { self.native.pageAtIndex(page_index as _) }
                    .ok_or(FolioError::PageOutOfRange(page_index))?;
                for annotation in unsafe { page.annotations() }.iter() {
                    let Some(name) = (unsafe { annotation.fieldName() }) else {
                        continue;
                    };
                    let bounds = unsafe { annotation.bounds() };
                    let control = unsafe { annotation.widgetControlType() };
                    fields.push(FormFieldInfo {
                        page: page_index,
                        rect: pdf_rect_to_display(&page, bounds),
                        name: name.to_string(),
                        kind: if control == PDFWidgetControlType::CheckBoxControl {
                            FieldKind::Checkbox
                        } else {
                            FieldKind::Text
                        },
                        value: unsafe { annotation.widgetStringValue() }
                            .map(|v| v.to_string())
                            .unwrap_or_default(),
                    });
                }
            }
            Ok(fields)
        }
        #[cfg(not(target_os = "macos"))]
        {
            Ok(vec![])
        }
    }
    pub fn set_form_value(&mut self, name: &str, value: &str) -> Result<()> {
        #[cfg(target_os = "macos")]
        {
            for page_index in 0..self.page_count() {
                let page = unsafe { self.native.pageAtIndex(page_index as _) }
                    .ok_or(FolioError::PageOutOfRange(page_index))?;
                for annotation in unsafe { page.annotations() }.iter() {
                    if unsafe { annotation.fieldName() }.is_some_and(|n| n.to_string() == name) {
                        unsafe {
                            annotation.setWidgetStringValue(Some(&NSString::from_str(value)))
                        };
                        self.refresh_textedit_source()?;
                        return Ok(());
                    }
                }
            }
            Err(FolioError::Other(format!(
                "form field '{name}' was not found"
            )))
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (name, value);
            Err(FolioError::Unsupported(
                "form fields require macOS PDFKit".into(),
            ))
        }
    }
    pub fn apply_annotations(&mut self, annotations: &[Annotation]) -> Result<()> {
        #[cfg(target_os = "macos")]
        {
            let mut raster_images = Vec::new();
            for a in annotations {
                let page = a.page();
                let p = unsafe { self.native.pageAtIndex(page as _) }
                    .ok_or(FolioError::PageOutOfRange(page))?;
                if let Annotation::Image { rect, bytes, .. } = a {
                    raster_images.push((page, *rect, bytes.clone()));
                    continue;
                }
                if let Annotation::FormField {
                    rect,
                    kind,
                    name,
                    value,
                    ..
                } = a
                {
                    let bounds = top_left_rect(&p, *rect);
                    let field_name = NSString::from_str(name);
                    let field_value = NSString::from_str(value);
                    match kind {
                        FieldKind::Text => {
                            let ann = unsafe {
                                PDFAnnotationTextWidget::initWithBounds_forType_withProperties(
                                    PDFAnnotationTextWidget::alloc(),
                                    bounds,
                                    PDFAnnotationSubtypeWidget,
                                    None,
                                )
                            };
                            unsafe {
                                ann.setFieldName(Some(&field_name));
                                ann.setWidgetFieldType(PDFAnnotationWidgetSubtypeText);
                                ann.setWidgetStringValue(Some(&field_value));
                                p.addAnnotation(&ann);
                            }
                        }
                        FieldKind::Checkbox => {
                            let ann = unsafe {
                                PDFAnnotationButtonWidget::initWithBounds_forType_withProperties(
                                    PDFAnnotationButtonWidget::alloc(),
                                    bounds,
                                    PDFAnnotationSubtypeWidget,
                                    None,
                                )
                            };
                            unsafe {
                                ann.setFieldName(Some(&field_name));
                                ann.setWidgetFieldType(PDFAnnotationWidgetSubtypeButton);
                                ann.setWidgetControlType(PDFWidgetControlType::CheckBoxControl);
                                ann.setWidgetStringValue(Some(&field_value));
                                p.addAnnotation(&ann);
                            }
                        }
                    }
                    continue;
                }
                if let Annotation::Line {
                    from,
                    to,
                    color,
                    width,
                    ..
                } = a
                {
                    let bounds = top_left_rect(
                        &p,
                        PdfRect::new(
                            from.0.min(to.0),
                            from.1.min(to.1),
                            (to.0 - from.0).abs().max(1.),
                            (to.1 - from.1).abs().max(1.),
                        ),
                    );
                    let annotation_type = NSString::from_str("Line");
                    let ann = unsafe {
                        PDFAnnotationLine::initWithBounds_forType_withProperties(
                            PDFAnnotationLine::alloc(),
                            bounds,
                            &annotation_type,
                            None,
                        )
                    };
                    let nscolor = NSColor::colorWithRed_green_blue_alpha(
                        color.r as f64 / 255.,
                        color.g as f64 / 255.,
                        color.b as f64 / 255.,
                        color.a as f64 / 255.,
                    );
                    unsafe {
                        ann.setStartPoint(displayed_to_pdf_point(&p, from.0, from.1));
                        ann.setEndPoint(displayed_to_pdf_point(&p, to.0, to.1));
                        ann.setColor(&nscolor);
                        let border = PDFBorder::init(PDFBorder::alloc());
                        border.setLineWidth(*width as f64);
                        ann.setBorder(Some(&border));
                        p.addAnnotation(&ann);
                    }
                    continue;
                }
                if let Annotation::Ink {
                    strokes,
                    color,
                    width,
                    ..
                } = a
                {
                    let points: Vec<(f32, f32)> = strokes.iter().flatten().copied().collect();
                    let bounds = if points.is_empty() {
                        PdfRect::new(0., 0., 1., 1.)
                    } else {
                        let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
                        let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
                        let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
                        let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
                        PdfRect::new(
                            min_x,
                            min_y,
                            (max_x - min_x).max(1.),
                            (max_y - min_y).max(1.),
                        )
                    };
                    let annotation_type = NSString::from_str("Ink");
                    let ann = unsafe {
                        PDFAnnotationInk::initWithBounds_forType_withProperties(
                            PDFAnnotationInk::alloc(),
                            top_left_rect(&p, bounds),
                            &annotation_type,
                            None,
                        )
                    };
                    let nscolor = NSColor::colorWithRed_green_blue_alpha(
                        color.r as f64 / 255.,
                        color.g as f64 / 255.,
                        color.b as f64 / 255.,
                        color.a as f64 / 255.,
                    );
                    unsafe {
                        ann.setColor(&nscolor);
                        let border = PDFBorder::init(PDFBorder::alloc());
                        border.setLineWidth(*width as f64);
                        ann.setBorder(Some(&border));
                        for stroke in strokes {
                            let path = NSBezierPath::init(NSBezierPath::alloc());
                            path.setLineWidth(*width as f64);
                            if let Some(first) = stroke.first() {
                                path.moveToPoint(displayed_to_pdf_point(&p, first.0, first.1));
                                for point in &stroke[1..] {
                                    path.lineToPoint(displayed_to_pdf_point(&p, point.0, point.1));
                                }
                                ann.addBezierPath(Some(&path));
                            }
                        }
                        p.addAnnotation(&ann);
                    }
                    continue;
                }
                let (rect, subtype, color, contents) = match a {
                    Annotation::Text {
                        rect, text, color, ..
                    } => (*rect, "FreeText", *color, Some(text.as_str())),
                    Annotation::Whiteout { rect, color, .. } => (*rect, "Square", *color, None),
                    Annotation::Highlight { rect, color, .. } => (*rect, "Highlight", *color, None),
                    Annotation::Rect { rect, stroke, .. } => (*rect, "Square", *stroke, None),
                    Annotation::Ellipse { rect, stroke, .. } => (*rect, "Circle", *stroke, None),
                    Annotation::Line {
                        from, to, color, ..
                    } => (
                        PdfRect::new(
                            from.0.min(to.0),
                            from.1.min(to.1),
                            (to.0 - from.0).abs().max(1.0),
                            (to.1 - from.1).abs().max(1.0),
                        ),
                        "Line",
                        *color,
                        None,
                    ),
                    Annotation::Ink { strokes, color, .. } => {
                        let pts = strokes.iter().flatten().copied().collect::<Vec<_>>();
                        let (x, y, w, h) = if pts.is_empty() {
                            (0., 0., 1., 1.)
                        } else {
                            let x = pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
                            let y = pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
                            let xx = pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
                            let yy = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
                            (x, y, (xx - x).max(1.), (yy - y).max(1.))
                        };
                        (PdfRect::new(x, y, w, h), "Ink", *color, None)
                    }
                    Annotation::Image { rect, .. } => (*rect, "Stamp", Color::BLACK, None),
                    Annotation::FormField { rect, value, .. } => {
                        (*rect, "Widget", Color::BLACK, Some(value.as_str()))
                    }
                };
                let bounds = top_left_rect(&p, rect);
                let s = NSString::from_str(subtype);
                let ann = unsafe {
                    PDFAnnotation::initWithBounds_forType_withProperties(
                        PDFAnnotation::alloc(),
                        bounds,
                        &s,
                        None,
                    )
                };
                let nscolor = unsafe {
                    NSColor::colorWithRed_green_blue_alpha(
                        color.r as f64 / 255.,
                        color.g as f64 / 255.,
                        color.b as f64 / 255.,
                        color.a as f64 / 255.,
                    )
                };
                unsafe {
                    ann.setColor(&nscolor);
                    match a {
                        Annotation::Text {
                            font_size,
                            font,
                            bold,
                            italic,
                            ..
                        } => {
                            let family = match font {
                                FontFamily::Helvetica => "Helvetica",
                                FontFamily::Times => "Times",
                                FontFamily::Courier => "Courier",
                            };
                            let name = match (*bold, *italic) {
                                (true, true) => format!("{family}-BoldOblique"),
                                (true, false) => format!("{family}-Bold"),
                                (false, true) => format!("{family}-Oblique"),
                                (false, false) => family.to_owned(),
                            };
                            if let Some(font) = NSFont::fontWithName_size(
                                &NSString::from_str(&name),
                                *font_size as f64,
                            ) {
                                ann.setFont(Some(&font));
                            }
                            ann.setFontColor(Some(&nscolor));
                        }
                        Annotation::Whiteout { .. } => {
                            ann.setInteriorColor(Some(&nscolor));
                            let border = PDFBorder::init(PDFBorder::alloc());
                            border.setLineWidth(0.0);
                            ann.setBorder(Some(&border));
                        }
                        Annotation::Rect {
                            fill: Some(fill), ..
                        }
                        | Annotation::Ellipse {
                            fill: Some(fill), ..
                        } => {
                            let fill = NSColor::colorWithRed_green_blue_alpha(
                                fill.r as f64 / 255.,
                                fill.g as f64 / 255.,
                                fill.b as f64 / 255.,
                                fill.a as f64 / 255.,
                            );
                            ann.setInteriorColor(Some(&fill));
                        }
                        Annotation::Rect { width, .. }
                        | Annotation::Ellipse { width, .. }
                        | Annotation::Line { width, .. }
                        | Annotation::Ink { width, .. } => {
                            let border = PDFBorder::init(PDFBorder::alloc());
                            border.setLineWidth(*width as f64);
                            ann.setBorder(Some(&border));
                        }
                        _ => {}
                    }
                    if let Some(t) = contents {
                        ann.setContents(Some(&NSString::from_str(t)));
                    }
                    p.addAnnotation(&ann)
                };
            }
            if !raster_images.is_empty() {
                let data = unsafe { self.native.dataRepresentation() }.ok_or_else(native_error)?;
                let mut pdf = lopdf::Document::load_mem(&data.to_vec())
                    .map_err(|e| FolioError::Other(e.to_string()))?;
                add_raster_images(&mut pdf, &raster_images)?;
                let mut bytes = Vec::new();
                pdf.save_to(&mut bytes)
                    .map_err(|e| FolioError::Other(e.to_string()))?;
                let data = NSData::with_bytes(&bytes);
                self.native =
                    unsafe { NativePdfDocument::initWithData(NativePdfDocument::alloc(), &data) }
                        .ok_or_else(native_error)?;
            }
            self.refresh_textedit_source()?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = annotations;
            Err(FolioError::Unsupported(
                "annotations require macOS PDFKit".into(),
            ))
        }
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        #[cfg(target_os = "macos")]
        {
            std::fs::write(path, &self.textedit_source).map_err(FolioError::Io)
        }
        #[cfg(not(target_os = "macos"))]
        {
            std::fs::write(path, &self.bytes).map_err(FolioError::Io)
        }
    }

    /// Save a copy with editor annotations without changing this document.
    pub fn save_with_annotations(&self, path: &Path, annotations: &[Annotation]) -> Result<()> {
        if annotations.is_empty() {
            return self.save(path);
        }
        #[cfg(target_os = "macos")]
        {
            use lopdf::{Document, Object, ObjectId};
            use std::collections::{HashMap, HashSet};

            fn import(
                source: &Document,
                destination: &mut Document,
                object: Object,
                ids: &mut HashMap<ObjectId, ObjectId>,
            ) -> Result<Object> {
                Ok(match object {
                    Object::Reference(id) => {
                        if let Some(mapped) = ids.get(&id) {
                            Object::Reference(*mapped)
                        } else {
                            let original = source
                                .get_object(id)
                                .map_err(|error| FolioError::Other(error.to_string()))?
                                .clone();
                            let new_id = destination
                                .try_add_object(Object::Null)
                                .map_err(|error| FolioError::Other(error.to_string()))?;
                            ids.insert(id, new_id);
                            let copied = import(source, destination, original, ids)?;
                            destination.set_object(new_id, copied);
                            Object::Reference(new_id)
                        }
                    }
                    Object::Array(values) => Object::Array(
                        values
                            .into_iter()
                            .map(|value| import(source, destination, value, ids))
                            .collect::<Result<Vec<_>>>()?,
                    ),
                    Object::Dictionary(mut dictionary) => {
                        for (_, value) in dictionary.iter_mut() {
                            *value = import(source, destination, value.clone(), ids)?;
                        }
                        Object::Dictionary(dictionary)
                    }
                    Object::Stream(mut stream) => {
                        for (_, value) in stream.dict.iter_mut() {
                            *value = import(source, destination, value.clone(), ids)?;
                        }
                        Object::Stream(stream)
                    }
                    value => value,
                })
            }

            fn resources(source: &Document, page: ObjectId) -> Result<Option<Object>> {
                let mut current = page;
                let mut seen = HashSet::new();
                loop {
                    if !seen.insert(current) {
                        return Err(FolioError::Other("PDF page tree contains a cycle".into()));
                    }
                    let node = source
                        .get_dictionary(current)
                        .map_err(|error| FolioError::Other(error.to_string()))?;
                    if let Ok(value) = node.get(b"Resources") {
                        return Ok(Some(value.clone()));
                    }
                    match node.get(b"Parent").and_then(Object::as_reference) {
                        Ok(parent) => current = parent,
                        Err(_) => return Ok(None),
                    }
                }
            }

            let source = Document::load_mem(&self.textedit_source)
                .map_err(|error| FolioError::Other(error.to_string()))?;
            let images: Vec<_> = annotations
                .iter()
                .filter_map(|annotation| match annotation {
                    Annotation::Image { page, rect, bytes } => Some((*page, *rect, bytes.clone())),
                    _ => None,
                })
                .collect();
            let native_annotations: Vec<_> = annotations
                .iter()
                .filter(|annotation| !matches!(annotation, Annotation::Image { .. }))
                .cloned()
                .collect();
            let mut output = if native_annotations.is_empty() {
                source.clone()
            } else {
                let mut copy = PdfDocument::open_bytes(&self.textedit_source)?;
                copy.apply_annotations(&native_annotations)?;
                let mut output = Document::load_mem(&copy.textedit_source)
                    .map_err(|error| FolioError::Other(error.to_string()))?;
                let source_pages: Vec<_> = source.get_pages().into_values().collect();
                let output_pages: Vec<_> = output.get_pages().into_values().collect();
                if source_pages.len() != output_pages.len() {
                    return Err(FolioError::Other(
                        "PDFKit changed the page count when saving annotations".into(),
                    ));
                }
                let mut ids: HashMap<_, _> = source_pages
                    .iter()
                    .copied()
                    .zip(output_pages.iter().copied())
                    .collect();
                for (source_page, output_page) in source_pages.into_iter().zip(output_pages) {
                    let source_dict = source
                        .get_dictionary(source_page)
                        .map_err(|error| FolioError::Other(error.to_string()))?;
                    let contents = source_dict
                        .get(b"Contents")
                        .ok()
                        .cloned()
                        .map(|value| import(&source, &mut output, value, &mut ids))
                        .transpose()?;
                    let resources = resources(&source, source_page)?
                        .map(|value| import(&source, &mut output, value, &mut ids))
                        .transpose()?;
                    let page = output
                        .get_object_mut(output_page)
                        .and_then(Object::as_dict_mut)
                        .map_err(|error| FolioError::Other(error.to_string()))?;
                    if let Some(contents) = contents {
                        page.set("Contents", contents);
                    } else {
                        page.remove(b"Contents");
                    }
                    if let Some(resources) = resources {
                        page.set("Resources", resources);
                    } else {
                        page.remove(b"Resources");
                    }
                }
                output
            };
            for image in &images {
                let page_id = *output
                    .get_pages()
                    .values()
                    .nth(image.0)
                    .ok_or(FolioError::PageOutOfRange(image.0))?;
                let previous = match resources(&output, page_id)? {
                    Some(Object::Reference(id)) => Some(
                        output
                            .get_object(id)
                            .and_then(Object::as_dict)
                            .map_err(|error| FolioError::Other(error.to_string()))?,
                    ),
                    Some(Object::Dictionary(ref dictionary)) => Some(dictionary),
                    Some(_) => return Err(FolioError::Other("Invalid PDF page resources".into())),
                    None => None,
                }
                .and_then(|dictionary| dictionary.get(b"XObject").ok())
                .map(|objects| match objects {
                    Object::Reference(id) => output.get_object(*id).and_then(Object::as_dict),
                    value => value.as_dict(),
                })
                .transpose()
                .map_err(|error| FolioError::Other(error.to_string()))?
                .and_then(|objects| objects.get(b"FolioImage0").ok().cloned());
                add_raster_images(&mut output, std::slice::from_ref(image))?;
                if let Some(previous) = previous {
                    let page = output
                        .get_object_mut(page_id)
                        .and_then(Object::as_dict_mut)
                        .map_err(|error| FolioError::Other(error.to_string()))?;
                    let objects = page
                        .get_mut(b"Resources")
                        .and_then(Object::as_dict_mut)
                        .and_then(|resources| resources.get_mut(b"XObject"))
                        .and_then(Object::as_dict_mut)
                        .map_err(|error| FolioError::Other(error.to_string()))?;
                    let added = objects
                        .get(b"FolioImage0")
                        .map_err(|error| FolioError::Other(error.to_string()))?
                        .clone();
                    let mut suffix = 0u32;
                    let name = loop {
                        let name = format!("FolioSavedImage{suffix}");
                        if objects.get(name.as_bytes()).is_err() {
                            break name;
                        }
                        suffix = suffix
                            .checked_add(1)
                            .ok_or_else(|| FolioError::Other("Too many image resources".into()))?;
                    };
                    objects.set(name.as_bytes().to_vec(), added);
                    objects.set("FolioImage0", previous);
                    let stream_id = *output.get_page_contents(page_id).last().ok_or_else(|| {
                        FolioError::Other("Image content stream is missing".into())
                    })?;
                    let stream = output
                        .get_object_mut(stream_id)
                        .and_then(Object::as_stream_mut)
                        .map_err(|error| FolioError::Other(error.to_string()))?;
                    let content = std::str::from_utf8(&stream.content)
                        .map_err(|error| FolioError::Other(error.to_string()))?;
                    if !content.contains("/FolioImage0 Do") {
                        return Err(FolioError::Other(
                            "Image content resource is missing".into(),
                        ));
                    }
                    stream.set_content(
                        content
                            .replace("/FolioImage0 Do", &format!("/{name} Do"))
                            .into_bytes(),
                    );
                }
            }
            let mut bytes = Vec::new();
            output
                .save_to(&mut bytes)
                .map_err(|error| FolioError::Other(error.to_string()))?;
            std::fs::write(path, bytes).map_err(FolioError::Io)
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = path;
            Err(FolioError::Unsupported(
                "annotations require macOS PDFKit".into(),
            ))
        }
    }
}
