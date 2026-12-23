//! GPUI front-end: target list, level/language pickers, cleanup and dialogs.

use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures::StreamExt as _;
use gpui::prelude::*;
use gpui::{
    Anchor, Animation, AnimationExt, AnyElement, App, ClickEvent, Context, Div, Entity,
    FocusHandle, FontWeight, Image, ImageFormat, InteractiveElement, IntoElement, KeyDownEvent,
    ObjectFit, ParentElement, PromptButton, PromptLevel, Render, ScrollStrategy, Stateful, Styled,
    Subscription, UniformListScrollHandle, Window, WindowAppearance, anchored, deferred, div, img,
    point, px, relative, rgb, uniform_list,
};

use crate::clean::{self, CleanOptions, CleanOutcome};
use crate::i18n::{self, Arg};
use crate::items::{self, Item, Kind, TargetSet};
use crate::lang_table::{LANGS, NLANG, sid};
use crate::proc;
use crate::quarantine;
use crate::report;
use crate::scan;
use crate::settings::{self, Settings};
use crate::theme::{self, Palette, ThemeMode};
use crate::update;
use crate::util;
use crate::win;

/// Splash bars stop just short of 100% until the window is fully faded out.
const SPLASH_MAX_FRACTION: f32 = 0.94;
/// Minimum time the splash stays visible so very fast scans do not flash it.
const SPLASH_MIN_MS: u64 = 600;
/// Splash fade-out duration.
const SPLASH_FADE_MS: u64 = 160;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Menu {
    Level,
    Lang,
}

/// Which screen the main window is currently showing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Main,
    Settings,
    Quarantine,
}

/// Editable single-line fields on the settings screen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsField {
    QuarantineDir,
    MaxAge,
    MaxSize,
    Exclusion,
}

/// State of the in-app updater banner.
enum UpdateState {
    Idle,
    Available(String),
    Downloading {
        tag: String,
        done: u64,
        total: Option<u64>,
    },
    Ready {
        tag: String,
        new_file: String,
    },
    Failed(String),
}

/// Actions offered by the quarantine manager.
#[derive(Clone)]
enum QuarantineOp {
    Restore(String),
    Delete(String),
    Clear,
    Prune,
}

/// Messages emitted by the background cleanup task.
enum CleanEvent {
    Status(String),
    Progress(usize, usize),
    Detail(clean::CleanUpdate),
}

pub struct CleanerApp {
    lang: usize,
    /// Currently selected level, 1..=4.
    level: usize,
    all_profiles: bool,
    busy: bool,
    /// True while a cleanup (not a scan) is running; enables Cancel.
    cleaning: bool,
    cancel_flag: Option<Arc<AtomicBool>>,
    status: String,
    count: usize,
    total_size: u64,
    target: Option<TargetSet>,
    /// Indices into `target.items` of the rows that are currently displayed.
    visible: Vec<usize>,
    open_menu: Option<Menu>,
    /// Visible row index selected with the keyboard.
    selected_row: Option<usize>,
    list_scroll: UniformListScrollHandle,
    focus_handle: FocusHandle,
    exe_path: String,
    exe_dir: String,
    /// Startup splash, shown until the minimum duration elapsed and the first scan finished.
    splash_visible: bool,
    splash_min_elapsed: bool,
    splash_scan_done: bool,
    splash_closing: bool,
    splash_progress: Option<(usize, usize)>,
    splash_detail: String,
    /// Progress of the current scan/cleanup work, if known.
    work_progress: Option<(usize, usize)>,
    /// Fraction of the current item already processed (cleanup byte progress).
    work_item_fraction: Option<f32>,
    /// Detailed per-item line shown while scanning or cleaning.
    work_detail: String,
    theme_mode: ThemeMode,
    _appearance_sub: Option<Subscription>,
    view: View,
    /// Persisted settings, reloaded at startup and edited by the settings screen.
    settings: Settings,
    set_quarantine: String,
    set_max_age: String,
    set_max_mb: String,
    set_exclusion_input: String,
    set_exclusions: Vec<String>,
    set_focus: Option<SettingsField>,
    settings_msg: String,
    settings_dirty: bool,
    checking_update: bool,
    q_sessions: Vec<quarantine::SessionInfo>,
    q_msg: String,
    /// True after a restore so returning to the main view rescans.
    q_dirty: bool,
    /// Update banner state (available, downloading, ready to install, failed).
    update: UpdateState,
    /// Outcome of the last cleanup, used by the completion dialog's summary export.
    last_outcome: Option<CleanOutcome>,
    icon: Arc<Image>,
}

impl CleanerApp {
    pub fn new(
        cx: &mut Context<Self>,
        lang: usize,
        start_all: bool,
        exe_path: String,
        exe_dir: String,
    ) -> Self {
        let settings = Settings::load();
        Self {
            lang,
            level: 1,
            all_profiles: start_all && win::is_elevated(),
            busy: false,
            cleaning: false,
            cancel_flag: None,
            status: String::new(),
            count: 0,
            total_size: 0,
            target: None,
            visible: Vec::new(),
            open_menu: None,
            selected_row: None,
            list_scroll: UniformListScrollHandle::new(),
            focus_handle: cx.focus_handle(),
            exe_path,
            exe_dir,
            splash_visible: true,
            splash_min_elapsed: false,
            splash_scan_done: false,
            splash_closing: false,
            splash_progress: None,
            splash_detail: String::new(),
            work_progress: None,
            work_item_fraction: None,
            work_detail: String::new(),
            theme_mode: ThemeMode::load(),
            _appearance_sub: None,
            view: View::Main,
            settings,
            set_quarantine: String::new(),
            set_max_age: String::new(),
            set_max_mb: String::new(),
            set_exclusion_input: String::new(),
            set_exclusions: Vec::new(),
            set_focus: None,
            settings_msg: String::new(),
            settings_dirty: false,
            checking_update: false,
            q_sessions: Vec::new(),
            q_msg: String::new(),
            q_dirty: false,
            update: UpdateState::Idle,
            last_outcome: None,
            icon: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../assets/icon.png").to_vec(),
            )),
        }
    }

    /// Wires up window appearance observation, keyboard focus and the background update check.
    pub fn attach(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let weak = cx.weak_entity();
        self._appearance_sub = Some(window.observe_window_appearance(move |_window, cx| {
            let _ = weak.update(cx, |_this, cx| cx.notify());
        }));
        window.focus(&self.focus_handle, cx);

        // Retention cleanup runs in the background; failures are non-fatal.
        cx.background_executor()
            .spawn(async move {
                let _ = quarantine::prune_from_settings();
            })
            .detach();

        if self.settings.check_updates {
            let bg = cx
                .background_executor()
                .spawn(async move { update::check_blocking() });
            cx.spawn(async move |this, cx| {
                let tag = bg.await;
                if let Some(tag) = tag {
                    let _ = this.update(cx, |this, cx| {
                        if matches!(&this.update, UpdateState::Idle) {
                            this.update = UpdateState::Available(tag);
                            cx.notify();
                        }
                    });
                }
            })
            .detach();
        }
    }

    pub fn start_scan(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.cleaning = false;
        self.cancel_flag = None;
        self.open_menu = None;
        self.selected_row = None;
        // Drop the previous target first: this unloads any mounted profile hives.
        self.target = None;
        self.visible.clear();
        self.count = 0;
        self.total_size = 0;
        self.work_progress = None;
        self.work_item_fraction = None;
        self.work_detail.clear();
        self.splash_progress = None;
        self.splash_detail.clear();
        self.status = i18n::t(self.lang, sid::SCANNING).to_string();
        cx.notify();

        if self.splash_visible && !self.splash_min_elapsed {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(SPLASH_MIN_MS))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.splash_min_elapsed = true;
                    this.maybe_finish_splash(cx);
                });
            })
            .detach();
        }

        let lang = self.lang;
        let all = self.all_profiles;
        let exclusions = self.settings.exclusions.clone();
        let (progress_tx, mut progress_rx) =
            futures::channel::mpsc::unbounded::<scan::ScanUpdate>();
        let bg = cx.background_executor().spawn(async move {
            let mut set = items::build_targets(all);
            {
                let mut report = |u: scan::ScanUpdate| {
                    let _ = progress_tx.unbounded_send(u);
                };
                scan::scan_items_detailed(&mut set.items, lang, &mut report);
            }
            settings::apply_exclusions(&mut set.items, &exclusions);
            set
        });

        cx.spawn_in(window, async move |this, cx| {
            while let Some(u) = progress_rx.next().await {
                let detail = scan_detail_text(lang, &u);
                let res = this.update(cx, |this, cx| {
                    if u.total_items > 0 {
                        this.splash_progress = Some((u.done_items, u.total_items));
                        this.work_progress = Some((u.done_items, u.total_items));
                    }
                    this.work_item_fraction = None;
                    if !detail.is_empty() {
                        this.work_detail = detail.clone();
                        this.splash_detail = detail;
                    }
                    cx.notify();
                });
                if res.is_err() {
                    return;
                }
            }
            let mut set = bg.await;
            let scan_total = set.items.len();
            let _ = this.update_in(cx, |this, window, cx| {
                let sel = this.level;
                for it in set.items.iter_mut() {
                    if it.found {
                        it.checked = !it.danger && !it.excluded && (it.level as usize) <= sel;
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
                this.cleaning = false;
                this.cancel_flag = None;
                this.work_progress = None;
                this.work_item_fraction = None;
                this.work_detail.clear();
                this.splash_detail.clear();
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
                window.focus(&this.focus_handle, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn maybe_finish_splash(&mut self, cx: &mut Context<Self>) {
        if !splash_can_close(
            self.splash_visible,
            self.splash_min_elapsed,
            self.splash_scan_done,
        ) || self.splash_closing
        {
            return;
        }
        self.splash_closing = true;
        self.splash_detail.clear();
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(SPLASH_FADE_MS))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.splash_visible = false;
                this.splash_closing = false;
                this.splash_progress = None;
                cx.notify();
            });
        })
        .detach();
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
            if it.excluded {
                return;
            }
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
                    it.checked = !it.danger && !it.excluded && (it.level as usize) <= level;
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
        self.settings.lang = Some(lang);
        self.settings.save();
        self.start_scan(window, cx);
    }

    fn toggle_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.open_menu = None;
        let on = !self.all_profiles;
        if on && !win::is_elevated() {
            let lang = self.lang;
            let msg = i18n::t(lang, sid::ELEV);
            let (main, detail) = prompt_parts(msg);
            let receiver = window.prompt(
                PromptLevel::Warning,
                &main,
                detail.as_deref(),
                &yes_no(lang),
                cx,
            );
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

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.theme_mode = self.theme_mode.next();
        self.theme_mode.save();
        cx.notify();
    }

    fn kill_procs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.open_menu = None;
        self.busy = true;
        self.cleaning = false;
        self.work_progress = None;
        self.work_item_fraction = None;
        self.work_detail.clear();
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

    /// Asks the running cleanup to stop after the current item.
    fn request_cancel(&mut self, cx: &mut Context<Self>) {
        if !self.cleaning || !self.busy {
            return;
        }
        if let Some(flag) = &self.cancel_flag
            && !flag.swap(true, Ordering::Relaxed)
        {
            self.status = i18n::t(self.lang, sid::CANCELLING).to_string();
            cx.notify();
        }
    }

    fn show_info(&self, window: &mut Window, cx: &mut Context<Self>, msg: String) {
        let lang = self.lang;
        let (main, detail) = prompt_parts(&msg);
        let receiver = window.prompt(
            PromptLevel::Info,
            &main,
            detail.as_deref(),
            &close_only(lang),
            cx,
        );
        cx.spawn_in(window, async move |_this, _cx| {
            let _ = receiver.await;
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
            let msg = i18n::t(lang, sid::NOSEL).to_string();
            self.show_info(window, cx, msg);
            return;
        }
        let danger = self.target.as_ref().is_some_and(|t| {
            t.items
                .iter()
                .any(|it| it.found && it.checked && !it.excluded && it.danger)
        });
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
                    .filter(|it| it.found && it.checked && !it.excluded)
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
        let (main, detail) = prompt_parts(&msg);
        let receiver = window.prompt(
            PromptLevel::Warning,
            &main,
            detail.as_deref(),
            &yes_no(lang),
            cx,
        );

        cx.spawn_in(window, async move |this, cx| {
            if receiver.await != Ok(0) {
                return;
            }
            let cancel = Arc::new(AtomicBool::new(false));
            if this
                .update(cx, |this, cx| {
                    this.busy = true;
                    this.cleaning = true;
                    this.cancel_flag = Some(cancel.clone());
                    this.status = i18n::t(this.lang, sid::CLOSING).to_string();
                    this.work_progress = Some((0, clean_total));
                    this.work_item_fraction = None;
                    this.work_detail.clear();
                    cx.notify();
                })
                .is_err()
            {
                return;
            }

            let (tx, mut rx) = futures::channel::mpsc::unbounded::<CleanEvent>();
            let bg = cx.background_executor().spawn(async move {
                let opts = CleanOptions {
                    lang,
                    all,
                    kill_processes: true,
                    quarantine_root: None,
                    cancel: Some(cancel),
                };
                let status_tx = tx.clone();
                let progress_tx = tx.clone();
                let detail_tx = tx;
                let outcome = clean::clean_with_options(
                    &items,
                    &profiles,
                    &exe_dir,
                    &opts,
                    &mut |line| {
                        let _ = status_tx.unbounded_send(CleanEvent::Status(line.to_string()));
                    },
                    &mut |done, total| {
                        let _ = progress_tx.unbounded_send(CleanEvent::Progress(done, total));
                    },
                    &mut |u| {
                        let _ = detail_tx.unbounded_send(CleanEvent::Detail(u));
                    },
                );
                // Enforce the retention limits right after a cleanup, keeping the new session.
                let _ = quarantine::prune_from_settings();
                outcome
            });

            while let Some(event) = rx.next().await {
                let res = this.update(cx, |this, cx| {
                    match event {
                        CleanEvent::Status(line) => this.status = line,
                        CleanEvent::Progress(done, total) => {
                            this.work_progress = Some((done, total));
                            this.work_item_fraction = None;
                        }
                        CleanEvent::Detail(u) => {
                            this.work_progress = Some((u.done_items, u.total_items));
                            this.work_item_fraction = if u.item_bytes > 0 {
                                Some((u.bytes as f32 / u.item_bytes as f32).clamp(0.0, 1.0))
                            } else {
                                None
                            };
                            this.work_detail = delete_detail_text(this.lang, &u);
                        }
                    }
                    cx.notify();
                });
                if res.is_err() {
                    return;
                }
            }
            let outcome = bg.await;
            let log_path = outcome.log_path.clone();
            let msg = match this.update(cx, |this, cx| {
                this.busy = false;
                this.cleaning = false;
                this.cancel_flag = None;
                this.work_progress = None;
                this.work_item_fraction = None;
                this.work_detail.clear();
                let sz = util::fmt_size(outcome.removed_bytes, this.lang);
                let note = if outcome.cancelled {
                    i18n::t(this.lang, sid::CANCELLED_NOTE)
                } else if outcome.stats.failed > 0 {
                    i18n::t(this.lang, sid::DONE_BUSY)
                } else {
                    ""
                };
                let mut msg = i18n::tf(
                    this.lang,
                    sid::DONE,
                    &[
                        Arg::S(&sz),
                        Arg::U(outcome.stats.failed as u64),
                        Arg::U(outcome.stats.pending as u64),
                        Arg::S(note),
                    ],
                );
                if let Some(dir) = &outcome.quarantine_dir {
                    msg.push_str("\n\n");
                    msg.push_str(&i18n::tf(this.lang, sid::QUARANTINE_SAVED, &[Arg::S(dir)]));
                }
                this.last_outcome = Some(outcome);
                cx.notify();
                msg
            }) {
                Ok(m) => m,
                Err(_) => return,
            };

            let buttons = [
                PromptButton::new(i18n::t(lang, sid::BTN_OPEN_LOG)),
                PromptButton::new(i18n::t(lang, sid::BTN_OPEN_SUMMARY)),
                PromptButton::cancel(i18n::t(lang, sid::CLOSE)),
            ];
            let (main, detail) = prompt_parts(&msg);
            match cx
                .prompt(PromptLevel::Info, &main, detail.as_deref(), &buttons)
                .await
            {
                Ok(0) => {
                    win::shell_open_path(&log_path);
                }
                Ok(1) => {
                    let outcome = this.update(cx, |this, cx| {
                        let res = this
                            .last_outcome
                            .as_ref()
                            .map(|o| report::write_summary(&this.exe_dir, o))
                            .unwrap_or_else(|| Err(String::new()));
                        match &res {
                            Ok((txt, _csv)) => {
                                this.status =
                                    i18n::tf(this.lang, sid::SUMMARY_SAVED, &[Arg::S(txt)]);
                            }
                            Err(_) => {
                                this.status = i18n::t(this.lang, sid::SUMMARY_FAIL).to_string();
                            }
                        }
                        cx.notify();
                        res
                    });
                    match outcome {
                        Ok(Ok((txt, _csv))) => {
                            win::shell_open_path(&txt);
                        }
                        _ => {
                            let fail = i18n::t(lang, sid::SUMMARY_FAIL);
                            let (main, detail) = prompt_parts(fail);
                            let _ = cx
                                .prompt(
                                    PromptLevel::Info,
                                    &main,
                                    detail.as_deref(),
                                    &close_only(lang),
                                )
                                .await;
                        }
                    }
                }
                _ => {}
            }

            let _ = cx.update(|window, cx| {
                let _ = this.update(cx, |this, cx| this.start_scan(window, cx));
            });
        })
        .detach();
    }

    fn start_restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.open_menu = None;
        let lang = self.lang;
        if !quarantine::has_backup() {
            let msg = i18n::t(lang, sid::RESTORE_NONE).to_string();
            self.show_info(window, cx, msg);
            return;
        }
        let msg = i18n::t(lang, sid::RESTORE_CONFIRM);
        let (main, detail) = prompt_parts(msg);
        let receiver = window.prompt(
            PromptLevel::Warning,
            &main,
            detail.as_deref(),
            &yes_no(lang),
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if receiver.await != Ok(0) {
                return;
            }
            if this
                .update(cx, |this, cx| {
                    this.busy = true;
                    this.cleaning = false;
                    this.status = i18n::t(this.lang, sid::RESTORING).to_string();
                    this.work_progress = None;
                    this.work_item_fraction = None;
                    this.work_detail.clear();
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
            let bg = cx
                .background_executor()
                .spawn(async move { quarantine::restore_latest() });
            let result = bg.await;
            let msg = match this.update(cx, |this, cx| {
                this.busy = false;
                let msg = match result {
                    Some(st) => i18n::tf(
                        this.lang,
                        sid::RESTORE_DONE,
                        &[Arg::U(st.restored as u64), Arg::U(st.failed as u64)],
                    ),
                    None => i18n::t(this.lang, sid::RESTORE_NONE).to_string(),
                };
                this.status = msg.lines().next().unwrap_or("").to_string();
                cx.notify();
                msg
            }) {
                Ok(m) => m,
                Err(_) => return,
            };
            let (main, detail) = prompt_parts(&msg);
            let _ = cx
                .prompt(
                    PromptLevel::Info,
                    &main,
                    detail.as_deref(),
                    &close_only(lang),
                )
                .await;
            let _ = cx.update(|window, cx| {
                let _ = this.update(cx, |this, cx| this.start_scan(window, cx));
            });
        })
        .detach();
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.open_menu = None;
        self.set_quarantine = self.settings.quarantine_dir.clone().unwrap_or_default();
        self.set_max_age = self.settings.max_age_days.to_string();
        self.set_max_mb = self.settings.max_size_mb.to_string();
        self.set_exclusions = self.settings.exclusions.clone();
        self.set_exclusion_input.clear();
        self.set_focus = None;
        self.settings_msg.clear();
        self.settings_dirty = false;
        self.view = View::Settings;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_focus = None;
        self.view = View::Main;
        if self.settings_dirty {
            self.settings_dirty = false;
            self.start_scan(window, cx);
        } else {
            window.focus(&self.focus_handle, cx);
            cx.notify();
        }
    }

    fn save_settings(&mut self, cx: &mut Context<Self>) {
        let raw_q = self.set_quarantine.trim().to_string();
        if !raw_q.is_empty() && !settings::is_absolute_path(&win::expand_env(&raw_q)) {
            self.settings_msg = i18n::t(self.lang, sid::SET_BAD_PATH).to_string();
            cx.notify();
            return;
        }
        self.settings.quarantine_dir = (!raw_q.is_empty()).then_some(raw_q);
        self.settings.max_age_days = self.set_max_age.trim().parse::<u32>().unwrap_or(0);
        self.settings.max_size_mb = self.set_max_mb.trim().parse::<u32>().unwrap_or(0);
        self.settings.exclusions = self.set_exclusions.clone();
        self.settings.lang = Some(self.lang);
        self.settings.save();
        self.set_quarantine = self.settings.quarantine_dir.clone().unwrap_or_default();
        self.set_max_age = self.settings.max_age_days.to_string();
        self.set_max_mb = self.settings.max_size_mb.to_string();
        self.set_exclusions = self.settings.exclusions.clone();
        self.settings_msg = i18n::t(self.lang, sid::SET_SAVED).to_string();
        self.settings_dirty = true;
        cx.notify();
    }

    fn add_exclusion(&mut self, cx: &mut Context<Self>) {
        let raw = self.set_exclusion_input.trim().to_string();
        if raw.is_empty() {
            return;
        }
        if !settings::is_absolute_path(&win::expand_env(&raw)) {
            self.settings_msg = i18n::t(self.lang, sid::SET_BAD_PATH).to_string();
            cx.notify();
            return;
        }
        if !self
            .set_exclusions
            .iter()
            .any(|e| e.eq_ignore_ascii_case(&raw))
        {
            self.set_exclusions.push(raw);
        }
        self.set_exclusion_input.clear();
        self.settings_msg.clear();
        cx.notify();
    }

    fn remove_exclusion(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.set_exclusions.len() {
            self.set_exclusions.remove(idx);
            cx.notify();
        }
    }

    fn set_settings_lang(&mut self, lang: usize, cx: &mut Context<Self>) {
        if lang >= NLANG {
            return;
        }
        if self.lang != lang {
            self.lang = lang;
            self.settings.lang = Some(lang);
            self.settings.save();
            self.settings_dirty = true;
        }
        cx.notify();
    }

    fn check_updates_now(&mut self, cx: &mut Context<Self>) {
        if self.checking_update {
            return;
        }
        self.checking_update = true;
        self.settings_msg = i18n::t(self.lang, sid::SET_CHECKING).to_string();
        cx.notify();
        let bg = cx
            .background_executor()
            .spawn(async move { update::check_blocking() });
        cx.spawn(async move |this, cx| {
            let tag = bg.await;
            let _ = this.update(cx, |this, cx| {
                this.checking_update = false;
                match tag {
                    Some(tag) => {
                        this.settings_msg =
                            i18n::tf(this.lang, sid::UPDATE_AVAILABLE, &[Arg::S(&tag)]);
                        if !matches!(
                            &this.update,
                            UpdateState::Downloading { .. } | UpdateState::Ready { .. }
                        ) {
                            this.update = UpdateState::Available(tag);
                        }
                    }
                    None => {
                        this.settings_msg = i18n::t(this.lang, sid::SET_UPTODATE).to_string();
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn open_quarantine(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.open_menu = None;
        self.q_msg.clear();
        self.q_dirty = false;
        self.q_sessions = quarantine::list_sessions_info();
        self.view = View::Quarantine;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn close_quarantine(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.view = View::Main;
        if self.q_dirty {
            self.q_dirty = false;
            self.start_scan(window, cx);
        } else {
            window.focus(&self.focus_handle, cx);
            cx.notify();
        }
    }

    fn refresh_quarantine(&mut self) {
        self.q_sessions = quarantine::list_sessions_info();
    }

    fn open_quarantine_folder(&mut self, cx: &mut Context<Self>) {
        let root = quarantine::default_root();
        let _ = std::fs::create_dir_all(&root);
        if win::shell_open_path(&root.to_string_lossy()) {
            self.q_msg.clear();
        } else {
            self.q_msg = i18n::t(self.lang, sid::Q_FAILED).to_string();
        }
        cx.notify();
    }

    fn confirm_quarantine_op(
        &mut self,
        op: QuarantineOp,
        confirm: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        let lang = self.lang;
        let Some(confirm) = confirm else {
            self.run_quarantine_op(op, cx);
            return;
        };
        let (main, detail) = prompt_parts(i18n::t(lang, confirm));
        let receiver = window.prompt(
            PromptLevel::Warning,
            &main,
            detail.as_deref(),
            &yes_no(lang),
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if receiver.await != Ok(0) {
                return;
            }
            let _ = this.update(cx, |this, cx| {
                this.run_quarantine_op(op, cx);
            });
        })
        .detach();
    }

    fn run_quarantine_op(&mut self, op: QuarantineOp, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.cleaning = false;
        let lang = self.lang;
        self.q_msg.clear();
        cx.notify();
        let root = quarantine::default_root();
        let max_age = self.settings.max_age_days;
        let max_mb = self.settings.max_size_mb;
        let was_restore = matches!(op, QuarantineOp::Restore(_));
        let bg = cx.background_executor().spawn(async move {
            match op {
                QuarantineOp::Restore(name) => match quarantine::restore_session_in(&root, &name) {
                    Some(st) => i18n::tf(
                        lang,
                        sid::RESTORE_DONE,
                        &[Arg::U(st.restored as u64), Arg::U(st.failed as u64)],
                    ),
                    None => i18n::t(lang, sid::Q_FAILED).to_string(),
                },
                QuarantineOp::Delete(name) => {
                    if quarantine::delete_session_in(&root, &name) {
                        i18n::t(lang, sid::Q_DELETE_DONE).to_string()
                    } else {
                        i18n::t(lang, sid::Q_FAILED).to_string()
                    }
                }
                QuarantineOp::Clear => {
                    let n = quarantine::clear_in(&root);
                    i18n::tf(lang, sid::Q_CLEAR_DONE, &[Arg::U(n as u64)])
                }
                QuarantineOp::Prune => {
                    let r = quarantine::prune_in(&root, max_age, max_mb);
                    let freed = util::fmt_size(r.freed, lang);
                    i18n::tf(
                        lang,
                        sid::Q_PRUNE_DONE,
                        &[Arg::U(r.removed as u64), Arg::S(&freed)],
                    )
                }
            }
        });
        cx.spawn(async move |this, cx| {
            let msg = bg.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                this.q_msg = msg;
                if was_restore {
                    this.q_dirty = true;
                }
                this.refresh_quarantine();
                cx.notify();
            });
        })
        .detach();
    }

    fn start_update_download(&mut self, tag: String, cx: &mut Context<Self>) {
        if matches!(&self.update, UpdateState::Downloading { .. })
            || matches!(&self.update, UpdateState::Ready { .. })
        {
            return;
        }
        let dest = std::env::temp_dir().join("rbxclean-update.exe");
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<(u64, Option<u64>)>();
        let tag_bg = tag.clone();
        let dest_bg = dest.clone();
        let bg = cx.background_executor().spawn(async move {
            update::download_blocking(&tag_bg, &dest_bg, &mut |done, total| {
                let _ = tx.unbounded_send((done, total));
            })
        });
        self.update = UpdateState::Downloading {
            tag: tag.clone(),
            done: 0,
            total: None,
        };
        cx.notify();
        cx.spawn(async move |this, cx| {
            while let Some((done, total)) = rx.next().await {
                let _ = this.update(cx, |this, cx| {
                    let current = match &this.update {
                        UpdateState::Downloading { tag, .. } => Some(tag.clone()),
                        _ => None,
                    };
                    if let Some(tag) = current {
                        this.update = UpdateState::Downloading { tag, done, total };
                        cx.notify();
                    }
                });
            }
            let result = bg.await;
            let _ = this.update(cx, |this, cx| {
                this.update = match result {
                    Ok(()) => UpdateState::Ready {
                        tag: tag.clone(),
                        new_file: dest.to_string_lossy().into_owned(),
                    },
                    Err(e) => UpdateState::Failed(e),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn apply_update(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let UpdateState::Ready { new_file, .. } = &self.update else {
            return;
        };
        let new_file = new_file.clone();
        let exe = self.exe_path.clone();
        if update::launch_apply_helper(&exe, &exe, &new_file) {
            cx.quit();
        } else {
            self.update =
                UpdateState::Failed(i18n::t(self.lang, sid::UPDATE_APPLY_FAIL).to_string());
            cx.notify();
        }
    }

    fn dismiss_update(&mut self, cx: &mut Context<Self>) {
        if !matches!(&self.update, UpdateState::Downloading { .. }) {
            self.update = UpdateState::Idle;
            cx.notify();
        }
    }

    /// Handles keys while a settings text field is focused. Returns true when consumed.
    fn handle_settings_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let Some(field) = self.set_focus else {
            return false;
        };
        let key = ev.keystroke.key.to_ascii_lowercase();
        let mods = ev.keystroke.modifiers;
        if key == "escape" {
            self.set_focus = None;
            cx.notify();
            return true;
        }
        if key == "enter" {
            if field == SettingsField::Exclusion {
                self.add_exclusion(cx);
            } else {
                self.set_focus = None;
                cx.notify();
            }
            return true;
        }
        if key == "backspace" {
            if let Some(buf) = self.field_mut(field) {
                buf.pop();
            }
            self.settings_msg.clear();
            cx.notify();
            return true;
        }
        if (mods.control || mods.platform) && key == "v" {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                let line = text.lines().next().unwrap_or("").trim().to_string();
                if !line.is_empty() {
                    self.append_field_text(field, &line);
                }
            }
            cx.notify();
            return true;
        }
        if mods.control || mods.platform || mods.alt {
            return true;
        }
        if let Some(ch) = ev.keystroke.key_char.as_deref()
            && !ch.is_empty()
            && ch.chars().all(|c| !c.is_control())
        {
            self.append_field_text(field, ch);
            cx.notify();
        }
        true
    }

    fn field_mut(&mut self, field: SettingsField) -> Option<&mut String> {
        match field {
            SettingsField::QuarantineDir => Some(&mut self.set_quarantine),
            SettingsField::MaxAge => Some(&mut self.set_max_age),
            SettingsField::MaxSize => Some(&mut self.set_max_mb),
            SettingsField::Exclusion => Some(&mut self.set_exclusion_input),
        }
    }

    fn append_field_text(&mut self, field: SettingsField, text: &str) {
        self.settings_msg.clear();
        let numeric = matches!(field, SettingsField::MaxAge | SettingsField::MaxSize);
        if let Some(buf) = self.field_mut(field) {
            for ch in text.chars() {
                if numeric {
                    if ch.is_ascii_digit() && buf.len() < 6 {
                        buf.push(ch);
                    }
                } else if !ch.is_control() && buf.chars().count() < 260 {
                    buf.push(ch);
                }
            }
        }
    }

    fn handle_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.splash_visible {
            return;
        }
        if self.view == View::Settings && self.handle_settings_key(ev, cx) {
            return;
        }
        let key = ev.keystroke.key.to_ascii_lowercase();
        if self.view == View::Settings {
            if key == "escape" {
                self.close_settings(window, cx);
            } else if key == "enter" && !self.busy {
                self.save_settings(cx);
            }
            return;
        }
        if self.view == View::Quarantine {
            if key == "escape" && !self.busy {
                self.close_quarantine(window, cx);
            } else if key == "f5" && !self.busy {
                self.q_sessions = quarantine::list_sessions_info();
                cx.notify();
            }
            return;
        }
        match key.as_str() {
            "escape" => {
                if self.cleaning && self.busy {
                    self.request_cancel(cx);
                } else if self.open_menu.is_some() {
                    self.open_menu = None;
                    cx.notify();
                } else if self.selected_row.is_some() && !self.busy {
                    self.selected_row = None;
                    cx.notify();
                }
            }
            "f5" => {
                if !self.busy {
                    self.start_scan(window, cx);
                }
            }
            "up" => {
                if !self.busy {
                    let len = self.visible.len();
                    if let Some(next) = move_selection(self.selected_row, len, -1) {
                        self.selected_row = Some(next);
                        self.list_scroll
                            .scroll_to_item(next, ScrollStrategy::Nearest);
                        cx.notify();
                    }
                }
            }
            "down" => {
                if !self.busy {
                    let len = self.visible.len();
                    if let Some(next) = move_selection(self.selected_row, len, 1) {
                        self.selected_row = Some(next);
                        self.list_scroll
                            .scroll_to_item(next, ScrollStrategy::Nearest);
                        cx.notify();
                    }
                }
            }
            "space" => {
                if !self.busy
                    && let Some(row) = self.selected_row
                    && let Some(&idx) = self.visible.get(row)
                {
                    self.toggle_item(idx, cx);
                }
            }
            "enter" if !self.busy => self.start_clean(window, cx),
            _ => {}
        }
    }

    fn render_splash(&self, p: Palette) -> AnyElement {
        let lang = self.lang;
        let fraction = if self.splash_scan_done {
            Some(SPLASH_MAX_FRACTION)
        } else {
            self.splash_progress.and_then(|(done, total)| {
                if done > 0 {
                    splash_bar_fraction(done, total)
                } else {
                    None
                }
            })
        };
        let pct = fraction
            .map(|f| format!("{}%", (f * 100.0).round() as u32))
            .unwrap_or_else(|| "…".to_string());
        let status_txt = if self.splash_scan_done {
            i18n::t(lang, sid::READY).to_string()
        } else {
            i18n::t(lang, sid::SCANNING).to_string()
        };
        let detail = if self.splash_scan_done {
            String::new()
        } else {
            self.splash_detail.clone()
        };
        let bar = div()
            .relative()
            .w(px(340.))
            .h(px(6.))
            .rounded_full()
            .bg(rgb(p.track))
            .overflow_hidden()
            .child(progress_fill(p, "splash-bar", fraction));

        let card = div()
            .flex()
            .flex_col()
            .items_center()
            .w(px(430.))
            .px(px(28.))
            .py(px(32.))
            .gap(px(8.))
            .rounded_lg()
            .border_1()
            .border_color(rgb(p.border))
            .bg(rgb(p.panel))
            .shadow_lg()
            .child(
                img(self.icon.clone())
                    .w(px(96.))
                    .h(px(96.))
                    .object_fit(ObjectFit::Contain),
            )
            .child(
                div()
                    .mt(px(4.))
                    .text_2xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Roblox Cleaner"),
            )
            .child(
                div()
                    .px(px(8.))
                    .py(px(2.))
                    .rounded_full()
                    .bg(rgb(p.select_bg))
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
            )
            .child(div().w_full().mt(px(18.)).child(bar))
            .child(
                div()
                    .w(px(340.))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(status_txt)
                    .child(pct),
            )
            .child(
                div()
                    .flex()
                    .justify_center()
                    .w(px(360.))
                    .h(px(16.))
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .truncate()
                    .whitespace_nowrap()
                    .child(detail),
            );

        let root = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .child(card);
        if self.splash_closing {
            root.with_animation(
                "splash-fade",
                Animation::new(Duration::from_millis(SPLASH_FADE_MS)),
                |el, t| el.opacity(1.0 - t),
            )
            .into_any_element()
        } else {
            root.into_any_element()
        }
    }

    fn render_menu(&self, kind: Menu, p: Palette, cx: &mut Context<Self>) -> AnyElement {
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
            .border_color(rgb(p.border))
            .bg(rgb(p.panel))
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
                    .text_color(rgb(p.text))
                    .cursor_pointer()
                    .when(selected, |d| {
                        d.bg(rgb(p.select_bg)).font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!selected, |d| d.hover(move |s| s.bg(rgb(p.row_hover))))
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
                    .text_color(rgb(p.text))
                    .cursor_pointer()
                    .when(selected, |d| {
                        d.bg(rgb(p.select_bg)).font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!selected, |d| d.hover(move |s| s.bg(rgb(p.row_hover))))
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

    #[allow(clippy::too_many_arguments)]
    fn render_button(
        &self,
        id: &'static str,
        label: String,
        primary: bool,
        enabled: bool,
        p: Palette,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let base_bg = if primary { p.accent } else { p.panel };
        let hover_bg = if primary { p.accent_hover } else { p.hover_bg };
        let border = if primary { p.accent } else { p.border };
        let fg = if primary { p.on_accent } else { p.text };
        let listener = cx.listener(move |this, _: &ClickEvent, window, cx| {
            on_click(this, window, cx);
        });
        div()
            .id(id)
            .flex_1()
            .min_w(px(0.))
            .h(px(34.))
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded_md()
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(base_bg))
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(fg))
            .opacity(if enabled { 1.0 } else { 0.5 })
            .when(enabled, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(rgb(hover_bg)))
                    .on_click(listener)
            })
            .child(
                div()
                    .min_w(px(0.))
                    .truncate()
                    .whitespace_nowrap()
                    .child(label),
            )
    }

    fn render_small_button(
        &self,
        id: impl Into<gpui::ElementId>,
        label: String,
        enabled: bool,
        p: Palette,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let listener = cx.listener(move |this, _: &ClickEvent, window, cx| {
            on_click(this, window, cx);
        });
        div()
            .id(id)
            .flex_shrink_0()
            .h(px(24.))
            .px(px(8.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_color(rgb(p.border))
            .bg(rgb(p.panel))
            .text_sm()
            .text_color(rgb(p.text))
            .opacity(if enabled { 1.0 } else { 0.5 })
            .when(enabled, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.hover_bg)))
                    .on_click(listener)
            })
            .child(div().truncate().whitespace_nowrap().child(label))
    }

    fn render_update_banner(
        &self,
        lang: usize,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (text, action, dismissible) = match &self.update {
            UpdateState::Idle => return None,
            UpdateState::Available(tag) => (
                i18n::tf(lang, sid::UPDATE_AVAILABLE, &[Arg::S(tag)]),
                Some((
                    "update-download",
                    i18n::t(lang, sid::UPDATE_DOWNLOAD).to_string(),
                    Some(tag.clone()),
                )),
                true,
            ),
            UpdateState::Downloading { done, total, .. } => {
                let pct = download_percent(*done, *total).unwrap_or(0);
                (
                    i18n::tf(lang, sid::UPDATE_DOWNLOADING, &[Arg::U(pct as u64)]),
                    None,
                    false,
                )
            }
            UpdateState::Ready { tag, .. } => (
                i18n::tf(lang, sid::UPDATE_READY, &[Arg::S(tag)]),
                Some((
                    "update-restart",
                    i18n::t(lang, sid::UPDATE_RESTART).to_string(),
                    None,
                )),
                true,
            ),
            UpdateState::Failed(reason) => (
                i18n::tf(lang, sid::UPDATE_FAILED, &[Arg::S(reason)]),
                None,
                true,
            ),
        };
        let busy = self.busy;
        let action_btn = action.map(|(id, label, download_tag)| {
            let btn = div()
                .id(id)
                .flex_shrink_0()
                .h(px(22.))
                .px(px(8.))
                .flex()
                .items_center()
                .rounded_md()
                .bg(rgb(p.accent))
                .text_color(rgb(p.on_accent))
                .font_weight(FontWeight::MEDIUM);
            match download_tag {
                Some(tag) => btn
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.accent_hover)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        this.start_update_download(tag.clone(), cx);
                    }))
                    .child(label),
                None if busy => btn.opacity(0.55).child(label),
                None => btn
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.accent_hover)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                        this.apply_update(cx);
                    }))
                    .child(label),
            }
        });
        let mut banner = div()
            .id("update-banner")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .h(px(30.))
            .px(px(10.))
            .flex_shrink_0()
            .rounded_md()
            .border_1()
            .border_color(rgb(p.border))
            .bg(rgb(p.banner_bg))
            .text_sm()
            .text_color(rgb(p.text))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .whitespace_nowrap()
                    .child(text),
            );
        if let Some(btn) = action_btn {
            banner = banner.child(btn);
        }
        if dismissible {
            banner = banner.child(
                div()
                    .id("update-dismiss")
                    .flex_shrink_0()
                    .px(px(4.))
                    .cursor_pointer()
                    .text_color(rgb(p.muted))
                    .hover(move |s| s.text_color(rgb(p.text)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                        this.dismiss_update(cx);
                    }))
                    .child("✕"),
            );
        }
        Some(banner.into_any_element())
    }

    #[allow(clippy::too_many_arguments)]
    fn render_text_field(
        &self,
        id: &'static str,
        field: SettingsField,
        value: &str,
        placeholder: &str,
        fixed_width: Option<f32>,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let focused = self.set_focus == Some(field);
        let (label, muted) = if value.is_empty() && !focused {
            (placeholder.to_string(), true)
        } else if focused {
            (format!("{value}▏"), false)
        } else {
            (value.to_string(), false)
        };
        let field_div = div()
            .id(id)
            .h(px(28.))
            .px(px(8.))
            .flex()
            .items_center()
            .rounded_md()
            .border_1()
            .border_color(rgb(if focused { p.accent } else { p.border }))
            .bg(rgb(p.bg))
            .text_sm()
            .text_color(rgb(if muted { p.muted } else { p.text }))
            .cursor_text()
            .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                this.set_focus = Some(field);
                cx.notify();
            }))
            .child(
                div()
                    .w_full()
                    .min_w(px(0.))
                    .truncate()
                    .whitespace_nowrap()
                    .child(label),
            );
        match fixed_width {
            Some(w) => field_div.w(px(w)).flex_shrink_0(),
            None => field_div.flex_1().min_w(px(0.)),
        }
    }

    fn render_settings(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        let busy = self.busy;
        let title = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .flex_shrink_0()
            .child(
                div()
                    .flex_1()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(i18n::t(lang, sid::BTN_SETTINGS)),
            )
            .child(self.render_small_button(
                "btn-settings-back",
                i18n::t(lang, sid::BTN_BACK).to_string(),
                !busy,
                p,
                cx,
                |this, window, cx| this.close_settings(window, cx),
            ));

        let theme_btn = self.render_small_button(
            "set-theme",
            i18n::t(lang, self.theme_mode.label_id()).to_string(),
            true,
            p,
            cx,
            |this, _window, cx| this.toggle_theme(cx),
        );
        let check_now = self.render_small_button(
            "set-check-now",
            i18n::t(lang, sid::SET_CHECK_NOW).to_string(),
            !self.checking_update,
            p,
            cx,
            |this, _window, cx| this.check_updates_now(cx),
        );
        let auto_checked = self.settings.check_updates;
        let auto_row = div()
            .id("set-auto-update")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .flex_shrink_0()
            .cursor_pointer()
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                this.settings.check_updates = !this.settings.check_updates;
                this.settings.save();
                cx.notify();
            }))
            .child(
                div()
                    .size(px(16.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(if auto_checked {
                        p.accent
                    } else {
                        p.check_border
                    }))
                    .bg(rgb(if auto_checked { p.accent } else { p.panel }))
                    .when(auto_checked, |d| {
                        d.child(
                            div()
                                .text_color(rgb(p.on_accent))
                                .text_size(px(11.))
                                .child("✓"),
                        )
                    }),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(p.text))
                    .child(i18n::t(lang, sid::SET_AUTO_UPDATE)),
            );
        let general_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .flex_shrink_0()
            .child(
                div()
                    .w(px(86.))
                    .flex_shrink_0()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(i18n::t(lang, sid::SET_THEME)),
            )
            .child(theme_btn)
            .child(div().flex_1())
            .child(check_now);
        let auto_update_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .flex_shrink_0()
            .child(div().w(px(86.)).flex_shrink_0())
            .child(auto_row);

        let mut lang_grid = div().flex().flex_col().gap(px(4.));
        for row in 0..4 {
            let mut r = div().flex().flex_row().gap(px(4.));
            for col in 0..4 {
                let i = row * 4 + col;
                if i >= NLANG {
                    break;
                }
                let selected = self.lang == i;
                let btn = div()
                    .id(("set-lang", i))
                    .flex_1()
                    .min_w(px(0.))
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(if selected { p.accent } else { p.border }))
                    .bg(rgb(if selected { p.select_bg } else { p.panel }))
                    .text_size(px(12.))
                    .text_color(rgb(p.text))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.row_hover)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        this.set_settings_lang(i, cx);
                    }))
                    .child(
                        div()
                            .truncate()
                            .whitespace_nowrap()
                            .when(selected, |d| d.font_weight(FontWeight::SEMIBOLD))
                            .child(LANGS[i].name),
                    );
                r = r.child(btn);
            }
            lang_grid = lang_grid.child(r);
        }
        let lang_row = div()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(8.))
            .flex_shrink_0()
            .child(
                div()
                    .w(px(86.))
                    .flex_shrink_0()
                    .pt(px(2.))
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(i18n::t(lang, sid::SET_LANGUAGE)),
            )
            .child(div().flex_1().min_w(px(0.)).child(lang_grid));

        let q_dir_row = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .flex_shrink_0()
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(i18n::t(lang, sid::SET_QUARANTINE)),
            )
            .child(self.render_text_field(
                "set-quarantine",
                SettingsField::QuarantineDir,
                &self.set_quarantine,
                "%LOCALAPPDATA%\\rbxclean\\quarantine",
                None,
                p,
                cx,
            ));

        let age_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .flex_shrink_0()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(i18n::t(lang, sid::SET_MAX_AGE)),
            )
            .child(self.render_text_field(
                "set-max-age",
                SettingsField::MaxAge,
                &self.set_max_age,
                "0",
                Some(72.),
                p,
                cx,
            ));
        let mb_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .flex_shrink_0()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(i18n::t(lang, sid::SET_MAX_SIZE)),
            )
            .child(self.render_text_field(
                "set-max-mb",
                SettingsField::MaxSize,
                &self.set_max_mb,
                "0",
                Some(72.),
                p,
                cx,
            ));

        let ex_label = div()
            .flex_shrink_0()
            .text_sm()
            .text_color(rgb(p.text))
            .child(i18n::t(lang, sid::SET_EXCLUSIONS));
        let mut ex_list = div().flex().flex_col().gap(px(2.));
        if self.set_exclusions.is_empty() {
            ex_list = ex_list.child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(i18n::t(lang, sid::SET_NO_EXCLUSIONS)),
            );
        } else {
            for (i, ex) in self.set_exclusions.iter().enumerate() {
                let row = div()
                    .id(("ex-row", i))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.))
                    .h(px(24.))
                    .px(px(6.))
                    .rounded_sm()
                    .bg(rgb(p.bg))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .whitespace_nowrap()
                            .text_sm()
                            .text_color(rgb(p.text))
                            .child(ex.clone()),
                    )
                    .child(
                        div()
                            .id(("ex-remove", i))
                            .flex_shrink_0()
                            .px(px(4.))
                            .cursor_pointer()
                            .text_sm()
                            .text_color(rgb(p.muted))
                            .hover(move |s| s.text_color(rgb(p.danger)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                this.remove_exclusion(i, cx);
                            }))
                            .child("✕"),
                    );
                ex_list = ex_list.child(row);
            }
        }
        let ex_input_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.))
            .flex_shrink_0()
            .child(self.render_text_field(
                "set-ex-input",
                SettingsField::Exclusion,
                &self.set_exclusion_input,
                "C:\\...",
                None,
                p,
                cx,
            ))
            .child(self.render_small_button(
                "set-ex-add",
                i18n::t(lang, sid::SET_ADD).to_string(),
                true,
                p,
                cx,
                |this, _window, cx| this.add_exclusion(cx),
            ));
        let ex_hint = div()
            .flex_shrink_0()
            .text_size(px(12.))
            .text_color(rgb(p.muted))
            .child(i18n::t(lang, sid::SET_EXCLUSION_HINT));

        let content = div()
            .id("settings-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .gap(px(8.))
            .p(px(12.))
            .overflow_y_scroll()
            .child(general_row)
            .child(auto_update_row)
            .child(lang_row)
            .child(q_dir_row)
            .child(age_row)
            .child(mb_row)
            .child(ex_label)
            .child(ex_list)
            .child(ex_input_row)
            .child(ex_hint);

        let panel = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .rounded_md()
            .border_1()
            .border_color(rgb(p.border))
            .bg(rgb(p.panel))
            .overflow_hidden()
            .child(content);

        let save_btn = self.render_button(
            "btn-settings-save",
            i18n::t(lang, sid::SET_SAVE).to_string(),
            true,
            true,
            p,
            cx,
            |this, _window, cx| this.save_settings(cx),
        );
        let bottom_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.))
            .h(px(34.))
            .flex_shrink_0()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(self.settings_msg.clone()),
            )
            .child(div().w(px(140.)).flex_shrink_0().flex().child(save_btn));

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .px(px(14.))
            .pt(px(12.))
            .pb(px(14.))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                this.handle_key(ev, window, cx);
            }))
            .child(title)
            .child(panel)
            .child(bottom_row)
            .into_any_element()
    }

    fn render_quarantine(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        let busy = self.busy;
        let title = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .flex_shrink_0()
            .child(
                div()
                    .flex_1()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(i18n::t(lang, sid::Q_TITLE)),
            )
            .child(self.render_small_button(
                "btn-q-back",
                i18n::t(lang, sid::BTN_BACK).to_string(),
                !busy,
                p,
                cx,
                |this, window, cx| this.close_quarantine(window, cx),
            ));

        let open_btn = self.render_small_button(
            "q-open",
            i18n::t(lang, sid::Q_OPEN_FOLDER).to_string(),
            true,
            p,
            cx,
            |this, _window, cx| this.open_quarantine_folder(cx),
        );
        let prune_btn = self.render_small_button(
            "q-prune",
            i18n::t(lang, sid::Q_PRUNE).to_string(),
            !busy,
            p,
            cx,
            |this, window, cx| {
                this.confirm_quarantine_op(QuarantineOp::Prune, None, window, cx);
            },
        );
        let clear_btn = self.render_small_button(
            "q-clear",
            i18n::t(lang, sid::Q_CLEAR).to_string(),
            !busy && !self.q_sessions.is_empty(),
            p,
            cx,
            |this, window, cx| {
                this.confirm_quarantine_op(
                    QuarantineOp::Clear,
                    Some(sid::Q_CLEAR_CONFIRM),
                    window,
                    cx,
                );
            },
        );
        let toolbar = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.))
            .flex_shrink_0()
            .child(open_btn)
            .child(prune_btn)
            .child(clear_btn)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(self.q_msg.clone()),
            );

        let root_txt = quarantine::default_root().to_string_lossy().into_owned();
        let root_line = div()
            .flex_shrink_0()
            .truncate()
            .whitespace_nowrap()
            .text_size(px(12.))
            .text_color(rgb(p.muted))
            .child(root_txt);

        let list_content: AnyElement = if self.q_sessions.is_empty() {
            div()
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(rgb(p.muted))
                .child(i18n::t(lang, sid::Q_EMPTY))
                .into_any_element()
        } else {
            let mut list = div().flex().flex_col();
            let total = self.q_sessions.len();
            for (row_idx, s) in self.q_sessions.iter().rev().enumerate() {
                let items_txt = i18n::tf(lang, sid::Q_ITEMS, &[Arg::U(s.items as u64)]);
                let size_txt = util::fmt_size(s.bytes, lang);
                let restore_name = s.name.clone();
                let delete_name = s.name.clone();
                let row = div()
                    .id(("q-row", row_idx))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .h(px(32.))
                    .px(px(10.))
                    .border_b_1()
                    .border_color(rgb(p.border))
                    .text_sm()
                    .child(
                        div()
                            .w(px(154.))
                            .flex_shrink_0()
                            .truncate()
                            .whitespace_nowrap()
                            .text_color(rgb(p.text))
                            .child(s.date.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .whitespace_nowrap()
                            .text_size(px(12.))
                            .text_color(rgb(p.muted))
                            .child(s.name.clone()),
                    )
                    .child(
                        div()
                            .w(px(84.))
                            .flex_shrink_0()
                            .truncate()
                            .whitespace_nowrap()
                            .text_color(rgb(p.muted))
                            .child(items_txt),
                    )
                    .child(
                        div()
                            .w(px(84.))
                            .flex_shrink_0()
                            .truncate()
                            .whitespace_nowrap()
                            .text_color(rgb(p.muted))
                            .child(size_txt),
                    )
                    .child(self.render_small_button(
                        ("q-restore", row_idx),
                        i18n::t(lang, sid::Q_RESTORE).to_string(),
                        !busy,
                        p,
                        cx,
                        move |this, window, cx| {
                            this.confirm_quarantine_op(
                                QuarantineOp::Restore(restore_name.clone()),
                                Some(sid::RESTORE_CONFIRM),
                                window,
                                cx,
                            );
                        },
                    ))
                    .child(self.render_small_button(
                        ("q-delete", row_idx),
                        i18n::t(lang, sid::Q_DELETE).to_string(),
                        !busy,
                        p,
                        cx,
                        move |this, window, cx| {
                            this.confirm_quarantine_op(
                                QuarantineOp::Delete(delete_name.clone()),
                                Some(sid::Q_DELETE_CONFIRM),
                                window,
                                cx,
                            );
                        },
                    ));
                list = list.child(row);
            }
            let _ = total;
            div()
                .id("q-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .child(list)
                .into_any_element()
        };

        let panel = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .rounded_md()
            .border_1()
            .border_color(rgb(p.border))
            .bg(rgb(p.panel))
            .overflow_hidden()
            .child(list_content);

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .px(px(14.))
            .pt(px(12.))
            .pb(px(14.))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                this.handle_key(ev, window, cx);
            }))
            .child(title)
            .child(toolbar)
            .child(root_line)
            .child(panel)
            .into_any_element()
    }
}

/// Download percentage for the update banner, when the total size is known.
fn download_percent(done: u64, total: Option<u64>) -> Option<u32> {
    let total = total.filter(|&t| t > 0)?;
    Some(((done.min(total) as f64 / total as f64) * 100.0).round() as u32)
}

fn yes_no(lang: usize) -> [PromptButton; 2] {
    [
        PromptButton::new(i18n::t(lang, sid::YES)),
        PromptButton::cancel(i18n::t(lang, sid::NO)),
    ]
}

fn close_only(lang: usize) -> [PromptButton; 1] {
    [PromptButton::ok(i18n::t(lang, sid::CLOSE))]
}

/// Native task dialogs reject main instructions longer than 200 characters and show
/// newlines poorly there. Use the first line as the instruction and pass the rest as detail.
fn prompt_parts(msg: &str) -> (String, Option<String>) {
    let (first, rest) = match msg.split_once('\n') {
        Some((head, tail)) => (head, tail.trim_start_matches('\n')),
        None => (msg, ""),
    };
    let (head, overflow) = split_instruction(first, 180);
    let mut detail = overflow;
    if !rest.is_empty() {
        if !detail.is_empty() {
            detail.push_str("\n\n");
        }
        detail.push_str(rest);
    }
    (head, (!detail.is_empty()).then_some(detail))
}

/// Keeps `s` whole when it fits in `max` characters; otherwise splits at the last
/// whitespace before the limit (or hard-splits) and returns the remainder.
#[allow(clippy::explicit_counter_loop)]
fn split_instruction(s: &str, max: usize) -> (String, String) {
    if s.chars().count() <= max {
        return (s.to_string(), String::new());
    }
    let mut count = 0usize;
    let mut cut = s.len();
    let mut last_space: Option<usize> = None;
    for (idx, ch) in s.char_indices() {
        if count == max {
            cut = idx;
            break;
        }
        if ch.is_whitespace() {
            last_space = Some(idx);
        }
        count += 1;
    }
    let split = last_space.filter(|&pos| pos > 0).unwrap_or(cut);
    let head = s[..split].trim_end().to_string();
    let tail = s[split..].trim_start().to_string();
    (head, tail)
}

fn scan_detail_text(lang: usize, u: &scan::ScanUpdate) -> String {
    if u.label.is_empty() {
        return String::new();
    }
    let sz = util::fmt_size(u.bytes, lang);
    i18n::tf(
        lang,
        sid::SCAN_DETAIL,
        &[Arg::S(&u.label), Arg::U(u.files), Arg::S(&sz)],
    )
}

fn delete_detail_text(lang: usize, u: &clean::CleanUpdate) -> String {
    if u.label.is_empty() {
        return String::new();
    }
    let sz = util::fmt_size(u.bytes, lang);
    i18n::tf(
        lang,
        sid::DELETE_DETAIL,
        &[Arg::S(&u.label), Arg::U(u.files), Arg::S(&sz)],
    )
}

fn splash_can_close(visible: bool, min_elapsed: bool, scan_done: bool) -> bool {
    visible && min_elapsed && scan_done
}

fn progress_fraction(done: usize, total: usize) -> Option<f32> {
    (total > 0).then(|| (done as f32 / total as f32).clamp(0.0, 1.0))
}

/// Splash bar stays below 100% until the window closes.
fn splash_bar_fraction(done: usize, total: usize) -> Option<f32> {
    progress_fraction(done, total).map(|f| f * SPLASH_MAX_FRACTION)
}

/// Overall work fraction: completed items plus the optional fraction of the current item.
fn work_fraction(done_items: usize, total_items: usize, item_fraction: Option<f32>) -> Option<f32> {
    if total_items == 0 {
        return None;
    }
    let sub = item_fraction.unwrap_or(0.0).clamp(0.0, 1.0);
    Some(((done_items as f32 + sub) / total_items as f32).clamp(0.0, 1.0))
}

/// Keyboard selection movement in a list of `len` rows. `delta` is -1 (up) or +1 (down).
fn move_selection(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    let step = delta.unsigned_abs();
    match (current, delta.is_negative()) {
        (None, false) => Some(0),
        (None, true) => Some(last),
        (Some(i), false) => Some((i.saturating_add(step)).min(last)),
        (Some(i), true) => Some(i.saturating_sub(step)),
    }
}

/// Builds a progress fill: a determinate width or a looping indeterminate segment.
fn progress_fill(p: Palette, id: &'static str, fraction: Option<f32>) -> AnyElement {
    match fraction {
        Some(fraction) => div()
            .h_full()
            .rounded_full()
            .bg(rgb(p.accent))
            .w(relative(fraction.clamp(0.0, 1.0)))
            .into_any_element(),
        None => div()
            .absolute()
            .top_0()
            .left_0()
            .h_full()
            .w(relative(0.3))
            .rounded_full()
            .bg(rgb(p.accent))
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
            let (main, detail) = prompt_parts(i18n::t(lang, sid::BUSYMSG));
            let receiver = window.prompt(
                PromptLevel::Info,
                &main,
                detail.as_deref(),
                &close_only(lang),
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let p = theme::resolve_palette(self.theme_mode, dark);
        if self.splash_visible {
            return self.render_splash(p);
        }
        match self.view {
            View::Settings => return self.render_settings(p, cx),
            View::Quarantine => return self.render_quarantine(p, cx),
            View::Main => {}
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
            .border_color(rgb(if level_open { p.accent } else { p.border }))
            .bg(rgb(p.panel))
            .text_sm()
            .text_color(rgb(p.text))
            .when(busy, |d| d.opacity(0.55))
            .when(!busy, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.border_color(rgb(p.trigger_hover_border)))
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
            .child(div().flex_shrink_0().text_color(rgb(p.muted)).child("▾"))
            .when(level_open, |d| {
                d.child(self.render_menu(Menu::Level, p, cx))
            });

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
            .border_color(rgb(if lang_open { p.accent } else { p.border }))
            .bg(rgb(p.panel))
            .text_sm()
            .text_color(rgb(p.text))
            .when(busy, |d| d.opacity(0.55))
            .when(!busy, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.border_color(rgb(p.trigger_hover_border)))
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
            .child(div().flex_shrink_0().text_color(rgb(p.muted)).child("▾"))
            .when(lang_open, |d| d.child(self.render_menu(Menu::Lang, p, cx)));

        let top_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .flex_shrink_0()
            .child(
                div()
                    .flex_shrink_0()
                    .text_sm()
                    .text_color(rgb(p.muted))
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
            .min_w(px(0.))
            .flex_1()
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
                    .border_color(rgb(if all_checked {
                        p.accent
                    } else {
                        p.check_border
                    }))
                    .bg(rgb(if all_checked { p.accent } else { p.panel }))
                    .when(all_checked, |d| {
                        d.child(
                            div()
                                .text_color(rgb(p.on_accent))
                                .text_size(px(11.))
                                .child("✓"),
                        )
                    }),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .truncate()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(rgb(p.text))
                    .child(i18n::t(lang, sid::ALLPROF)),
            );

        let backups_btn = self.render_small_button(
            "btn-backups",
            i18n::t(lang, sid::BTN_BACKUPS).to_string(),
            !busy,
            p,
            cx,
            |this, window, cx| this.open_quarantine(window, cx),
        );
        let restore_btn = self.render_small_button(
            "btn-restore",
            i18n::t(lang, sid::BTN_RESTORE).to_string(),
            !busy,
            p,
            cx,
            |this, window, cx| this.start_restore(window, cx),
        );
        let settings_btn = self.render_small_button(
            "btn-settings",
            i18n::t(lang, sid::BTN_SETTINGS).to_string(),
            !busy,
            p,
            cx,
            |this, window, cx| this.open_settings(window, cx),
        );
        let second_row = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .flex_shrink_0()
            .child(all_row)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.))
                    .flex_shrink_0()
                    .child(backups_btn)
                    .child(restore_btn)
                    .child(settings_btn),
            );

        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(30.))
            .px(px(8.))
            .gap(px(8.))
            .flex_shrink_0()
            .bg(rgb(p.header_bg))
            .border_b_1()
            .border_color(rgb(p.border))
            .text_sm()
            .text_color(rgb(p.muted))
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
        let selected_row = self.selected_row;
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
                        let excluded = it.excluded;
                        let label = if excluded {
                            format!("{}  ({})", it.label(lang), i18n::t(lang, sid::EXCLUDED))
                        } else {
                            it.label(lang)
                        };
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
                        let selected = selected_row == Some(row);
                        let row_bg = if selected { p.select_bg } else { p.row_hover };
                        let toggle = cx.listener(
                            move |this: &mut CleanerApp, _: &ClickEvent, _window, cx| {
                                this.selected_row = Some(row);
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
                            .text_color(rgb(p.text))
                            .when(selected, |d| d.bg(rgb(p.select_bg)))
                            .when(!busy && !excluded, |d| {
                                d.cursor_pointer()
                                    .hover(move |s| s.bg(rgb(row_bg)))
                                    .on_click(toggle)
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
                                    .border_color(rgb(if checked {
                                        p.accent
                                    } else {
                                        p.check_border
                                    }))
                                    .bg(rgb(if checked { p.accent } else { p.panel }))
                                    .when(checked, |d| {
                                        d.child(
                                            div()
                                                .text_color(rgb(p.on_accent))
                                                .text_size(px(11.))
                                                .child("✓"),
                                        )
                                    })
                                    .when(excluded, |d| {
                                        d.child(
                                            div()
                                                .text_color(rgb(p.muted))
                                                .text_size(px(11.))
                                                .child("–"),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .truncate()
                                    .whitespace_nowrap()
                                    .text_color(rgb(if excluded {
                                        p.muted
                                    } else if danger {
                                        p.danger
                                    } else {
                                        p.text
                                    }))
                                    .child(label),
                            )
                            .child(
                                div()
                                    .w(px(120.))
                                    .flex_shrink_0()
                                    .truncate()
                                    .whitespace_nowrap()
                                    .text_color(rgb(p.muted))
                                    .child(prof),
                            )
                            .child(
                                div()
                                    .w(px(90.))
                                    .flex_shrink_0()
                                    .truncate()
                                    .whitespace_nowrap()
                                    .text_color(rgb(p.muted))
                                    .child(size_txt),
                            )
                            .child(
                                div()
                                    .w(px(44.))
                                    .flex_shrink_0()
                                    .text_color(rgb(p.muted))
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
            .border_color(rgb(p.border))
            .bg(rgb(p.panel))
            .overflow_hidden()
            .child(header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.))
                    .child(list.track_scroll(&self.list_scroll).size_full()),
            );

        let status_line = div()
            .flex()
            .items_center()
            .h(px(24.))
            .flex_shrink_0()
            .text_sm()
            .text_color(rgb(p.muted))
            .child(
                div()
                    .w_full()
                    .truncate()
                    .whitespace_nowrap()
                    .child(self.status.clone()),
            );

        let work_fraction = self
            .work_progress
            .and_then(|(done, total)| work_fraction(done, total, self.work_item_fraction));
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
                    .bg(rgb(p.track))
                    .overflow_hidden()
                    .child(progress_fill(p, "work-bar", work_fraction)),
            )
            .child(
                div()
                    .w(px(42.))
                    .flex_shrink_0()
                    .text_sm()
                    .text_right()
                    .text_color(rgb(p.muted))
                    .child(work_pct),
            );

        let work_detail_line = div().h(px(16.)).flex_shrink_0().child(
            div()
                .w_full()
                .truncate()
                .whitespace_nowrap()
                .text_sm()
                .text_color(rgb(p.muted))
                .child(self.work_detail.clone()),
        );

        let scan_btn = self.render_button(
            "btn-scan",
            i18n::t(lang, sid::BTN_SCAN).to_string(),
            false,
            !busy,
            p,
            cx,
            |this, window, cx| this.start_scan(window, cx),
        );
        let kill_btn = self.render_button(
            "btn-kill",
            i18n::t(lang, sid::BTN_KILL).to_string(),
            false,
            !busy,
            p,
            cx,
            |this, window, cx| this.kill_procs(window, cx),
        );
        let clean_or_cancel = if self.cleaning && busy {
            self.render_button(
                "btn-cancel",
                i18n::t(lang, sid::CANCEL).to_string(),
                true,
                true,
                p,
                cx,
                |this, _window, cx| this.request_cancel(cx),
            )
        } else {
            self.render_button(
                "btn-clean",
                i18n::t(lang, sid::BTN_CLEAN).to_string(),
                true,
                !busy,
                p,
                cx,
                |this, window, cx| this.start_clean(window, cx),
            )
        };

        let buttons = div()
            .flex()
            .flex_row()
            .gap(px(8.))
            .h(px(34.))
            .flex_shrink_0()
            .child(scan_btn)
            .child(kill_btn)
            .child(clean_or_cancel);

        let update_banner = self.render_update_banner(lang, p, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .px(px(14.))
            .pt(px(12.))
            .pb(px(14.))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                this.handle_key(ev, window, cx);
            }))
            .child(top_row)
            .child(second_row)
            .when_some(update_banner, |d, banner| d.child(banner))
            .child(table)
            .when(busy, |d| d.child(work_bar).child(work_detail_line))
            .child(status_line)
            .child(buttons)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_percent_clamps_and_handles_unknown_total() {
        assert_eq!(download_percent(0, None), None);
        assert_eq!(download_percent(5, Some(0)), None);
        assert_eq!(download_percent(0, Some(100)), Some(0));
        assert_eq!(download_percent(50, Some(100)), Some(50));
        assert_eq!(download_percent(200, Some(100)), Some(100));
        assert_eq!(download_percent(1, Some(3)), Some(33));
    }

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

    #[test]
    fn splash_bar_stays_below_full() {
        assert_eq!(splash_bar_fraction(0, 0), None);
        assert_eq!(splash_bar_fraction(0, 4), Some(0.0));
        let half = splash_bar_fraction(2, 4).unwrap();
        assert!((half - 0.47).abs() < 0.0001);
        let full = splash_bar_fraction(4, 4).unwrap();
        assert!((full - SPLASH_MAX_FRACTION).abs() < 0.0001);
        assert!(full < 1.0);
    }

    #[test]
    fn work_fraction_blends_item_progress() {
        assert_eq!(work_fraction(0, 0, None), None);
        assert_eq!(work_fraction(0, 4, None), Some(0.0));
        let f = work_fraction(1, 4, Some(0.5)).unwrap();
        assert!((f - 0.375).abs() < 0.0001);
        let clamped_low = work_fraction(0, 4, Some(-2.0)).unwrap();
        assert_eq!(clamped_low, 0.0);
        let clamped_high = work_fraction(4, 4, Some(2.0)).unwrap();
        assert_eq!(clamped_high, 1.0);
    }

    #[test]
    fn keyboard_selection_moves_and_clamps() {
        assert_eq!(move_selection(None, 0, 1), None);
        assert_eq!(move_selection(Some(0), 0, 1), None);
        assert_eq!(move_selection(None, 3, 1), Some(0));
        assert_eq!(move_selection(None, 3, -1), Some(2));
        assert_eq!(move_selection(Some(0), 3, -1), Some(0));
        assert_eq!(move_selection(Some(1), 3, -1), Some(0));
        assert_eq!(move_selection(Some(1), 3, 1), Some(2));
        assert_eq!(move_selection(Some(2), 3, 1), Some(2));
    }

    #[test]
    fn prompt_parts_splits_first_line_and_keeps_short_text() {
        assert_eq!(
            prompt_parts("Short message"),
            ("Short message".into(), None)
        );
        assert_eq!(
            prompt_parts("First line\nsecond line\n\nthird"),
            ("First line".into(), Some("second line\n\nthird".into()))
        );
        assert_eq!(
            prompt_parts("Head\n\nBody"),
            ("Head".into(), Some("Body".into()))
        );
    }

    #[test]
    fn prompt_parts_limits_main_instruction_length() {
        let long_single = format!("{} words{}", "word ".repeat(60), " end");
        let (head, detail) = prompt_parts(&long_single);
        assert!(head.chars().count() <= 180);
        let detail = detail.expect("overflow goes to detail");
        assert!(head.len() + detail.len() < long_single.len() + 2);
        assert!(head.starts_with("word"));
        assert!(!head.ends_with(' '));

        let long_word = "ő".repeat(220);
        let (head, detail) = prompt_parts(&long_word);
        assert_eq!(head.chars().count(), 180);
        assert_eq!(detail.unwrap().chars().count(), 40);

        let multiline = format!("{}\nBody", "word ".repeat(60));
        let (head, detail) = prompt_parts(&multiline);
        assert!(head.chars().count() <= 180);
        let detail = detail.unwrap();
        assert!(detail.ends_with("\n\nBody"));
    }
}
