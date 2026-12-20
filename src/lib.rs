//! Roblox Cleaner 2.0: Rust + GPUI rewrite of the original C utility.

pub mod app;
pub mod clean;
pub mod fsops;
pub mod i18n;
pub mod items;
pub mod lang_table;
pub mod log;
pub mod proc;
pub mod profile;
pub mod scan;
pub mod util;
pub mod win;

use std::sync::Arc;

use gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, px, size,
};
use lang_table::NLANG;

use crate::app::CleanerApp;

struct Root {
    app: Entity<CleanerApp>,
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.app.clone())
    }
}

fn load_icon() -> Option<Arc<image::RgbaImage>> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?;
    Some(Arc::new(img.to_rgba8()))
}

/// Parses the command line (`/all`), loads the window icon and starts the GPUI application.
pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let start_all = args.iter().any(|a| a.eq_ignore_ascii_case("/all"));

    let exe_path = win::exe_path();
    let exe_dir = std::path::Path::new(&exe_path)
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    let lang = i18n::detect_lang().min(NLANG - 1);

    let application = gpui_platform::application();

    application.run(move |cx: &mut App| {
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(760.), px(540.)),
                cx,
            ))),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("Roblox Cleaner".into()),
                ..Default::default()
            }),
            icon: load_icon(),
            window_min_size: Some(size(px(600.), px(420.))),
            ..Default::default()
        };
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let exe_path_in = exe_path.clone();
        let exe_dir_in = exe_dir.clone();
        cx.open_window(options, move |window, cx| {
            let app = cx.new(|_cx| CleanerApp::new(lang, start_all, exe_path_in, exe_dir_in));
            app::install_hooks(window, cx, &app);
            app.update(cx, |app, cx| app.start_scan(window, cx));
            cx.new(|_cx| Root { app })
        })
        .detach();

        cx.activate(true);
    });
}
