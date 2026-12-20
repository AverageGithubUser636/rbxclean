//! The cleanup worker: deletes the selected items and writes the log.

use crate::fsops::{self, DeleteStats};
use crate::i18n::{self, Arg};
use crate::items::{Item, Kind};
use crate::lang_table::sid;
use crate::log::Logger;
use crate::proc;
use crate::profile::{self, Profile};
use crate::util;
use crate::win::{self, RegKey, Root};
use windows::Win32::System::Registry::{KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SAM_FLAGS};

/// Removes StartupApproved flags ("enabled/disabled in Task Manager") of deleted Startup shortcuts.
fn drop_approved(it: &Item, profiles: &[Profile]) {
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
            let _ = win::reg_delete_value(k.raw(), &v.name);
        }
    }
}

fn clean_run(it: &Item, logger: &mut Logger, stats: &mut DeleteStats) {
    let rv = it.run_value.as_deref().unwrap_or("");
    let Some(k) = RegKey::open(it.root, &it.path, KEY_SET_VALUE) else {
        logger.log("  access denied (administrator rights required)");
        stats.failed += 1;
        return;
    };
    if !win::reg_delete_value(k.raw(), rv) {
        logger.log("  value delete failed");
        stats.failed += 1;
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
        for sa in [
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
        ] {
            let q = format!("{pre}{sa}");
            if let Some(k2) = RegKey::open(it.root, &q, KEY_SET_VALUE) {
                let _ = win::reg_delete_value(k2.raw(), rv);
            }
        }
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
    let cmd = if all && !sid_of.is_empty() {
        format!(
            "powershell.exe -NoProfile -ExecutionPolicy Bypass -Command \"Get-AppxPackage -AllUsers | Where-Object {{ $_.PackageFamilyName -eq '{pfn}' }} | ForEach-Object {{ Remove-AppxPackage -Package $_.PackageFullName -User '{sid_of}' }}\""
        )
    } else {
        format!(
            "powershell.exe -NoProfile -ExecutionPolicy Bypass -Command \"Get-AppxPackage | Where-Object {{ $_.PackageFamilyName -eq '{pfn}' }} | Remove-AppxPackage\""
        )
    };
    win::create_process_wait(&cmd, 180_000);
    if win::path_attrs(&it.path).is_some() {
        fsops::del_tree(&it.path, None, false, stats);
    }
}

/// Deletes all found & checked items of `items`. `status` receives progress lines for the UI.
pub fn clean_all(
    items: &[Item],
    profiles: &[Profile],
    lang: usize,
    all: bool,
    exe_dir: &str,
    status: &mut dyn FnMut(&str),
) -> DeleteStats {
    let mut logger = Logger::new();
    logger.open(exe_dir);
    logger.log("=== cleanup ===");
    let mut stats = DeleteStats::default();

    status(i18n::t(lang, sid::CLOSING));
    proc::close_roblox();

    for it in items {
        if !it.found || !it.checked {
            continue;
        }
        let line = i18n::tf(lang, sid::DELETING, &[Arg::S(&it.label(lang))]);
        status(&line);
        logger.log(&it.path);
        match it.kind {
            Kind::Reg => {
                if !win::reg_delete_tree(it.root, &it.path) {
                    logger.log("  key delete failed");
                    stats.failed += 1;
                }
            }
            Kind::Run => clean_run(it, &mut logger, &mut stats),
            Kind::Store => clean_store(it, profiles, all, &mut stats),
            Kind::OldVer => {
                if util::safe_path(&it.path) {
                    fsops::old_versions(&it.path, true, &mut stats);
                } else {
                    logger.log("  refused: path failed the safety check");
                }
            }
            Kind::Glob => {
                if util::safe_path(&it.path) {
                    fsops::del_glob(&it.path, &mut stats);
                    if util::contains_ignore_ascii_case(&it.path, "\\Startup\\") {
                        drop_approved(it, profiles);
                    }
                } else {
                    logger.log("  refused: path failed the safety check");
                }
            }
            Kind::Path => {
                let Some(attrs) = win::path_attrs(&it.path) else {
                    continue;
                };
                if !util::safe_path(&it.path) {
                    logger.log("  refused: path failed the safety check");
                    continue;
                }
                if attrs & win::ATTR_REPARSE_POINT != 0 {
                    if attrs & win::ATTR_DIRECTORY != 0 {
                        let _ = win::remove_dir_raw(&it.path);
                    } else {
                        fsops::del_file(&it.path, &mut stats);
                    }
                } else if attrs & win::ATTR_DIRECTORY != 0 {
                    fsops::del_tree(&it.path, it.keep, true, &mut stats);
                } else {
                    fsops::del_file(&it.path, &mut stats);
                }
            }
        }
    }
    logger.log(&format!(
        "=== done: failed {}, pending reboot {} ===",
        stats.failed, stats.pending
    ));
    logger.close();
    stats
}
