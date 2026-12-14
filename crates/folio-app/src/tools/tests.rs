use super::ToolView;
use super::options::SplitModeChoice;
use crate::{app::FolioApp, catalog::ToolKind};
use folio_core::{CompressLevel, ops};
use gpui::{AppContext as _, Entity, Modifiers, Window};
use gpui_component::Root;
use std::{
    fs,
    path::{Path, PathBuf},
};

struct ToolHarness {
    tool: Entity<ToolView>,
}

impl gpui::Render for ToolHarness {
    fn render(
        &mut self,
        _window: &mut Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        self.tool.clone()
    }
}

fn sample_pdf() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/sample.pdf")
        .canonicalize()
        .expect("fixtures/sample.pdf exists")
}

fn clean_tmp_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/tmp/folio-tool-tests")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create test scratch dir");
    dir
}

fn spawn_tool_view(
    kind: ToolKind,
    files: Vec<PathBuf>,
    cx: &mut gpui::TestAppContext,
) -> (Entity<ToolView>, &mut gpui::VisualTestContext) {
    cx.update(gpui_component::init);
    let mut tool_entity: Option<Entity<ToolView>> = None;
    let (_, visual_cx) = cx.add_window_view(|window, cx| {
        let app = cx.new(|cx| FolioApp::new(window, cx));
        let tool = cx.new(|cx| ToolView::new(app.downgrade(), kind, files, window, cx));
        tool_entity = Some(tool.clone());
        let harness = cx.new(|_| ToolHarness { tool });
        Root::new(harness, window, cx)
    });
    (tool_entity.unwrap(), visual_cx)
}

fn run_and_wait(tool: &Entity<ToolView>, cx: &mut gpui::VisualTestContext) -> Vec<PathBuf> {
    tool.update_in(cx, |view, window, cx| {
        view.run_tool(window, cx);
    });
    cx.run_until_parked();
    tool.read_with(cx, |view, _| {
        assert!(!view.is_running(), "tool should have finished running");
        assert!(
            view.error().is_none(),
            "unexpected tool error: {:?}",
            view.error()
        );
        view.result()
            .expect("tool should produce a result")
            .outputs
            .clone()
    })
}

fn assert_valid_pdf_pages(path: &Path, expected_pages: usize) {
    assert!(path.is_file(), "expected PDF output at {}", path.display());
    let len = fs::metadata(path).expect("stat PDF").len();
    assert!(len > 0, "PDF {} should not be empty", path.display());
    let count = ops::page_count(path)
        .unwrap_or_else(|e| panic!("failed to open output PDF {}: {e}", path.display()));
    assert_eq!(
        count,
        expected_pages,
        "unexpected page count for {}",
        path.display()
    );
}

#[gpui::test]
fn tool_merge_runs_via_run_button_and_produces_valid_pdf(cx: &mut gpui::TestAppContext) {
    let dir = clean_tmp_dir("merge");
    let first = dir.join("first.pdf");
    let second = dir.join("second.pdf");
    fs::copy(sample_pdf(), &first).unwrap();
    fs::copy(sample_pdf(), &second).unwrap();
    let out = dir.join("merged.pdf");

    let (tool, cx) = spawn_tool_view(ToolKind::Merge, vec![first, second], cx);
    tool.update(cx, |view, _| view.set_output_path_for_test(out.clone()));

    cx.update(|window, cx| window.draw(cx).clear(cx));
    if let Some(bounds) = cx.debug_bounds("run-tool-btn") {
        cx.simulate_click(bounds.center(), Modifiers::default());
        cx.run_until_parked();
    } else {
        let _ = run_and_wait(&tool, cx);
    }

    let outputs = tool.read_with(cx, |view, _| {
        assert!(!view.is_running());
        assert!(view.error().is_none(), "error: {:?}", view.error());
        view.result().expect("merge result").outputs.clone()
    });
    assert_eq!(outputs, vec![out.clone()]);
    assert_valid_pdf_pages(&out, 6);
}

#[gpui::test]
fn tool_split_every_page_and_ranges_produce_valid_pdfs(cx: &mut gpui::TestAppContext) {
    let dir = clean_tmp_dir("split");
    let input = dir.join("input.pdf");
    fs::copy(sample_pdf(), &input).unwrap();
    let out_every = dir.join("every-page");
    fs::create_dir_all(&out_every).unwrap();

    let (tool, cx) = spawn_tool_view(ToolKind::Split, vec![input], cx);
    tool.update(cx, |view, _| {
        view.set_output_path_for_test(out_every.clone())
    });

    let outputs = run_and_wait(&tool, cx);
    assert_eq!(outputs.len(), 3);
    for p in &outputs {
        assert_valid_pdf_pages(p, 1);
    }

    let out_ranges = dir.join("ranges");
    fs::create_dir_all(&out_ranges).unwrap();
    tool.update_in(cx, |view, window, cx| {
        view.set_output_path_for_test(out_ranges.clone());
        view.options_mut().split_choice = SplitModeChoice::Ranges;
        view.options_mut()
            .split_ranges
            .update(cx, |s, cx| s.set_value("1-2, 3", window, cx));
    });
    let range_outputs = run_and_wait(&tool, cx);
    assert_eq!(range_outputs.len(), 2);
    assert_valid_pdf_pages(&range_outputs[0], 2);
    assert_valid_pdf_pages(&range_outputs[1], 1);
}

#[gpui::test]
fn tool_rotate_runs_and_produces_valid_pdf(cx: &mut gpui::TestAppContext) {
    let dir = clean_tmp_dir("rotate");
    let out = dir.join("rotated.pdf");

    let (tool, cx) = spawn_tool_view(ToolKind::Rotate, vec![sample_pdf()], cx);
    tool.update(cx, |view, _| {
        view.set_output_path_for_test(out.clone());
        view.options_mut().rotate_degrees = 90;
        view.options_mut().rotate_all_pages = true;
    });

    let outputs = run_and_wait(&tool, cx);
    assert_eq!(outputs, vec![out.clone()]);
    assert_valid_pdf_pages(&out, 3);
}

#[gpui::test]
fn tool_compress_runs_and_produces_valid_pdf(cx: &mut gpui::TestAppContext) {
    let dir = clean_tmp_dir("compress");
    let out = dir.join("compressed.pdf");

    let (tool, cx) = spawn_tool_view(ToolKind::Compress, vec![sample_pdf()], cx);
    tool.update(cx, |view, _| {
        view.set_output_path_for_test(out.clone());
        view.options_mut().compress_level = CompressLevel::Medium;
    });

    let outputs = run_and_wait(&tool, cx);
    assert_eq!(outputs, vec![out.clone()]);
    assert_valid_pdf_pages(&out, 3);
}

#[gpui::test]
fn tool_watermark_runs_and_produces_valid_pdf(cx: &mut gpui::TestAppContext) {
    let dir = clean_tmp_dir("watermark");
    let out = dir.join("watermarked.pdf");

    let (tool, cx) = spawn_tool_view(ToolKind::Watermark, vec![sample_pdf()], cx);
    tool.update_in(cx, |view, window, cx| {
        view.set_output_path_for_test(out.clone());
        view.options_mut()
            .watermark_text
            .update(cx, |s, cx| s.set_value("DRAFT", window, cx));
    });

    let outputs = run_and_wait(&tool, cx);
    assert_eq!(outputs, vec![out.clone()]);
    assert_valid_pdf_pages(&out, 3);
}

#[gpui::test]
fn tool_pdf_to_jpg_runs_and_creates_valid_jpegs(cx: &mut gpui::TestAppContext) {
    let dir = clean_tmp_dir("pdf-to-jpg");
    let out_dir = dir.join("images");
    fs::create_dir_all(&out_dir).unwrap();

    let (tool, cx) = spawn_tool_view(ToolKind::PdfToJpg, vec![sample_pdf()], cx);
    tool.update(cx, |view, _| {
        view.set_output_path_for_test(out_dir.clone());
        view.options_mut().image_scale = 1.0;
    });

    let outputs = run_and_wait(&tool, cx);
    assert_eq!(outputs.len(), 3);
    for jpg in outputs {
        assert!(jpg.is_file(), "missing {}", jpg.display());
        assert_eq!(
            jpg.extension().and_then(|e| e.to_str()),
            Some("jpg"),
            "expected .jpg extension"
        );
        let decoded =
            image::open(&jpg).unwrap_or_else(|e| panic!("failed to decode {}: {e}", jpg.display()));
        assert!(decoded.width() > 0 && decoded.height() > 0);
    }
}

#[gpui::test]
fn tool_jpg_to_pdf_runs_and_creates_valid_pdf(cx: &mut gpui::TestAppContext) {
    let dir = clean_tmp_dir("jpg-to-pdf");
    let img1 = dir.join("one.jpg");
    let img2 = dir.join("two.jpg");
    let out = dir.join("from-jpgs.pdf");

    image::RgbImage::from_pixel(64, 48, image::Rgb([200, 40, 40]))
        .save(&img1)
        .expect("write one.jpg");
    image::RgbImage::from_pixel(64, 48, image::Rgb([40, 140, 200]))
        .save(&img2)
        .expect("write two.jpg");

    let (tool, cx) = spawn_tool_view(ToolKind::JpgToPdf, vec![img1, img2], cx);
    tool.update(cx, |view, _| view.set_output_path_for_test(out.clone()));

    let outputs = run_and_wait(&tool, cx);
    assert_eq!(outputs, vec![out.clone()]);
    assert_valid_pdf_pages(&out, 2);
}

#[gpui::test]
fn tool_pdf_to_word_runs_and_creates_valid_docx(cx: &mut gpui::TestAppContext) {
    let dir = clean_tmp_dir("pdf-to-word");
    let out = dir.join("sample.docx");

    let (tool, cx) = spawn_tool_view(ToolKind::PdfToWord, vec![sample_pdf()], cx);
    tool.update(cx, |view, _| view.set_output_path_for_test(out.clone()));

    let outputs = run_and_wait(&tool, cx);
    assert_eq!(outputs, vec![out.clone()]);
    assert!(out.is_file(), "expected .docx output");
    let bytes = fs::read(&out).expect("read .docx");
    assert!(bytes.len() > 100, "docx should not be tiny/empty");
    assert_eq!(
        &bytes[0..4],
        b"PK\x03\x04",
        "docx must be a valid ZIP archive"
    );
}
