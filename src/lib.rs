//! Roblox Cleaner 2.0: Rust + GPUI rewrite of the original C utility.

#[cfg(test)]
pub(crate) mod testutil {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        HKEY, KEY_ALL_ACCESS, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
        RegCloseKey, RegCreateKeyExW, RegSetValueExW,
    };
    use windows::core::PCWSTR;

    use crate::win::{self, RegKey, Root};

    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

    pub fn unique_id() -> usize {
        NEXT_ID.fetch_add(1, Ordering::Relaxed)
    }

    pub struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        pub fn new(name: &str) -> Self {
            let id = unique_id();
            let path = std::env::temp_dir().join(format!(
                "rbxclean_test_{name}_{}_{}",
                std::process::id(),
                id
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self { path }
        }

        pub fn str(&self) -> String {
            self.path.to_string_lossy().into_owned()
        }

        pub fn join(&self, rel: &str) -> PathBuf {
            self.path.join(rel)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    pub fn write_file(path: &Path, bytes: usize) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, vec![b'x'; bytes]).unwrap();
    }

    fn create_key(root: Root, sub: &str) -> HKEY {
        let wsub = win::to_wide(sub);
        let mut h = HKEY::default();
        let err = unsafe {
            RegCreateKeyExW(
                root.hkey(),
                PCWSTR(wsub.as_ptr()),
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_ALL_ACCESS,
                None,
                &mut h,
                None,
            )
        };
        assert_eq!(err, ERROR_SUCCESS, "failed to create test key {sub}");
        h
    }

    pub fn reg_set_sz(root: Root, sub: &str, name: &str, data: &str) {
        let h = create_key(root, sub);
        let wname = win::to_wide(name);
        let bytes: Vec<u8> = data
            .encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        let err = unsafe { RegSetValueExW(h, PCWSTR(wname.as_ptr()), None, REG_SZ, Some(&bytes)) };
        unsafe {
            let _ = RegCloseKey(h);
        }
        assert_eq!(err, ERROR_SUCCESS, "failed to set test value {sub}\\{name}");
    }

    pub fn reg_value_exists(root: Root, sub: &str, name: &str) -> bool {
        RegKey::open(root, sub, KEY_QUERY_VALUE)
            .is_some_and(|k| win::reg_value_exists(k.raw(), name))
    }

    pub fn reg_delete_value(root: Root, sub: &str, name: &str) -> bool {
        RegKey::open(root, sub, KEY_SET_VALUE).is_some_and(|k| win::reg_delete_value(k.raw(), name))
    }

    /// Deletes the whole temporary key on drop.
    pub struct RegGuard {
        root: Root,
        path: String,
    }

    impl RegGuard {
        pub fn new(root: Root, path: &str) -> Self {
            let _ = win::reg_delete_tree(root, path);
            Self {
                root,
                path: path.to_string(),
            }
        }

        fn full(&self, sub: &str) -> String {
            if sub.is_empty() {
                self.path.clone()
            } else {
                format!("{}\\{}", self.path, sub)
            }
        }

        pub fn set_sz(&self, sub: &str, name: &str, data: &str) {
            reg_set_sz(self.root, &self.full(sub), name, data);
        }

        pub fn create_sub(&self, sub: &str) {
            let h = create_key(self.root, &self.full(sub));
            unsafe {
                let _ = RegCloseKey(h);
            }
        }

        pub fn key_exists(&self, sub: &str) -> bool {
            win::reg_key_exists(self.root, &self.full(sub))
        }

        pub fn value_exists(&self, sub: &str, name: &str) -> bool {
            reg_value_exists(self.root, &self.full(sub), name)
        }
    }

    impl Drop for RegGuard {
        fn drop(&mut self) {
            let _ = win::reg_delete_tree(self.root, &self.path);
        }
    }
}

pub mod app;
pub mod clean;
pub mod cli;
pub mod fsops;
pub mod i18n;
pub mod items;
pub mod lang_table;
pub mod log;
pub mod proc;
pub mod profile;
pub mod quarantine;
pub mod report;
pub mod scan;
pub mod settings;
pub mod sha256;
pub mod theme;
pub mod update;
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

/// Parses the command line: CLI modes (`--scan`, `--clean`, `--restore`, ...) run without a window;
/// no arguments or `/all` starts the GPUI application.
pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match cli::parse_args(&args) {
        Ok(cli::Parsed::Cli(cmd)) => {
            let code = cli::run_cli(cmd);
            std::process::exit(code);
        }
        Ok(cli::Parsed::Gui { all }) => run_gui(all),
        Err(msg) => {
            win::console_write_err(&format!("error: {msg}\nRun 'rbxclean --help' for usage.\n"));
            std::process::exit(2);
        }
    }
}

fn run_gui(start_all: bool) {
    let exe_path = win::exe_path();
    let exe_dir = std::path::Path::new(&exe_path)
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    let lang = settings::Settings::load()
        .lang_index()
        .unwrap_or_else(|| i18n::detect_lang().min(NLANG - 1));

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
            let app = cx.new(|cx| CleanerApp::new(cx, lang, start_all, exe_path_in, exe_dir_in));
            app::install_hooks(window, cx, &app);
            app.update(cx, |app, cx| {
                app.attach(window, cx);
                app.start_scan(window, cx);
            });
            cx.new(|_cx| Root { app })
        })
        .detach();

        cx.activate(true);
    });
}
