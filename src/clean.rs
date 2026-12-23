//! The cleanup worker: moves selected items into quarantine, handles Store packages,
//! writes the log and reports detailed progress.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::fsops::{self, DeleteStats};
use crate::i18n::{self, Arg};
use crate::items::{Item, Kind};
use crate::lang_table::sid;
use crate::log::Logger;
use crate::proc;
use crate::profile::{self, Profile};
use crate::quarantine::QuarantineSession;
use crate::util;
use crate::win::{self, RegKey, Root};
use windows::Win32::System::Registry::{KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SAM_FLAGS};

/// Options for a cleanup run.
#[derive(Clone, Debug, Default)]
pub struct CleanOptions {
    pub lang: usize,
    pub all: bool,
    /// Close running Roblox processes before touching files.
    pub kill_processes: bool,
    /// Quarantine root; `None` uses `%LOCALAPPDATA%\rbxclean\quarantine`.
    pub quarantine_root: Option<PathBuf>,
    /// Set to true to stop after the current item.
    pub cancel: Option<Arc<AtomicBool>>,
}

/// Detailed progress event during cleanup. `bytes`/`files` count the current item.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CleanUpdate {
    pub done_items: usize,
    pub total_items: usize,
    pub label: String,
    pub files: u64,
    pub bytes: u64,
    /// Expected total bytes of the current item (0 when unknown).
    pub item_bytes: u64,
}

/// Result of one selected item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemStatus {
    Removed,
    Failed,
    PendingReboot,
    Refused,
    Skipped,
}

impl ItemStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ItemStatus::Removed => "removed",
            ItemStatus::Failed => "failed",
            ItemStatus::PendingReboot => "pending_reboot",
            ItemStatus::Refused => "refused",
            ItemStatus::Skipped => "skipped",
        }
    }
}

/// One processed item, used for summaries.
#[derive(Clone, Debug)]
pub struct CleanRecord {
    pub label: String,
    pub path: String,
    pub kind: &'static str,
    /// Bytes actually moved to quarantine / freed.
    pub size: u64,
    pub files: u64,
    pub status: ItemStatus,
    /// Quarantine folder where this item can be restored from.
    pub backup: Option<String>,
}

/// Result of a full cleanup run.
#[derive(Clone, Debug, Default)]
pub struct CleanOutcome {
    pub stats: DeleteStats,
    pub removed_items: usize,
    pub removed_bytes: u64,
    pub records: Vec<CleanRecord>,
    pub quarantine_dir: Option<String>,
    pub cancelled: bool,
    pub log_path: String,
}

pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Path => "path",
        Kind::Glob => "glob",
        Kind::Reg => "registry_key",
        Kind::Run => "registry_value",
        Kind::Store => "store_package",
        Kind::OldVer => "old_versions",
    }
}

/// Snapshots and removes StartupApproved flags ("enabled/disabled in Task Manager") of
/// deleted Startup shortcuts.
fn drop_approved(
    it: &Item,
    profiles: &[Profile],
    session: &mut QuarantineSession,
    logger: &mut Logger,
) {
    let Some(pi) = it.profile else { return };
    let Some(sep) = it.path.rfind('\\') else {
        return;
    };
    let mask = &it.path[sep + 1..];
    let Some(p) = profiles.get(pi) else { return };
    let Some((root, key)) = profile::reg_path(
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
        p,
    ) else {
        return;
    };
    let access = REG_SAM_FLAGS(KEY_QUERY_VALUE.0 | KEY_SET_VALUE.0);
    let Some(k) = RegKey::open(root, &key, access) else {
        return;
    };
    for v in win::reg_enum_values(k.raw()) {
        if util::path_match_spec(&v.name, mask) {
            if session.snapshot_reg_value(root, &key, &v.name) {
                if !win::reg_delete_value(k.raw(), &v.name) {
                    logger.log("  startup approved delete failed");
                }
            } else {
                logger.log("  startup approved snapshot failed");
            }
        }
    }
}

fn clean_run(
    it: &Item,
    session: &mut QuarantineSession,
    logger: &mut Logger,
    stats: &mut DeleteStats,
) -> bool {
    let rv = it.run_value.as_deref().unwrap_or("");
    let Some(k) = RegKey::open(it.root, &it.path, KEY_SET_VALUE) else {
        logger.log("  access denied (administrator rights required)");
        stats.failed += 1;
        return false;
    };
    if !session.snapshot_reg_value(it.root, &it.path, rv) {
        logger.log("  value snapshot failed");
        stats.failed += 1;
        drop(k);
        return false;
    }
    let mut ok = true;
    if !win::reg_delete_value(k.raw(), rv) {
        logger.log("  value delete failed");
        stats.failed += 1;
        ok = false;
    }
    drop(k);
    if !it.path.contains("RunOnce") {
        // Also remove the Task Manager "enabled/disabled" flags of that Run value.
        let pre = if it.root == Root::Hku {
            match it.path.find('\\') {
                Some(pos) => &it.path[..=pos],
                None => "",
            }
        } else {
            ""
        };
        let access = REG_SAM_FLAGS(KEY_QUERY_VALUE.0 | KEY_SET_VALUE.0);
        for sa in [
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
        ] {
            let q = format!("{pre}{sa}");
            if let Some(k2) = RegKey::open(it.root, &q, access) {
                for v in win::reg_enum_values(k2.raw()) {
                    if v.name.eq_ignore_ascii_case(rv)
                        && session.snapshot_reg_value(it.root, &q, &v.name)
                    {
                        let _ = win::reg_delete_value(k2.raw(), &v.name);
                    }
                }
            }
        }
    }
    ok
}

fn store_remove_command(pfn: &str, sid: &str, all: bool) -> String {
    if all && !sid.is_empty() {
        format!(
            "powershell.exe -NoProfile -ExecutionPolicy Bypass -Command \"Get-AppxPackage -AllUsers | Where-Object {{ $_.PackageFamilyName -eq '{pfn}' }} | ForEach-Object {{ Remove-AppxPackage -Package $_.PackageFullName -User '{sid}' }}\""
        )
    } else {
        format!(
            "powershell.exe -NoProfile -ExecutionPolicy Bypass -Command \"Get-AppxPackage | Where-Object {{ $_.PackageFamilyName -eq '{pfn}' }} | Remove-AppxPackage\""
        )
    }
}

fn clean_store(it: &Item, profiles: &[Profile], all: bool, stats: &mut DeleteStats) {
    let Some(sep) = it.path.rfind('\\') else {
        return;
    };
    if !util::safe_path(&it.path) {
        return;
    }
    let pfn = &it.path[sep + 1..];
    let sid_of = it
        .profile
        .and_then(|i| profiles.get(i))
        .map(|p| p.sid.as_str())
        .unwrap_or("");
    let cmd = store_remove_command(pfn, sid_of, all);
    win::create_process_wait(&cmd, 180_000);
    if win::path_attrs(&it.path).is_some() {
        fsops::del_tree(&it.path, None, false, stats);
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_detail(
    detail: &mut dyn FnMut(CleanUpdate),
    done: usize,
    total: usize,
    label: &str,
    files: u64,
    bytes: u64,
    item_bytes: u64,
) {
    detail(CleanUpdate {
        done_items: done,
        total_items: total,
        label: label.to_string(),
        files,
        bytes,
        item_bytes,
    });
}

fn dir_walk(path: &str) -> fsops::SizeWalk {
    fsops::dir_size_detailed(path, None, false, &mut |_, _| {})
}

/// Deletes all found & checked items of `items`, reporting status lines to `status`.
pub fn clean_all(
    items: &[Item],
    profiles: &[Profile],
    lang: usize,
    all: bool,
    exe_dir: &str,
    status: &mut dyn FnMut(&str),
) -> DeleteStats {
    clean_all_with_progress(items, profiles, lang, all, exe_dir, status, &mut |_, _| {})
}

/// Like [`clean_all`], additionally reporting `(done, total)` after each selected item.
pub fn clean_all_with_progress(
    items: &[Item],
    profiles: &[Profile],
    lang: usize,
    all: bool,
    exe_dir: &str,
    status: &mut dyn FnMut(&str),
    progress: &mut dyn FnMut(usize, usize),
) -> DeleteStats {
    let opts = CleanOptions {
        lang,
        all,
        kill_processes: true,
        ..CleanOptions::default()
    };
    clean_with_options(
        items,
        profiles,
        exe_dir,
        &opts,
        status,
        progress,
        &mut |_| {},
    )
    .stats
}

/// Runs a cleanup with quarantine, cancellation and detailed progress/report support.
/// `progress` is called with `(done, total)` first as `(0, total)` and after every item.
/// `detail` receives live item/file/byte progress for the work bar and detail line.
pub fn clean_with_options(
    items: &[Item],
    profiles: &[Profile],
    exe_dir: &str,
    opts: &CleanOptions,
    status: &mut dyn FnMut(&str),
    progress: &mut dyn FnMut(usize, usize),
    detail: &mut dyn FnMut(CleanUpdate),
) -> CleanOutcome {
    let lang = opts.lang;
    let mut outcome = CleanOutcome {
        log_path: format!("{exe_dir}\\rbxclean.log"),
        ..CleanOutcome::default()
    };
    let mut logger = Logger::new();
    logger.open(exe_dir);
    logger.log("=== cleanup ===");
    let mut stats = DeleteStats::default();
    let total = items
        .iter()
        .filter(|it| it.found && it.checked && !it.excluded)
        .count();
    let mut done = 0usize;
    progress(0, total);
    emit_detail(detail, 0, total, "", 0, 0, 0);

    let is_cancelled = || {
        opts.cancel
            .as_ref()
            .is_some_and(|c| c.load(Ordering::Relaxed))
    };

    status(i18n::t(lang, sid::CLOSING));
    if !is_cancelled() && opts.kill_processes {
        proc::close_roblox();
    }

    let qroot = opts
        .quarantine_root
        .clone()
        .unwrap_or_else(crate::quarantine::default_root);
    let mut session = match QuarantineSession::create_at(&qroot) {
        Ok(s) => Some(s),
        Err(_) => {
            logger.log("  quarantine folder could not be created");
            None
        }
    };

    for it in items {
        if !it.found || !it.checked || it.excluded {
            continue;
        }
        if is_cancelled() {
            outcome.cancelled = true;
            break;
        }
        let label = it.label(lang);
        let line = i18n::tf(lang, sid::DELETING, &[Arg::S(&label)]);
        status(&line);
        logger.log(&it.path);

        let failed_before = stats.failed;
        let pending_before = stats.pending;
        let item_bytes_total = it.size;
        let mut moved_bytes = 0u64;
        let mut moved_files = 0u64;
        let mut refused = false;
        let mut attempted = false;
        let mut succeeded = false;

        emit_detail(detail, done, total, &label, 0, 0, item_bytes_total);

        match it.kind {
            Kind::Reg => {
                attempted = true;
                match session.as_mut() {
                    Some(s) => {
                        if s.snapshot_reg_tree(it.root, &it.path) {
                            if win::reg_delete_tree(it.root, &it.path) {
                                succeeded = true;
                            } else {
                                logger.log("  key delete failed");
                                stats.failed += 1;
                            }
                        } else {
                            logger.log("  key snapshot failed");
                            stats.failed += 1;
                        }
                    }
                    None => {
                        logger.log("  quarantine unavailable");
                        stats.failed += 1;
                    }
                }
            }
            Kind::Run => {
                attempted = true;
                match session.as_mut() {
                    Some(s) => succeeded = clean_run(it, s, &mut logger, &mut stats),
                    None => {
                        logger.log("  quarantine unavailable");
                        stats.failed += 1;
                    }
                }
            }
            Kind::Store => {
                attempted = true;
                logger.log("  Store package: removed permanently (not backed up)");
                clean_store(it, profiles, opts.all, &mut stats);
                succeeded = stats.failed == failed_before;
            }
            Kind::OldVer => {
                if !util::safe_path(&it.path) {
                    logger.log("  refused: path failed the safety check");
                    refused = true;
                } else if let Some(s) = session.as_mut() {
                    attempted = true;
                    for child in fsops::old_version_dirs(&it.path) {
                        let walk = dir_walk(&child);
                        let mut copied_now = 0u64;
                        let ok = s.store_path_with_progress(&child, &mut |n| {
                            copied_now += n;
                            emit_detail(
                                detail,
                                done,
                                total,
                                &label,
                                moved_files,
                                moved_bytes + copied_now.min(walk.bytes.max(copied_now)),
                                item_bytes_total,
                            );
                        });
                        if ok {
                            let added = if copied_now > 0 {
                                copied_now
                            } else {
                                walk.bytes
                            };
                            moved_bytes += added;
                            moved_files += walk.files;
                            emit_detail(
                                detail,
                                done,
                                total,
                                &label,
                                moved_files,
                                moved_bytes,
                                item_bytes_total,
                            );
                        } else {
                            logger.log(&format!("  move failed: {child}"));
                            stats.failed += 1;
                        }
                    }
                    succeeded = stats.failed == failed_before;
                } else {
                    logger.log("  quarantine unavailable");
                    stats.failed += 1;
                }
            }
            Kind::Glob => {
                if !util::safe_path(&it.path) {
                    logger.log("  refused: path failed the safety check");
                    refused = true;
                } else if let Some(s) = session.as_mut() {
                    attempted = true;
                    if let Some(sep) = it.path.rfind('\\') {
                        let dir = &it.path[..sep];
                        for e in win::find_files(&it.path, false) {
                            if e.is_dir() {
                                continue;
                            }
                            let full = format!("{dir}\\{}", e.name);
                            let mut copied_now = 0u64;
                            let ok = s.store_path_with_progress(&full, &mut |n| {
                                copied_now += n;
                                emit_detail(
                                    detail,
                                    done,
                                    total,
                                    &label,
                                    moved_files,
                                    moved_bytes + copied_now.min(e.size.max(copied_now)),
                                    item_bytes_total,
                                );
                            });
                            if ok {
                                moved_bytes += if copied_now > 0 { copied_now } else { e.size };
                                moved_files += 1;
                                emit_detail(
                                    detail,
                                    done,
                                    total,
                                    &label,
                                    moved_files,
                                    moved_bytes,
                                    item_bytes_total,
                                );
                            } else {
                                logger.log(&format!("  move failed: {full}"));
                                stats.failed += 1;
                            }
                        }
                        if util::contains_ignore_ascii_case(&it.path, "\\Startup\\") {
                            drop_approved(it, profiles, s, &mut logger);
                        }
                    }
                    succeeded = stats.failed == failed_before;
                } else {
                    logger.log("  quarantine unavailable");
                    stats.failed += 1;
                }
            }
            Kind::Path => {
                if let Some(attrs) = win::path_attrs(&it.path) {
                    if !util::safe_path(&it.path) {
                        logger.log("  refused: path failed the safety check");
                        refused = true;
                    } else if let Some(s) = session.as_mut() {
                        attempted = true;
                        if attrs & win::ATTR_REPARSE_POINT != 0 {
                            let mut copied_now = 0u64;
                            let ok = s.store_path_with_progress(&it.path, &mut |n| {
                                copied_now += n;
                                emit_detail(
                                    detail,
                                    done,
                                    total,
                                    &label,
                                    moved_files,
                                    moved_bytes + copied_now,
                                    item_bytes_total,
                                );
                            });
                            if ok {
                                moved_bytes += if copied_now > 0 { copied_now } else { it.size };
                                moved_files += 1;
                                succeeded = true;
                            } else {
                                logger.log("  move failed");
                                stats.failed += 1;
                            }
                        } else if attrs & win::ATTR_DIRECTORY != 0 && it.keep.is_some() {
                            let dir = it.path.clone();
                            let mut kept = false;
                            let mut all_ok = true;
                            for e in win::find_files(&format!("{dir}\\*"), false) {
                                if e.name == "." || e.name == ".." {
                                    continue;
                                }
                                if util::in_keep(&e.name, it.keep) {
                                    kept = true;
                                    continue;
                                }
                                let child = format!("{dir}\\{}", e.name);
                                let (bytes, files) = if e.is_dir() && !e.is_reparse() {
                                    let w = dir_walk(&child);
                                    (w.bytes, w.files)
                                } else {
                                    (e.size, 1)
                                };
                                let mut copied_now = 0u64;
                                let ok = s.store_path_with_progress(&child, &mut |n| {
                                    copied_now += n;
                                    emit_detail(
                                        detail,
                                        done,
                                        total,
                                        &label,
                                        moved_files,
                                        moved_bytes + copied_now.min(bytes.max(copied_now)),
                                        item_bytes_total,
                                    );
                                });
                                if ok {
                                    moved_bytes += if copied_now > 0 { copied_now } else { bytes };
                                    moved_files += files;
                                    emit_detail(
                                        detail,
                                        done,
                                        total,
                                        &label,
                                        moved_files,
                                        moved_bytes,
                                        item_bytes_total,
                                    );
                                } else {
                                    logger.log(&format!("  move failed: {child}"));
                                    stats.failed += 1;
                                    all_ok = false;
                                }
                            }
                            if !kept
                                && win::path_attrs(&dir).is_some()
                                && !win::remove_dir_raw(&dir)
                            {
                                logger.log("  folder remove failed");
                                stats.failed += 1;
                                all_ok = false;
                            }
                            succeeded = all_ok;
                        } else if attrs & win::ATTR_DIRECTORY != 0 {
                            let walk = dir_walk(&it.path);
                            let (bytes, files) = if it.size > 0 || it.files > 0 {
                                (it.size.max(walk.bytes), it.files.max(walk.files))
                            } else {
                                (walk.bytes, walk.files)
                            };
                            let mut copied_now = 0u64;
                            let ok = s.store_path_with_progress(&it.path, &mut |n| {
                                copied_now += n;
                                emit_detail(
                                    detail,
                                    done,
                                    total,
                                    &label,
                                    moved_files,
                                    moved_bytes + copied_now.min(bytes.max(copied_now)),
                                    item_bytes_total,
                                );
                            });
                            if ok {
                                moved_bytes += if copied_now > 0 { copied_now } else { bytes };
                                moved_files += files;
                                succeeded = true;
                            } else {
                                logger.log("  move failed");
                                stats.failed += 1;
                            }
                        } else {
                            let bytes = it
                                .size
                                .max(win::path_attrs_size(&it.path).map(|(_, s)| s).unwrap_or(0));
                            let mut copied_now = 0u64;
                            let ok = s.store_path_with_progress(&it.path, &mut |n| {
                                copied_now += n;
                                emit_detail(
                                    detail,
                                    done,
                                    total,
                                    &label,
                                    moved_files,
                                    moved_bytes + copied_now.min(bytes.max(copied_now)),
                                    item_bytes_total,
                                );
                            });
                            if ok {
                                moved_bytes += if copied_now > 0 { copied_now } else { bytes };
                                moved_files += 1;
                                succeeded = true;
                            } else {
                                logger.log("  move failed");
                                stats.failed += 1;
                            }
                        }
                    } else {
                        logger.log("  quarantine unavailable");
                        stats.failed += 1;
                    }
                }
            }
        }

        let failed_delta = stats.failed - failed_before;
        let pending_delta = stats.pending - pending_before;
        let status = if refused {
            ItemStatus::Refused
        } else if failed_delta > 0 {
            ItemStatus::Failed
        } else if pending_delta > 0 {
            ItemStatus::PendingReboot
        } else if succeeded || (attempted && moved_bytes > 0) {
            ItemStatus::Removed
        } else {
            ItemStatus::Skipped
        };
        if status == ItemStatus::Removed {
            outcome.removed_items += 1;
            outcome.removed_bytes += moved_bytes;
        }
        outcome.records.push(CleanRecord {
            label: label.clone(),
            path: it.path.clone(),
            kind: kind_name(it.kind),
            size: moved_bytes,
            files: moved_files,
            status,
            backup: None,
        });
        done += 1;
        // The item is complete: pass `item_bytes = 0` so callers do not count a
        // sub-item fraction for an already-completed item.
        emit_detail(detail, done, total, &label, moved_files, moved_bytes, 0);
        progress(done, total);
    }

    if outcome.cancelled || is_cancelled() {
        outcome.cancelled = true;
        logger.log("=== cancelled ===");
    }

    if let Some(s) = session.take()
        && let Some(dir) = s.finish()
    {
        logger.log(&format!("backup: {dir}"));
        outcome.quarantine_dir = Some(dir);
    }
    if let Some(dir) = outcome.quarantine_dir.as_ref() {
        for rec in &mut outcome.records {
            if rec.status == ItemStatus::Removed && rec.kind != "store_package" {
                rec.backup = Some(dir.clone());
            }
        }
    }

    logger.log(&format!(
        "=== done: failed {}, pending reboot {} ===",
        stats.failed, stats.pending
    ));
    logger.close();
    outcome.stats = stats;
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{Item, Kind, Label};
    use crate::profile::Profile;
    use crate::testutil::{self, RegGuard, TempDir};
    use crate::win::{self, Root};
    use std::fs;

    fn item(kind: Kind, path: &str) -> Item {
        Item {
            kind,
            level: 1,
            danger: false,
            found: true,
            checked: true,
            excluded: false,
            label: Label::Text(sid::LOGS),
            keep: None,
            path: path.to_string(),
            size: 0,
            files: 0,
            root: Root::Hkcu,
            run_value: None,
            profile: None,
        }
    }

    fn current_profile() -> Profile {
        Profile {
            dir: win::expand_env("%USERPROFILE%"),
            local: win::expand_env("%LOCALAPPDATA%"),
            roam: win::expand_env("%APPDATA%"),
            temp: win::expand_env("%TEMP%"),
            name: "test".into(),
            sid: String::new(),
            rpre: String::new(),
            cpre: String::new(),
            root: Root::Hkcu,
            cur: true,
        }
    }

    fn run_clean(
        items: &[Item],
        profiles: &[Profile],
        exe_dir: &str,
        all: bool,
    ) -> (DeleteStats, Vec<String>) {
        let q = TempDir::new("clean_q");
        let opts = CleanOptions {
            all,
            quarantine_root: Some(std::path::PathBuf::from(q.str())),
            ..CleanOptions::default()
        };
        let mut statuses = Vec::new();
        let mut cb = |line: &str| statuses.push(line.to_string());
        let outcome = clean_with_options(
            items,
            profiles,
            exe_dir,
            &opts,
            &mut cb,
            &mut |_, _| {},
            &mut |_| {},
        );
        (outcome.stats, statuses)
    }

    #[test]
    fn clean_progress_reports_each_selected_item() {
        let root = TempDir::new("clean_progress");
        let roblox = root.join("Roblox");
        let rstr = roblox.to_string_lossy().into_owned();
        testutil::write_file(&roblox.join("logs").join("a.log"), 10);
        testutil::write_file(&roblox.join("Downloads").join("b.bin"), 20);
        testutil::write_file(&roblox.join("rbx-storage").join("c.bin"), 30);
        let mut unchecked = item(Kind::Path, &format!("{rstr}\\Unchecked"));
        unchecked.checked = false;
        let missing = item(Kind::Path, &format!("{rstr}\\already-gone"));
        let items = vec![
            item(Kind::Path, &format!("{rstr}\\logs")),
            item(Kind::Path, &format!("{rstr}\\Downloads")),
            item(Kind::Path, &format!("{rstr}\\rbx-storage")),
            unchecked,
            missing,
        ];

        let exe = TempDir::new("clean_progress_exe");
        let q = TempDir::new("clean_progress_q");
        let opts = CleanOptions {
            quarantine_root: Some(std::path::PathBuf::from(q.str())),
            ..CleanOptions::default()
        };
        let mut progress = Vec::new();
        let outcome = clean_with_options(
            &items,
            &[],
            &exe.str(),
            &opts,
            &mut |_| {},
            &mut |done, total| progress.push((done, total)),
            &mut |_| {},
        );
        let stats = outcome.stats;

        assert_eq!(stats.failed, 0);
        assert_eq!(progress, vec![(0, 4), (1, 4), (2, 4), (3, 4), (4, 4)]);
        assert_eq!(outcome.removed_items, 3);
        assert_eq!(outcome.removed_bytes, 60);
        assert!(outcome.quarantine_dir.is_some());
        assert_eq!(outcome.records.len(), 4);
        assert_eq!(outcome.records[0].status, ItemStatus::Removed);
        assert_eq!(outcome.records[0].size, 10);
        assert_eq!(outcome.records[0].files, 1);
        assert_eq!(outcome.records[1].size, 20);
        assert_eq!(outcome.records[2].size, 30);
        assert_eq!(outcome.records[3].status, ItemStatus::Skipped);
        assert!(!roblox.join("logs").exists());
        assert!(!roblox.join("Downloads").exists());
        assert!(!roblox.join("rbx-storage").exists());
    }

    #[test]
    fn cleans_selected_paths_and_glob_and_writes_log() {
        let root = TempDir::new("clean_paths");
        let roblox = root.join("Roblox");
        let rstr = roblox.to_string_lossy().into_owned();
        testutil::write_file(&roblox.join("logs").join("sub").join("a.log"), 100);
        testutil::write_file(&roblox.join("OTAPatchBackups").join("patch.bin"), 200);
        testutil::write_file(&roblox.join("RobloxPlayerInstaller").join("setup.bin"), 300);
        testutil::write_file(&roblox.join("rbx-storage-sc").join("sc.bin"), 400);
        testutil::write_file(&roblox.join("tmp-capture-storage").join("cap.bin"), 500);
        testutil::write_file(&roblox.join("GlobalBasicSettings_13.xml"), 60);
        testutil::write_file(&roblox.join("Other.keep"), 70);
        testutil::write_file(&roblox.join("ClientSettings").join("keep.xml"), 80);
        testutil::write_file(&roblox.join("Unchecked").join("keep.bin"), 90);
        testutil::write_file(&roblox.join("NotFound").join("keep.bin"), 100);

        let mut items = vec![
            item(Kind::Path, &format!("{rstr}\\logs")),
            item(Kind::Path, &format!("{rstr}\\OTAPatchBackups")),
            item(Kind::Path, &format!("{rstr}\\RobloxPlayerInstaller")),
            item(Kind::Path, &format!("{rstr}\\rbx-storage-sc")),
            item(Kind::Path, &format!("{rstr}\\tmp-capture-storage")),
            item(Kind::Glob, &format!("{rstr}\\GlobalBasicSettings_*.xml")),
            item(Kind::Path, &format!("{rstr}\\ClientSettings")),
            item(Kind::Path, &format!("{rstr}\\Unchecked")),
            item(Kind::Path, &format!("{rstr}\\NotFound")),
        ];
        items[6].checked = false;
        items[7].checked = false;
        items[8].found = false;

        let exe = TempDir::new("clean_paths_exe");
        let (stats, statuses) = run_clean(&items, &[], &exe.str(), false);

        assert_eq!(stats.failed, 0);
        assert_eq!(stats.pending, 0);
        for gone in [
            "logs",
            "OTAPatchBackups",
            "RobloxPlayerInstaller",
            "rbx-storage-sc",
            "tmp-capture-storage",
            "GlobalBasicSettings_13.xml",
        ] {
            assert!(!roblox.join(gone).exists(), "{gone} should be removed");
        }
        assert!(roblox.join("Other.keep").exists());
        assert!(roblox.join("ClientSettings").join("keep.xml").exists());
        assert!(roblox.join("Unchecked").join("keep.bin").exists());
        assert!(roblox.join("NotFound").join("keep.bin").exists());
        assert!(roblox.exists());

        assert_eq!(statuses[0], i18n::t(0, sid::CLOSING));
        assert_eq!(statuses.len(), 1 + 6);
        let log = fs::read_to_string(exe.join("rbxclean.log")).unwrap();
        assert!(log.contains("=== cleanup ==="));
        assert!(log.contains("=== done: failed 0, pending reboot 0 ==="));
        for path in [
            format!("{rstr}\\logs"),
            format!("{rstr}\\OTAPatchBackups"),
            format!("{rstr}\\RobloxPlayerInstaller"),
            format!("{rstr}\\rbx-storage-sc"),
            format!("{rstr}\\tmp-capture-storage"),
            format!("{rstr}\\GlobalBasicSettings_*.xml"),
        ] {
            assert!(log.contains(&path), "log should mention {path}");
        }
        assert!(!log.contains("ClientSettings"));
        assert!(!log.contains("Unchecked"));
        assert!(!log.contains("NotFound"));
    }

    #[test]
    fn root_cleanup_keeps_plugins_and_autosaves() {
        let root = TempDir::new("clean_root");
        let roblox = root.join("Roblox");
        testutil::write_file(&roblox.join("plugins").join("keep.lua"), 10);
        testutil::write_file(&roblox.join("Autosaves").join("keep.rbxl"), 20);
        testutil::write_file(&roblox.join("logs").join("old.log"), 30);
        testutil::write_file(
            &roblox
                .join("Versions")
                .join("version-1")
                .join("RobloxPlayerBeta.exe"),
            40,
        );
        testutil::write_file(&roblox.join("rbx-storage").join("cache.bin"), 50);

        let mut it = item(Kind::Path, &roblox.to_string_lossy());
        it.keep = Some("Plugins|Autosaves");
        it.level = 3;

        let exe = TempDir::new("clean_root_exe");
        let (stats, _) = run_clean(&[it], &[], &exe.str(), false);

        assert_eq!(stats.failed, 0);
        assert!(roblox.join("plugins").join("keep.lua").exists());
        assert!(roblox.join("Autosaves").join("keep.rbxl").exists());
        assert!(!roblox.join("logs").exists());
        assert!(!roblox.join("Versions").exists());
        assert!(!roblox.join("rbx-storage").exists());
        assert!(roblox.exists());
    }

    fn make_version(root: &std::path::Path, name: &str, exe: &str, size: usize) {
        let dir = root.join("Versions").join(name);
        fs::create_dir_all(&dir).unwrap();
        testutil::write_file(&dir.join(exe), size);
    }

    #[test]
    fn old_versions_item_removes_only_old_client_and_studio_versions() {
        let root = TempDir::new("clean_oldver");
        let roblox = root.join("Roblox");
        let vdir = roblox.join("Versions");
        make_version(&roblox, "version-old-player", "RobloxPlayerBeta.exe", 100);
        make_version(&roblox, "version-old-studio", "RobloxStudioBeta.exe", 110);
        std::thread::sleep(std::time::Duration::from_millis(30));
        make_version(&roblox, "version-new-player", "RobloxPlayerBeta.exe", 200);
        make_version(&roblox, "version-new-studio", "RobloxStudioBeta.exe", 210);
        std::thread::sleep(std::time::Duration::from_millis(30));
        let incomplete = vdir.join("version-incomplete");
        fs::create_dir_all(&incomplete).unwrap();
        testutil::write_file(&incomplete.join("data.bin"), 50);

        let mut it = item(Kind::OldVer, &vdir.to_string_lossy());
        it.keep = None;
        let exe = TempDir::new("clean_oldver_exe");
        let (stats, _) = run_clean(&[it], &[], &exe.str(), false);

        assert_eq!(stats.failed, 0);
        assert!(!vdir.join("version-old-player").exists());
        assert!(!vdir.join("version-old-studio").exists());
        assert!(vdir.join("version-new-player").exists());
        assert!(vdir.join("version-new-studio").exists());
        assert!(incomplete.exists());
    }

    #[test]
    fn registry_cleanup_deletes_trees_and_run_values() {
        let id = testutil::unique_id();
        let base = format!("Software\\rbxclean_test_reg_{}", id);
        let guard = RegGuard::new(Root::Hkcu, &base);
        guard.set_sz("", "Top", "top");
        guard.set_sz("Sub", "Value", "data");
        guard.set_sz("Sub\\Nested", "NestedValue", "nested");
        guard.set_sz("Run", "RbxcleanTestKeep", "unchanged");
        let remove_name = format!("RbxcleanTestRemove{id}");
        guard.set_sz("Run", &remove_name, "removed");

        let sub_item = item(Kind::Reg, &format!("{base}\\Sub"));
        let mut run_item = item(Kind::Run, &format!("{base}\\Run"));
        run_item.run_value = Some(remove_name.clone());
        let missing_item = item(Kind::Reg, &format!("{base}\\Missing"));

        let exe = TempDir::new("clean_reg_exe");
        let (stats, _) = run_clean(&[sub_item, run_item, missing_item], &[], &exe.str(), false);

        assert_eq!(stats.failed, 1); // only the missing key fails
        assert!(guard.key_exists(""));
        assert!(!guard.key_exists("Sub"));
        assert!(guard.value_exists("Run", "RbxcleanTestKeep"));
        assert!(!guard.value_exists("Run", &remove_name));
    }

    #[test]
    fn run_cleanup_reports_missing_key_as_failure() {
        let id = testutil::unique_id();
        let base = format!("Software\\rbxclean_test_missing_run_{}", id);
        let guard = RegGuard::new(Root::Hkcu, &base);
        let mut it = item(Kind::Run, &format!("{base}\\NoRun"));
        it.run_value = Some("x".into());
        let exe = TempDir::new("clean_missing_run_exe");
        let (stats, _) = run_clean(&[it], &[], &exe.str(), false);
        assert_eq!(stats.failed, 1);
        assert!(!guard.key_exists(""));
    }

    #[test]
    fn store_command_handles_current_and_all_profiles() {
        let pfn = "ROBLOXCORPORATION.ROBLOX_55nm5eh3cm0pr";
        let sid = "S-1-5-21-1-2-3-1001";

        let current = store_remove_command(pfn, sid, false);
        assert!(current.contains("Get-AppxPackage | Where-Object"));
        assert!(!current.contains("-AllUsers"));
        assert!(!current.contains("-User "));
        assert!(current.contains(&format!("PackageFamilyName -eq '{pfn}'")));
        assert!(current.contains("| Remove-AppxPackage\""));

        let all = store_remove_command(pfn, sid, true);
        assert!(all.contains("Get-AppxPackage -AllUsers | Where-Object"));
        assert!(all.contains(&format!(
            "Remove-AppxPackage -Package $_.PackageFullName -User '{sid}'"
        )));

        // With all-profile mode but no SID, fall back to the current-user command.
        assert_eq!(
            store_remove_command(pfn, "", true),
            store_remove_command(pfn, "", false)
        );
    }

    #[test]
    fn store_cleanup_removes_leftover_package_folder() {
        let root = TempDir::new("clean_store");
        let pkg = root
            .join("Roblox")
            .join("Packages")
            .join("ROBLOXCORPORATION.ROBLOX_test");
        testutil::write_file(&pkg.join("data.bin"), 10);
        let pstr = pkg.to_string_lossy().into_owned();
        assert!(util::safe_path(&pstr));

        let it = item(Kind::Store, &pstr);
        let exe = TempDir::new("clean_store_exe");
        let (stats, _) = run_clean(&[it], &[], &exe.str(), false);

        assert_eq!(stats.failed, 0);
        assert!(!pkg.exists());
    }

    #[test]
    fn cleanup_refuses_paths_without_a_roblox_like_tail() {
        let root = TempDir::new("clean_safe");
        let other = root.join("Other").join("sub");
        testutil::write_file(&other.join("file.txt"), 10);
        let glob_dir = root.join("OtherGlob");
        testutil::write_file(&glob_dir.join("a.tmp"), 10);

        let items = vec![
            item(Kind::Path, &other.to_string_lossy()),
            item(
                Kind::Glob,
                &format!("{}\\*.tmp", glob_dir.to_string_lossy()),
            ),
        ];
        let exe = TempDir::new("clean_safe_exe");
        let (stats, _) = run_clean(&items, &[], &exe.str(), false);

        assert_eq!(stats.failed, 0);
        assert!(other.join("file.txt").exists());
        assert!(glob_dir.join("a.tmp").exists());
        let log = fs::read_to_string(exe.join("rbxclean.log")).unwrap();
        assert_eq!(
            log.matches("refused: path failed the safety check").count(),
            2
        );
    }

    #[test]
    fn startup_cleanup_drops_startup_approved_flags() {
        const KEY: &str =
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder";
        let existed = win::reg_key_exists(Root::Hkcu, KEY);
        struct KeyGuard {
            created: bool,
        }
        impl Drop for KeyGuard {
            fn drop(&mut self) {
                if self.created {
                    let _ = win::reg_delete_tree(Root::Hkcu, KEY);
                }
            }
        }
        let _key_guard = KeyGuard { created: !existed };

        let id = testutil::unique_id();
        let matching = format!("Roblox rbxclean test {id}.lnk");
        let other = format!("Other rbxclean test {id}.lnk");

        struct ValueGuard(String);
        impl Drop for ValueGuard {
            fn drop(&mut self) {
                let _ = testutil::reg_delete_value(Root::Hkcu, KEY, &self.0);
            }
        }
        let _g1 = ValueGuard(matching.clone());
        let _g2 = ValueGuard(other.clone());
        testutil::reg_set_sz(Root::Hkcu, KEY, &matching, "test");
        testutil::reg_set_sz(Root::Hkcu, KEY, &other, "test");
        assert!(testutil::reg_value_exists(Root::Hkcu, KEY, &matching));
        assert!(testutil::reg_value_exists(Root::Hkcu, KEY, &other));

        let root = TempDir::new("clean_startup");
        let startup = root.join("Roblox").join("Startup");
        fs::create_dir_all(&startup).unwrap();
        let mut it = item(
            Kind::Glob,
            &format!("{}\\Roblox*.lnk", startup.to_string_lossy()),
        );
        it.profile = Some(0);
        let profiles = vec![current_profile()];
        let exe = TempDir::new("clean_startup_exe");
        let (stats, _) = run_clean(&[it], &profiles, &exe.str(), false);

        assert_eq!(stats.failed, 0);
        assert!(!testutil::reg_value_exists(Root::Hkcu, KEY, &matching));
        assert!(testutil::reg_value_exists(Root::Hkcu, KEY, &other));
    }

    #[test]
    fn cleanup_removes_read_only_files() {
        let root = TempDir::new("clean_readonly");
        let roblox = root.join("Roblox");
        let logs = roblox.join("logs");
        let file = logs.join("readonly.log");
        testutil::write_file(&file, 10);
        let mut perms = fs::metadata(&file).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&file, perms).unwrap();

        let it = item(Kind::Path, &logs.to_string_lossy());
        let exe = TempDir::new("clean_readonly_exe");
        let (stats, _) = run_clean(&[it], &[], &exe.str(), false);

        assert_eq!(stats.failed, 0);
        assert!(!logs.exists());
    }

    #[test]
    fn cleanup_removes_junction_itself_not_its_target() {
        let root = TempDir::new("clean_junction");
        let target = root.join("target");
        testutil::write_file(&target.join("precious.txt"), 123);
        let roblox = root.join("Roblox");
        fs::create_dir_all(&roblox).unwrap();
        let link = roblox.join("link");
        let out = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&target)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "mklink /J failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );

        let it = item(Kind::Path, &link.to_string_lossy());
        let exe = TempDir::new("clean_junction_exe");
        let (stats, _) = run_clean(&[it], &[], &exe.str(), false);

        assert_eq!(stats.failed, 0);
        assert!(!link.exists());
        assert!(target.join("precious.txt").exists());
    }
}
