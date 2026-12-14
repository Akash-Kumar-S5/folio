// Include the app modules in this integration test so it can exercise the
// otherwise binary-only EditorView save API without changing production code.
#[path = "../src/app.rs"]
mod app;
#[path = "../src/catalog.rs"]
mod catalog;
#[path = "../src/editor/mod.rs"]
mod editor;
#[path = "../src/home.rs"]
mod home;
#[path = "../src/theme.rs"]
mod theme;
#[path = "../src/tools/mod.rs"]
mod tools;

use editor::EditorView;
use gpui::{
    AppContext, Context, Entity, IntoElement, Modifiers, MouseButton, Render, TestAppContext,
    Window, point, px, size,
};
use std::{
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

struct EditorHost(Entity<EditorView>);

impl Render for EditorHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "folio-review-{label}-{}-{nonce}",
        std::process::id()
    ));
    std::fs::create_dir(&path).unwrap();
    path
}

fn mount_editor(
    cx: &mut TestAppContext,
    path: PathBuf,
) -> (Entity<EditorView>, &mut gpui::VisualTestContext) {
    cx.update(gpui_component::init);
    let editor_slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot = editor_slot.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let app = cx.new(|cx| app::FolioApp::new(window, cx));
        let editor = cx.new(|cx| EditorView::new(app.downgrade(), path, false, window, cx));
        *slot.borrow_mut() = Some(editor.clone());
        let host = cx.new(|_| EditorHost(editor));
        gpui_component::Root::new(host, window, cx)
    });
    (editor_slot.borrow_mut().take().unwrap(), cx)
}

#[gpui::test]
fn save_current_path_does_not_recreate_a_deleted_source(cx: &mut TestAppContext) {
    let dir = temp_dir("deleted-source");
    let path = dir.join("source.pdf");
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/std14-helvetica.pdf");
    std::fs::copy(fixture, &path).unwrap();
    let (editor, cx) = mount_editor(cx, path.clone());
    std::fs::remove_file(&path).unwrap();

    let result = editor.update(cx, |editor, cx| editor.save_to_current_path(cx));
    let recreated = path.exists();
    if recreated {
        std::fs::remove_file(&path).unwrap();
    }
    let _ = std::fs::remove_file(path.with_file_name("source.pdf.bak"));
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        result.is_err(),
        "saving a deleted source should require Save As"
    );
    assert!(!recreated, "save recreated the deleted source path");
}

#[gpui::test]
fn save_through_symlink_preserves_the_link(cx: &mut TestAppContext) {
    use std::os::unix::fs::symlink;

    let dir = temp_dir("symlink");
    let target = dir.join("real.pdf");
    let alias = dir.join("alias.pdf");
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/std14-helvetica.pdf");
    std::fs::copy(fixture, &target).unwrap();
    symlink("real.pdf", &alias).unwrap();
    let (editor, cx) = mount_editor(cx, alias.clone());
    editor
        .update(cx, |editor, cx| editor.save_to_current_path(cx))
        .unwrap();
    let alias_is_symlink = std::fs::symlink_metadata(&alias)
        .unwrap()
        .file_type()
        .is_symlink();
    let link_target = if alias_is_symlink {
        std::fs::read_link(&alias).unwrap()
    } else {
        PathBuf::new()
    };
    std::fs::remove_file(&alias).unwrap();
    let _ = std::fs::remove_file(alias.with_file_name("alias.pdf.bak"));
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        alias_is_symlink,
        "atomic save replaced the symlink with a regular file"
    );
    assert_eq!(link_target, PathBuf::from("real.pdf"));
}

#[gpui::test]
fn save_does_not_replace_a_read_only_source(cx: &mut TestAppContext) {
    let dir = temp_dir("read-only");
    let path = dir.join("source.pdf");
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/fonts/std14-helvetica.pdf");
    std::fs::copy(fixture, &path).unwrap();
    let original = std::fs::read(&path).unwrap();
    let mut permissions = std::fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&path, permissions).unwrap();
    let (editor, cx) = mount_editor(cx, path.clone());
    let result = editor.update(cx, |editor, cx| editor.save_to_current_path(cx));
    let saved_bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(path.with_file_name("source.pdf.bak")).unwrap_or(());
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    assert!(result.is_err(), "read-only source was silently replaced");
    assert_eq!(saved_bytes, original);
}

#[gpui::test]
fn close_dirty_state_includes_an_active_annotation_gesture(cx: &mut TestAppContext) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample.pdf");
    let (editor, cx) = mount_editor(cx, path);
    cx.simulate_resize(size(px(1000.), px(900.)));
    cx.run_until_parked();
    cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
    let page = cx
        .debug_bounds("editor-page-0")
        .expect("page should render");
    let position = point(page.right() - px(4.), page.bottom() - px(4.));
    cx.simulate_mouse_move(position, None, Modifiers::none());
    cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
    cx.update(|_, cx| {
        assert!(
            editor.read(cx).is_dirty(),
            "active annotation gesture is unsaved state"
        )
    });
}
