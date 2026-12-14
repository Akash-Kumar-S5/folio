//! An open PDF for the editor. PDFKit objects are intentionally kept on the creating thread.
use crate::model::*;
use std::path::{Path, PathBuf};

#[cfg(target_os = "macos")]
use objc2::{AnyThread, rc::Retained};
#[cfg(target_os = "macos")]
use objc2_app_kit::{NSBezierPath, NSBitmapImageRep, NSColor, NSFont};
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
    NSRect::new(
        NSPoint::new(
            (rect.x as f64) + b.origin.x,
            b.origin.y + b.size.height - rect.y as f64 - rect.h as f64,
        ),
        NSSize::new(rect.w as f64, rect.h as f64),
    )
}

#[cfg(target_os = "macos")]
fn add_raster_images(
    pdf: &mut lopdf::Document,
    images: &[(usize, PdfRect, Vec<u8>)],
    sizes: &[PageSize],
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
            .to_rgb8();
        let (width, height) = decoded.dimensions();
        let mut stream = Stream::new(
            dictionary! {
                "Type"=>"XObject", "Subtype"=>"Image", "Width"=>width as i64, "Height"=>height as i64,
                "ColorSpace"=>"DeviceRGB", "BitsPerComponent"=>8
            },
            decoded.into_raw(),
        );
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
        let page_height = sizes
            .get(*page_index)
            .ok_or(FolioError::PageOutOfRange(*page_index))?
            .height;
        let y = page_height - rect.y - rect.h;
        let content = format!(
            "q\n{} 0 0 {} {} {} cm\n/{resource_name} Do\nQ\n",
            rect.w, rect.h, rect.x, y
        );
        pdf.add_page_contents(page_id, content.into_bytes())
            .map_err(|e| FolioError::Other(e.to_string()))?;
    }
    Ok(())
}

impl PdfDocument {
    pub fn open(path: &Path) -> Result<Self> {
        #[cfg(target_os = "macos")]
        {
            let url =
                unsafe { NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy())) };
            let native =
                unsafe { NativePdfDocument::initWithURL(NativePdfDocument::alloc(), &url) }
                    .ok_or_else(|| FolioError::Open(path.to_path_buf()))?;
            Ok(Self {
                path: Some(path.to_path_buf()),
                native,
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            let bytes = std::fs::read(path).map_err(|_| FolioError::Open(path.to_path_buf()))?;
            Ok(Self {
                path: Some(path.to_path_buf()),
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
            Ok(Self { path: None, native })
        }
        #[cfg(not(target_os = "macos"))]
        {
            lopdf::Document::load_mem(bytes).map_err(|e| FolioError::Other(e.to_string()))?;
            Ok(Self {
                path: None,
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
            Ok(PageSize {
                width: r.size.width as f32,
                height: r.size.height as f32,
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
            let img = unsafe {
                p.thumbnailOfSize_forBox(
                    NSSize::new(width as f64, height as f64),
                    PDFDisplayBox::MediaBox,
                )
            };
            let tiff = unsafe { img.TIFFRepresentation() }.ok_or_else(native_error)?;
            let rep =
                unsafe { NSBitmapImageRep::imageRepWithData(&tiff) }.ok_or_else(native_error)?;
            let rw = unsafe { rep.pixelsWide() as u32 };
            let rh = unsafe { rep.pixelsHigh() as u32 };
            let row = unsafe { rep.bytesPerRow() as usize };
            let ptr = unsafe { rep.bitmapData() };
            let mut rgba = vec![255; (rw * rh * 4) as usize];
            // AppKit bitmap reps are commonly premultiplied RGBA; normalize through NSColor per pixel
            // to cover the color-space and byte-order variants returned by TIFF decoding.
            for y in 0..rh {
                for x in 0..rw {
                    let c = unsafe { rep.colorAtX_y(x as _, (rh - 1 - y) as _) }
                        .ok_or_else(native_error)?;
                    let i = ((y * rw + x) * 4) as usize;
                    rgba[i] = (unsafe { c.redComponent() }.clamp(0.0, 1.0) * 255.0) as u8;
                    rgba[i + 1] = (unsafe { c.greenComponent() }.clamp(0.0, 1.0) * 255.0) as u8;
                    rgba[i + 2] = (unsafe { c.blueComponent() }.clamp(0.0, 1.0) * 255.0) as u8;
                    rgba[i + 3] = (unsafe { c.alphaComponent() }.clamp(0.0, 1.0) * 255.0) as u8;
                }
            }
            let _ = (row, ptr);
            Ok(RenderedPage {
                width: rw,
                height: rh,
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
            let sz = self.page_size(page)?;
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
                let rect = PdfRect::new(
                    b.origin.x as f32,
                    (sz.height as f64 - b.origin.y - b.size.height) as f32,
                    b.size.width as f32,
                    b.size.height as f32,
                );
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
                let size = self.page_size(page_index)?;
                for annotation in unsafe { page.annotations() }.iter() {
                    let Some(name) = (unsafe { annotation.fieldName() }) else {
                        continue;
                    };
                    let bounds = unsafe { annotation.bounds() };
                    let control = unsafe { annotation.widgetControlType() };
                    fields.push(FormFieldInfo {
                        page: page_index,
                        rect: PdfRect::new(
                            bounds.origin.x as f32,
                            (size.height as f64 - bounds.origin.y - bounds.size.height) as f32,
                            bounds.size.width as f32,
                            bounds.size.height as f32,
                        ),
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
                    let page_box = unsafe { p.boundsForBox(PDFDisplayBox::MediaBox) };
                    let nscolor = NSColor::colorWithRed_green_blue_alpha(
                        color.r as f64 / 255.,
                        color.g as f64 / 255.,
                        color.b as f64 / 255.,
                        color.a as f64 / 255.,
                    );
                    unsafe {
                        ann.setStartPoint(NSPoint::new(
                            page_box.origin.x + from.0 as f64,
                            page_box.origin.y + page_box.size.height - from.1 as f64,
                        ));
                        ann.setEndPoint(NSPoint::new(
                            page_box.origin.x + to.0 as f64,
                            page_box.origin.y + page_box.size.height - to.1 as f64,
                        ));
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
                    let page_box = unsafe { p.boundsForBox(PDFDisplayBox::MediaBox) };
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
                                path.moveToPoint(NSPoint::new(
                                    page_box.origin.x + first.0 as f64,
                                    page_box.origin.y + page_box.size.height - first.1 as f64,
                                ));
                                for point in &stroke[1..] {
                                    path.lineToPoint(NSPoint::new(
                                        page_box.origin.x + point.0 as f64,
                                        page_box.origin.y + page_box.size.height - point.1 as f64,
                                    ));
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
                let sizes = (0..self.page_count())
                    .map(|index| self.page_size(index))
                    .collect::<Result<Vec<_>>>()?;
                let data = unsafe { self.native.dataRepresentation() }.ok_or_else(native_error)?;
                let mut pdf = lopdf::Document::load_mem(&data.to_vec())
                    .map_err(|e| FolioError::Other(e.to_string()))?;
                add_raster_images(&mut pdf, &raster_images, &sizes)?;
                let mut bytes = Vec::new();
                pdf.save_to(&mut bytes)
                    .map_err(|e| FolioError::Other(e.to_string()))?;
                let data = NSData::with_bytes(&bytes);
                self.native =
                    unsafe { NativePdfDocument::initWithData(NativePdfDocument::alloc(), &data) }
                        .ok_or_else(native_error)?;
            }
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
            let ok = unsafe {
                self.native
                    .writeToFile(&NSString::from_str(&path.to_string_lossy()))
            };
            if ok { Ok(()) } else { Err(native_error()) }
        }
        #[cfg(not(target_os = "macos"))]
        {
            std::fs::write(path, &self.bytes).map_err(FolioError::Io)
        }
    }
}
