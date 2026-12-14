//! Entry point. OWNED BY THE ORCHESTRATOR.
mod app;
mod catalog;
mod editor;
mod home;
mod theme;
mod tools;

use gpui::{
    App, AppContext, AsyncApp, Bounds, TitlebarOptions, WeakEntity, WindowBounds, WindowHandle,
    WindowOptions, px, size,
};
use gpui_component::Root;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct OpenFileRouter {
    app: Option<WeakEntity<app::FolioApp>>,
    window: Option<WindowHandle<Root>>,
    async_cx: Option<AsyncApp>,
    pending: Vec<PathBuf>,
}

fn deliver_open_file(
    cx: &mut AsyncApp,
    window: WindowHandle<Root>,
    app: WeakEntity<app::FolioApp>,
    path: PathBuf,
) {
    let _ = cx.update_window(window.into(), |_, window, cx| {
        let _ = app.update(cx, |app, cx| app.open_pdf(path, window, cx));
    });
}

fn route_open_file(router: &Arc<Mutex<OpenFileRouter>>, path: PathBuf) {
    let target = router.lock().ok().and_then(|mut router| {
        match (
            router.async_cx.clone(),
            router.window.clone(),
            router.app.clone(),
        ) {
            (Some(cx), Some(window), Some(app)) => Some((cx, window, app)),
            _ => {
                router.pending.push(path.clone());
                None
            }
        }
    });
    if let Some((mut cx, window, app)) = target {
        deliver_open_file(&mut cx, window, app, path);
    }
}

fn main() {
    app::startup_trace("main begin");
    let router = Arc::new(Mutex::new(OpenFileRouter::default()));
    let open_router = router.clone();
    app::startup_trace("platform application builder begin");
    let application = gpui_platform::application();
    app::startup_trace("platform application builder end");
    application.on_open_urls(move |urls| {
        app::startup_trace("open URLs event received");
        for path in urls
            .iter()
            .filter_map(|url| app::file_path_from_open_url(url))
        {
            route_open_file(&open_router, path);
        }
    });

    let app_router = router.clone();
    application.run(move |cx: &mut App| {
        app::startup_trace("GPUI application run begin");
        app::startup_trace("component initialization begin");
        gpui_component::init(cx);
        app::startup_trace("component initialization end");
        let bounds = Bounds::centered(None, size(px(1280.), px(860.)), cx);
        let async_cx = cx.to_async();
        if let Ok(mut router) = app_router.lock() {
            router.async_cx = Some(async_cx);
        }
        let window_router = app_router.clone();
        let window_task = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Folio".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                app::startup_trace("window root closure begin");
                let view = cx.new(|cx| app::FolioApp::new(window, cx));
                app::startup_trace("window root closure end");
                if let Ok(mut router) = app_router.lock() {
                    router.app = Some(view.downgrade());
                }
                cx.new(|cx| Root::new(view, window, cx))
            },
        );
        let window_router = window_router.clone();
        cx.spawn(async move |_cx| {
            let Ok(window) = window_task.await else {
                return;
            };
            app::startup_trace("window task resolved");
            let pending = window_router.lock().ok().and_then(|mut router| {
                router.window = Some(window.clone());
                router
                    .app
                    .clone()
                    .zip(router.async_cx.clone())
                    .map(|(app, async_cx)| (app, std::mem::take(&mut router.pending), async_cx))
            });
            if let Some((app, pending, mut async_cx)) = pending {
                for path in pending {
                    deliver_open_file(&mut async_cx, window.clone(), app.clone(), path);
                }
            }
        })
        .detach();
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
