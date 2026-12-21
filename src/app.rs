//! GPUI front-end: target list, level/language pickers, cleanup and dialogs.

use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt as _;
use gpui::prelude::*;
use gpui::{
    Anchor, Animation, AnimationExt, AnyElement, App, ClickEvent, Context, Div, Entity, FontWeight,
    Image, ImageFormat, InteractiveElement, IntoElement, ObjectFit, ParentElement, PromptButton,
    PromptLevel, Render, Stateful, Styled, Window, anchored, deferred, div, img, point, px,
    relative, rgb, uniform_list,
};

use crate::clean;
use crate::i18n::{self, Arg};
use crate::items::{self, Item, Kind, TargetSet};
use crate::lang_table::{LANGS, NLANG, sid};
use crate::proc;
use crate::scan;
use crate::util;
use crate::win;

const C_BG: u32 = 0xf3f3f3;
const C_PANEL: u32 = 0xffffff;
const C_BORDER: u32 = 0xd4d4d4;
const C_TEXT: u32 = 0x1f1f1f;
const C_MUTED: u32 = 0x5f6368;
const C_ACCENT: u32 = 0x1a73e8;
const C_ACCENT_HOVER: u32 = 0x1765cc;
const C_SELECT_BG: u32 = 0xe8f0fe;
const C_ROW_HOVER: u32 = 0xf1f5ff;
const C_DANGER: u32 = 0xb3261e;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Menu {
    Level,
    Lang,
}

/// Messages emitted by the background cleanup task.
enum CleanEvent {
    Status(String),
    Progress(usize, usize),
}

pub struct CleanerApp {
    lang: usize,
    /// Currently selected level, 1..=4.
    level: usize,
    all_profiles: bool,
    busy: bool,
    status: String,
    count: usize,
    total_size: u64,
    target: Option<TargetSet>,
    /// Indices into `target.items` of the rows that are currently displayed.
    visible: Vec<usize>,
    open_menu: Option<Menu>,
    exe_path: String,
    exe_dir: String,
    /// Startup splash, shown until the minimum duration elapsed and the first scan finished.
    splash_visible: bool,
    splash_min_elapsed: bool,
    splash_scan_done: bool,
    splash_progress: Option<(usize, usize)>,
    /// Fractional progress of the current scan/cleanup work, if known.
    work_progress: Option<(usize, usize)>,
    icon: Arc<Image>,
}

impl CleanerApp {
    pub fn new(lang: usize, start_all: bool, exe_path: String, exe_dir: String) -> Self {
        Self {
            lang,
            level: 1,
            all_profiles: start_all && win::is_elevated(),
            busy: false,
            status: String::new(),
            count: 0,
            total_size: 0,
            target: None,
            visible: Vec::new(),
            open_menu: None,
            exe_path,
            exe_dir,
            splash_visible: true,
            splash_min_elapsed: false,
            splash_scan_done: false,
            splash_progress: None,
            work_progress: None,
            icon: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../assets/icon.png").to_vec(),
            )),
        }
    }

    pub fn start_scan(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.open_menu = None;
        // Drop the previous target first: this unloads any mounted profile hives.
        self.target = None;
        self.visible.clear();
        self.count = 0;
        self.total_size = 0;
        self.work_progress = None;
        self.splash_progress = None;
        self.status = i18n::t(self.lang, sid::SCANNING).to_string();
        cx.notify();

        if self.splash_visible && !self.splash_min_elapsed {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(900))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.splash_min_elapsed = true;
                    this.maybe_finish_splash(cx);
                });
            })
            .detach();
        }

        let all = self.all_profiles;
        let (progress_tx, mut progress_rx) = futures::channel::mpsc::unbounded::<(usize, usize)>();
        let bg = cx.background_executor().spawn(async move {
            let mut set = items::build_targets(all);
            let total = set.items.len();
            let _ = progress_tx.unbounded_send((0, total));
            {
                let mut report = |done: usize, total: usize| {
                    let _ = progress_tx.unbounded_send((done, total));
                };
                scan::scan_items_with_progress(&mut set.items, &mut report);
            }
            set
        });

        cx.spawn_in(window, async move |this, cx| {
            while let Some((done, total)) = progress_rx.next().await {
                if this
                    .update(cx, |this, cx| {
                        this.splash_progress = Some((done, total));
                        this.work_progress = Some((done, total));
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
            let mut set = bg.await;
            let scan_total = set.items.len();
            let _ = this.update(cx, |this, cx| {
                let sel = this.level;
                for it in set.items.iter_mut() {
                    if it.found {
                        it.checked = !it.danger && (it.level as usize) <= sel;
                    }
                }
                this.visible = set
                    .items
                    .iter()
                    .enumerate()
                    .filter_map(|(i, it)| it.found.then_some(i))
                    .collect();
                let empty = this.visible.is_empty();
                this.target = Some(set);
                this.busy = false;
                this.work_progress = None;
                this.splash_scan_done = true;
                this.splash_progress = Some((scan_total, scan_total));
                if empty {
                    this.count = 0;
                    this.total_size = 0;
                    this.status = i18n::t(this.lang, sid::NONE).to_string();
                } else {
                    this.refresh_totals();
                }
                this.maybe_finish_splash(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn maybe_finish_splash(&mut self, cx: &mut Context<Self>) {
        if splash_can_close(
            self.splash_visible,
            self.splash_min_elapsed,
            self.splash_scan_done,
        ) {
            self.splash_visible = false;
            self.splash_progress = None;
            cx.notify();
        }
    }

    fn refresh_totals(&mut self) {
        let (cnt, tot) = match &self.target {
            Some(t) => {
                let mut cnt = 0usize;
                let mut tot = 0u64;
                for (i, it) in t.items.iter().enumerate() {
                    if it.found && it.checked {
                        cnt += 1;
                        if !scan::covered(&t.items, i) {
                            tot += it.size;
                        }
                    }
                }
                (cnt, tot)
            }
            None => (0, 0),
        };
        self.count = cnt;
        self.total_size = tot;
        let sz = util::fmt_size(tot, self.lang);
        self.status = i18n::tf(self.lang, sid::SELECTED, &[Arg::U(cnt as u64), Arg::S(&sz)]);
    }

    fn toggle_item(&mut self, idx: usize, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(target) = self.target.as_mut() else {
            return;
        };
        if let Some(it) = target.items.get_mut(idx) {
            it.checked = !it.checked;
        } else {
            return;
        }
        self.refresh_totals();
        cx.notify();
    }

    fn set_level(&mut self, sel: usize, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.level = sel.clamp(1, 4);
        self.open_menu = None;
        let level = self.level;
        if let Some(target) = self.target.as_mut() {
            for it in target.items.iter_mut() {
                if it.found {
                    it.checked = !it.danger && (it.level as usize) <= level;
                }
            }
            self.refresh_totals();
        }
        cx.notify();
    }

    fn set_lang(&mut self, lang: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        if self.busy || lang >= NLANG || lang == self.lang {
            cx.notify();
            return;
        }
        self.lang = lang;
        self.start_scan(window, cx);
    }

    fn toggle_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.open_menu = None;
        let on = !self.all_profiles;
        if on && !win::is_elevated() {
            let msg = i18n::t(self.lang, sid::ELEV);
            let receiver = window.prompt(PromptLevel::Warning, msg, None, &yes_no(), cx);
            let exe_path = self.exe_path.clone();
            let exe_dir = self.exe_dir.clone();
            cx.spawn_in(window, async move |_this, cx| {
                if receiver.await == Ok(0) && win::shell_execute_runas(&exe_path, "/all", &exe_dir)
                {
                    let _ = cx.update(|_, cx| cx.quit());
                }
            })
            .detach();
            return;
        }
        self.all_profiles = on;
        self.start_scan(window, cx);
    }

    fn kill_procs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.open_menu = None;
        self.busy = true;
        self.work_progress = None;
        cx.notify();
        let bg = cx
            .background_executor()
            .spawn(async move { proc::close_roblox() });
        cx.spawn_in(window, async move |this, cx| {
            let n = bg.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                this.status = if n > 0 {
                    i18n::tf(this.lang, sid::KILLED, &[Arg::U(n as u64)])
                } else {
                    i18n::t(this.lang, sid::NOPROC).to_string()
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn start_clean(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.open_menu = None;
        self.refresh_totals();
        let lang = self.lang;
        if self.count == 0 {
            let receiver = window.prompt(
                PromptLevel::Info,
                i18n::t(lang, sid::NOSEL),
                None,
                &[PromptButton::ok("OK")],
                cx,
            );
            // Keep the receiver alive until the dialog is dismissed.
            cx.spawn_in(window, async move |_this, _cx| {
                let _ = receiver.await;
            })
            .detach();
            return;
        }
        let danger = self
            .target
            .as_ref()
            .is_some_and(|t| t.items.iter().any(|it| it.found && it.checked && it.danger));
        let sz = util::fmt_size(self.total_size, lang);
        let msg = i18n::tf(
            lang,
            sid::CONFIRM,
            &[
                Arg::U(self.count as u64),
                Arg::S(&sz),
                Arg::S(if self.all_profiles {
                    i18n::t(lang, sid::CONF_ALL)
                } else {
                    ""
                }),
                Arg::S(if danger {
                    i18n::t(lang, sid::CONF_DANGER)
                } else {
                    ""
                }),
            ],
        );
        let items: Vec<Item> = self
            .target
            .as_ref()
            .map(|t| {
                t.items
                    .iter()
                    .filter(|it| it.found && it.checked)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let profiles = self
            .target
            .as_ref()
            .map(|t| t.profiles.profiles.clone())
            .unwrap_or_default();
        let all = self.all_profiles;
        let exe_dir = self.exe_dir.clone();
        let clean_total = items.len();
        let receiver = window.prompt(PromptLevel::Warning, &msg, None, &yes_no(), cx);

        cx.spawn_in(window, async move |this, cx| {
            if receiver.await != Ok(0) {
                return;
            }
            if this
                .update(cx, |this, cx| {
                    this.busy = true;
                    this.status = i18n::t(this.lang, sid::CLOSING).to_string();
                    this.work_progress = Some((0, clean_total));
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
            let (tx, mut rx) = futures::channel::mpsc::unbounded::<CleanEvent>();
            let bg = cx.background_executor().spawn(async move {
                let status_tx = tx.clone();
                let progress_tx = tx;
                clean::clean_all_with_progress(
                    &items,
                    &profiles,
                    lang,
                    all,
                    &exe_dir,
                    &mut |line| {
                        let _ = status_tx.unbounded_send(CleanEvent::Status(line.to_string()));
                    },
                    &mut |done, total| {
                        let _ = progress_tx.unbounded_send(CleanEvent::Progress(done, total));
                    },
                )
            });
            while let Some(event) = rx.next().await {
                let res = this.update(cx, |this, cx| {
                    match event {
                        CleanEvent::Status(line) => this.status = line,
                        CleanEvent::Progress(done, total) => {
                            this.work_progress = Some((done, total));
                        }
                    }
                    cx.notify();
                });
                if res.is_err() {
                    return;
                }
            }
            let stats = bg.await;
            let msg = match this.update(cx, |this, cx| {
                this.busy = false;
                this.work_progress = None;
                let sz = util::fmt_size(this.total_size, this.lang);
                let note = if stats.failed > 0 {
                    i18n::t(this.lang, sid::DONE_BUSY)
                } else {
                    ""
                };
                let msg = i18n::tf(
                    this.lang,
                    sid::DONE,
                    &[
                        Arg::S(&sz),
                        Arg::U(stats.failed as u64),
                        Arg::U(stats.pending as u64),
                        Arg::S(note),
                    ],
                );
                cx.notify();
                msg
            }) {
                Ok(m) => m,
                Err(_) => return,
            };
            let _ = cx
                .prompt(PromptLevel::Info, &msg, None, &[PromptButton::ok("OK")])
                .await;
            let _ = cx.update(|window, cx| {
                let _ = this.update(cx, |this, cx| this.start_scan(window, cx));
            });
        })
        .detach();
    }

    fn render_splash(&self) -> AnyElement {
        let fraction = if self.splash_scan_done {
            Some(1.0)
        } else {
            self.splash_progress.and_then(|(done, total)| {
                if done > 0 {
                    progress_fraction(done, total)
                } else {
                    None
                }
            })
        };
        let bar = div()
            .relative()
            .w(px(320.))
            .h(px(6.))
            .rounded_full()
            .bg(rgb(0xe3e5e8))
            .overflow_hidden()
            .child(progress_fill("splash-bar", fraction));

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(C_BG))
            .text_color(rgb(C_TEXT))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .w(px(430.))
                    .px(px(28.))
                    .py(px(36.))
                    .gap(px(10.))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(C_BORDER))
                    .bg(rgb(C_PANEL))
                    .shadow_lg()
                    .child(
                        img(self.icon.clone())
                            .w(px(104.))
                            .h(px(104.))
                            .object_fit(ObjectFit::Contain),
                    )
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Roblox Cleaner"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(C_MUTED))
                            .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
                    )
                    .child(div().mt(px(14.)).child(bar))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(C_MUTED))
                            .child(i18n::t(self.lang, sid::SCANNING).to_string()),
                    ),
            )
            .into_any_element()
    }

    fn render_menu(&self, kind: Menu, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        let is_level = matches!(kind, Menu::Level);
        let mut menu = div()
            .id(if is_level { "menu-level" } else { "menu-lang" })
            .flex()
            .flex_col()
            .gap(px(1.))
            .p(px(4.))
            .w(if is_level { px(430.) } else { px(170.) })
            .rounded_md()
            .border_1()
            .border_color(rgb(C_BORDER))
            .bg(rgb(C_PANEL))
            .shadow_lg()
            .occlude();
        if is_level {
            for i in 0..4 {
                let selected = self.level == i + 1;
                let opt = div()
                    .id(("opt-level", i))
                    .h(px(30.))
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .rounded_sm()
                    .text_sm()
                    .cursor_pointer()
                    .when(selected, |d| {
                        d.bg(rgb(C_SELECT_BG)).font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!selected, |d| d.hover(|s| s.bg(rgb(C_ROW_HOVER))))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        this.set_level(i + 1, cx);
                    }))
                    .child(i18n::t(lang, sid::LV1 + i));
                menu = menu.child(opt);
            }
        } else {
            for (i, lang_def) in LANGS.iter().enumerate() {
                let selected = self.lang == i;
                let opt = div()
                    .id(("opt-lang", i))
                    .h(px(28.))
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .rounded_sm()
                    .text_sm()
                    .cursor_pointer()
                    .when(selected, |d| {
                        d.bg(rgb(C_SELECT_BG)).font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!selected, |d| d.hover(|s| s.bg(rgb(C_ROW_HOVER))))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.set_lang(i, window, cx);
                    }))
                    .child(lang_def.name);
                menu = menu.child(opt);
            }
        }
        deferred(
            anchored()
                .anchor(Anchor::TopLeft)
                .offset(point(px(0.), px(34.)))
                .snap_to_window_with_margin(px(8.))
                .child(menu),
        )
        .with_priority(10)
        .into_any_element()
    }

    fn render_button(
        &self,
        id: &'static str,
        label: String,
        primary: bool,
        enabled: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let base_bg = if primary { C_ACCENT } else { C_PANEL };
        let hover_bg = if primary { C_ACCENT_HOVER } else { 0xf0f0f0 };
        let fg = if primary { 0xffffff } else { C_TEXT };
        let listener = cx.listener(move |this, _: &ClickEvent, window, cx| {
            on_click(this, window, cx);
        });
        div()
            .id(id)
            .flex_1()
            .h(px(34.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_color(rgb(if primary { C_ACCENT } else { C_BORDER }))
            .bg(rgb(base_bg))
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(fg))
            .opacity(if enabled { 1.0 } else { 0.5 })
            .when(enabled, |d| {
                d.cursor_pointer()
                    .hover(|s| s.bg(rgb(hover_bg)))
                    .on_click(listener)
            })
            .child(label)
    }
}

fn yes_no() -> [PromptButton; 2] {
    [PromptButton::ok("Yes"), PromptButton::cancel("No")]
}

fn splash_can_close(visible: bool, min_elapsed: bool, scan_done: bool) -> bool {
    visible && min_elapsed && scan_done
}

fn progress_fraction(done: usize, total: usize) -> Option<f32> {
    (total > 0).then(|| (done as f32 / total as f32).clamp(0.0, 1.0))
}

/// Builds a progress fill: a determinate width or a looping indeterminate segment.
fn progress_fill(id: &'static str, fraction: Option<f32>) -> AnyElement {
    match fraction {
        Some(fraction) => div()
            .h_full()
            .rounded_full()
            .bg(rgb(C_ACCENT))
            .w(relative(fraction.clamp(0.0, 1.0)))
            .into_any_element(),
        None => div()
            .absolute()
            .top_0()
            .left_0()
            .h_full()
            .w(relative(0.3))
            .rounded_full()
            .bg(rgb(C_ACCENT))
            .with_animation(
                id,
                Animation::new(Duration::from_millis(1100)).repeat(),
                |el, t| el.left(relative(t * 0.7)),
            )
            .into_any_element(),
    }
}

/// Registers the close guard (busy => show a message instead of closing) and hive cleanup on quit.
pub fn install_hooks(window: &mut Window, cx: &mut App, entity: &Entity<CleanerApp>) {
    let weak = entity.downgrade();
    window.on_window_should_close(cx, move |window, cx| {
        let busy = weak.read_with(cx, |app, _| app.busy).unwrap_or(false);
        if busy {
            let lang = weak.read_with(cx, |app, _| app.lang).unwrap_or(0);
            let receiver = window.prompt(
                PromptLevel::Info,
                i18n::t(lang, sid::BUSYMSG),
                None,
                &[PromptButton::ok("OK")],
                cx,
            );
            window
                .spawn(cx, async move |_| {
                    let _ = receiver.await;
                })
                .detach();
            false
        } else {
            true
        }
    });
    let weak = entity.downgrade();
    cx.on_app_quit(move |cx| {
        let _ = weak.update(cx, |this, _| {
            // Dropping the target set unloads mounted profile hives.
            this.target = None;
        });
        async {}
    })
    .detach();
}

impl Render for CleanerApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.splash_visible {
            return self.render_splash();
        }
        let lang = self.lang;
        let busy = self.busy;
        let count = self.visible.len();

        let level_text = i18n::t(lang, sid::LV1 + self.level.saturating_sub(1).min(3)).to_string();
        let level_open = self.open_menu == Some(Menu::Level);
        let lang_open = self.open_menu == Some(Menu::Lang);

        let level_trigger = div()
            .id("level-trigger")
            .relative()
            .flex_1()
            .min_w(px(0.))
            .h(px(30.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .px(px(10.))
            .rounded_md()
            .border_1()
            .border_color(rgb(if level_open { C_ACCENT } else { C_BORDER }))
            .bg(rgb(C_PANEL))
            .text_sm()
            .when(busy, |d| d.opacity(0.55))
            .when(!busy, |d| {
                d.cursor_pointer()
                    .hover(|s| s.border_color(rgb(0x9a9a9a)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                        this.open_menu = if this.open_menu == Some(Menu::Level) {
                            None
                        } else {
                            Some(Menu::Level)
                        };
                        cx.notify();
                    }))
            })
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .whitespace_nowrap()
                    .child(level_text),
            )
            .child(div().flex_shrink_0().text_color(rgb(C_MUTED)).child("▾"))
            .when(level_open, |d| d.child(self.render_menu(Menu::Level, cx)));

        let lang_trigger = div()
            .id("lang-trigger")
            .relative()
            .w(px(150.))
            .flex_shrink_0()
            .h(px(30.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .px(px(10.))
            .rounded_md()
            .border_1()
            .border_color(rgb(if lang_open { C_ACCENT } else { C_BORDER }))
            .bg(rgb(C_PANEL))
            .text_sm()
            .when(busy, |d| d.opacity(0.55))
            .when(!busy, |d| {
                d.cursor_pointer()
                    .hover(|s| s.border_color(rgb(0x9a9a9a)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                        this.open_menu = if this.open_menu == Some(Menu::Lang) {
                            None
                        } else {
                            Some(Menu::Lang)
                        };
                        cx.notify();
                    }))
            })
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .whitespace_nowrap()
                    .child(LANGS[lang].name),
            )
            .child(div().flex_shrink_0().text_color(rgb(C_MUTED)).child("▾"))
            .when(lang_open, |d| d.child(self.render_menu(Menu::Lang, cx)));

        let top_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_shrink_0()
                    .text_sm()
                    .text_color(rgb(C_MUTED))
                    .child(i18n::t(lang, sid::LEVEL_LBL)),
            )
            .child(level_trigger)
            .child(lang_trigger);

        let all_checked = self.all_profiles;
        let all_row = div()
            .id("all-profiles")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .h(px(24.))
            .when(busy, |d| d.opacity(0.55))
            .when(!busy, |d| {
                d.cursor_pointer().on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_all(window, cx)),
                )
            })
            .child(
                div()
                    .size(px(16.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(if all_checked { C_ACCENT } else { 0x8c8c8c }))
                    .bg(rgb(if all_checked { C_ACCENT } else { 0xffffff }))
                    .when(all_checked, |d| {
                        d.child(
                            div()
                                .text_color(rgb(0xffffff))
                                .text_size(px(11.))
                                .child("✓"),
                        )
                    }),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(C_TEXT))
                    .child(i18n::t(lang, sid::ALLPROF)),
            );

        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(30.))
            .px(px(8.))
            .gap(px(8.))
            .flex_shrink_0()
            .bg(rgb(0xfafafa))
            .border_b_1()
            .border_color(rgb(C_BORDER))
            .text_sm()
            .text_color(rgb(C_MUTED))
            .child(div().w(px(16.)).flex_shrink_0())
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .child(i18n::t(lang, sid::COL_WHAT)),
            )
            .child(
                div()
                    .w(px(120.))
                    .flex_shrink_0()
                    .truncate()
                    .child(i18n::t(lang, sid::COL_PROF)),
            )
            .child(
                div()
                    .w(px(90.))
                    .flex_shrink_0()
                    .truncate()
                    .child(i18n::t(lang, sid::COL_SIZE)),
            )
            .child(
                div()
                    .w(px(44.))
                    .flex_shrink_0()
                    .truncate()
                    .child(i18n::t(lang, sid::COL_LV)),
            );

        let system_txt = i18n::t(lang, sid::SYSTEM).to_string();
        let registry_txt = i18n::t(lang, sid::REGISTRY).to_string();
        let list = uniform_list(
            "targets",
            count,
            cx.processor(
                move |this: &mut CleanerApp, range: Range<usize>, _window, cx| {
                    let mut rows = Vec::with_capacity(range.end.saturating_sub(range.start));
                    let lang = this.lang;
                    let busy = this.busy;
                    for row in range {
                        let Some(&idx) = this.visible.get(row) else {
                            continue;
                        };
                        let Some(target) = this.target.as_ref() else {
                            continue;
                        };
                        let Some(it) = target.items.get(idx) else {
                            continue;
                        };
                        let checked = it.checked;
                        let label = it.label(lang);
                        let prof = match it.profile {
                            Some(pi) => target
                                .profiles
                                .profiles
                                .get(pi)
                                .map(|p| p.name.clone())
                                .unwrap_or_default(),
                            None => system_txt.clone(),
                        };
                        let size_txt = if matches!(it.kind, Kind::Reg | Kind::Run) {
                            registry_txt.clone()
                        } else {
                            util::fmt_size(it.size, lang)
                        };
                        let lv = it.level.to_string();
                        let danger = it.danger;
                        let toggle = cx.listener(
                            move |this: &mut CleanerApp, _: &ClickEvent, _window, cx| {
                                this.toggle_item(idx, cx);
                            },
                        );
                        let row_el = div()
                            .id(("row", row))
                            .w_full()
                            .h(px(30.))
                            .flex()
                            .flex_row()
                            .items_center()
                            .px(px(8.))
                            .gap(px(8.))
                            .text_sm()
                            .when(!busy, |d| d.hover(|s| s.bg(rgb(C_ROW_HOVER))))
                            .child(
                                div()
                                    .id(("chk", idx))
                                    .size(px(16.))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(rgb(if checked { C_ACCENT } else { 0x8c8c8c }))
                                    .bg(rgb(if checked { C_ACCENT } else { 0xffffff }))
                                    .when(checked, |d| {
                                        d.child(
                                            div()
                                                .text_color(rgb(0xffffff))
                                                .text_size(px(11.))
                                                .child("✓"),
                                        )
                                    })
                                    .when(!busy, |d| d.cursor_pointer().on_click(toggle)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .truncate()
                                    .whitespace_nowrap()
                                    .text_color(rgb(if danger { C_DANGER } else { C_TEXT }))
                                    .child(label),
                            )
                            .child(
                                div()
                                    .w(px(120.))
                                    .flex_shrink_0()
                                    .truncate()
                                    .whitespace_nowrap()
                                    .text_color(rgb(C_MUTED))
                                    .child(prof),
                            )
                            .child(
                                div()
                                    .w(px(90.))
                                    .flex_shrink_0()
                                    .truncate()
                                    .whitespace_nowrap()
                                    .text_color(rgb(C_MUTED))
                                    .child(size_txt),
                            )
                            .child(
                                div()
                                    .w(px(44.))
                                    .flex_shrink_0()
                                    .text_color(rgb(C_MUTED))
                                    .child(lv),
                            );
                        rows.push(row_el);
                    }
                    rows
                },
            ),
        );

        let table = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .rounded_md()
            .border_1()
            .border_color(rgb(C_BORDER))
            .bg(rgb(C_PANEL))
            .overflow_hidden()
            .child(header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.))
                    .child(list.size_full()),
            );

        let status_line = div()
            .flex()
            .items_center()
            .h(px(24.))
            .flex_shrink_0()
            .text_sm()
            .text_color(rgb(C_MUTED))
            .child(
                div()
                    .w_full()
                    .truncate()
                    .whitespace_nowrap()
                    .child(self.status.clone()),
            );

        let work_fraction = self
            .work_progress
            .and_then(|(done, total)| progress_fraction(done, total));
        let work_pct = work_fraction
            .map(|f| format!("{}%", (f * 100.0).round() as u32))
            .unwrap_or_else(|| "…".to_string());
        let work_bar = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .h(px(18.))
            .flex_shrink_0()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h(px(6.))
                    .rounded_full()
                    .bg(rgb(0xe3e5e8))
                    .overflow_hidden()
                    .child(progress_fill("work-bar", work_fraction)),
            )
            .child(
                div()
                    .w(px(42.))
                    .flex_shrink_0()
                    .text_sm()
                    .text_right()
                    .text_color(rgb(C_MUTED))
                    .child(work_pct),
            );

        let scan_btn = self.render_button(
            "btn-scan",
            i18n::t(lang, sid::BTN_SCAN).to_string(),
            false,
            !busy,
            cx,
            |this, window, cx| this.start_scan(window, cx),
        );
        let kill_btn = self.render_button(
            "btn-kill",
            i18n::t(lang, sid::BTN_KILL).to_string(),
            false,
            !busy,
            cx,
            |this, window, cx| this.kill_procs(window, cx),
        );
        let clean_btn = self.render_button(
            "btn-clean",
            i18n::t(lang, sid::BTN_CLEAN).to_string(),
            true,
            !busy,
            cx,
            |this, window, cx| this.start_clean(window, cx),
        );

        let buttons = div()
            .flex()
            .flex_row()
            .gap(px(8.))
            .h(px(34.))
            .flex_shrink_0()
            .child(scan_btn)
            .child(kill_btn)
            .child(clean_btn);

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .bg(rgb(C_BG))
            .text_color(rgb(C_TEXT))
            .px(px(14.))
            .pt(px(12.))
            .pb(px(14.))
            .child(top_row)
            .child(all_row)
            .child(table)
            .when(busy, |d| d.child(work_bar))
            .child(status_line)
            .child(buttons)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splash_closes_only_when_scan_and_minimum_time_finished() {
        assert!(!splash_can_close(true, false, false));
        assert!(!splash_can_close(true, true, false));
        assert!(!splash_can_close(true, false, true));
        assert!(splash_can_close(true, true, true));
        assert!(!splash_can_close(false, true, true));
    }

    #[test]
    fn progress_fraction_handles_empty_and_out_of_range_values() {
        assert_eq!(progress_fraction(0, 0), None);
        assert_eq!(progress_fraction(5, 0), None);
        assert_eq!(progress_fraction(0, 4), Some(0.0));
        assert_eq!(progress_fraction(2, 4), Some(0.5));
        assert_eq!(progress_fraction(4, 4), Some(1.0));
        assert_eq!(progress_fraction(9, 4), Some(1.0));
    }
}
