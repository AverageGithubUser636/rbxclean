//! Target scanning (existence + size) and overlap detection.

use crate::fsops;
use crate::items::{Item, Kind};
use crate::util;
use crate::win::{self, RegKey};
use windows::Win32::System::Registry::{KEY_QUERY_VALUE, KEY_READ};

/// Detailed scan event: item-level progress plus live file/byte counts of the current item.
#[derive(Clone, Debug)]
pub struct ScanUpdate {
    pub done_items: usize,
    pub total_items: usize,
    pub label: String,
    pub files: u64,
    pub bytes: u64,
    pub item_done: bool,
}

fn scan_one(
    it: &mut Item,
    lang: usize,
    done_before: usize,
    total_items: usize,
    progress: &mut dyn FnMut(ScanUpdate),
) {
    it.found = false;
    it.size = 0;
    it.files = 0;
    it.checked = false;
    it.excluded = false;
    let label = it.label(lang);
    match it.kind {
        Kind::Reg => {
            it.found = RegKey::open(it.root, &it.path, KEY_READ).is_some();
        }
        Kind::OldVer => {
            if win::path_attrs(&it.path).is_some() {
                let mut size = 0u64;
                let mut files = 0u64;
                for dir in fsops::old_version_dirs(&it.path) {
                    let walked = fsops::dir_size_detailed(&dir, None, false, &mut |f, b| {
                        progress(ScanUpdate {
                            done_items: done_before,
                            total_items,
                            label: label.clone(),
                            files: files + f,
                            bytes: size + b,
                            item_done: false,
                        });
                    });
                    size += walked.bytes;
                    files += walked.files;
                }
                it.size = size;
                it.files = files;
                it.found = size > 0;
            }
        }
        Kind::Run => {
            if let Some(k) = RegKey::open(it.root, &it.path, KEY_QUERY_VALUE) {
                let name = it.run_value.as_deref().unwrap_or("");
                it.found = win::reg_value_exists(k.raw(), name);
            }
        }
        Kind::Glob => {
            for e in win::find_files(&it.path, false) {
                if e.is_dir() {
                    continue;
                }
                it.found = true;
                it.files += 1;
                it.size += e.size;
            }
        }
        Kind::Path | Kind::Store => {
            if let Some((attrs, size)) = win::path_attrs_size(&it.path) {
                it.found = true;
                if attrs & win::ATTR_REPARSE_POINT != 0 {
                    it.size = 0;
                } else if attrs & win::ATTR_DIRECTORY != 0 {
                    let walked = fsops::dir_size_detailed(&it.path, it.keep, true, &mut |f, b| {
                        progress(ScanUpdate {
                            done_items: done_before,
                            total_items,
                            label: label.clone(),
                            files: f,
                            bytes: b,
                            item_done: false,
                        });
                    });
                    it.size = walked.bytes;
                    it.files = walked.files;
                } else {
                    it.size = size;
                    it.files = 1;
                }
            }
        }
    }
}

pub fn scan_items(items: &mut [Item]) {
    scan_items_with_progress(items, &mut |_, _| {});
}

/// Scans every item and reports the current item and its live file/byte counts.
pub fn scan_items_detailed(items: &mut [Item], lang: usize, progress: &mut dyn FnMut(ScanUpdate)) {
    let total = items.len();
    for (i, it) in items.iter_mut().enumerate() {
        scan_one(it, lang, i, total, progress);
        progress(ScanUpdate {
            done_items: i + 1,
            total_items: total,
            label: it.label(lang),
            files: it.files,
            bytes: it.size,
            item_done: true,
        });
    }
}

/// Scans every item and reports `(done, total)` after each item.
pub fn scan_items_with_progress(items: &mut [Item], progress: &mut dyn FnMut(usize, usize)) {
    scan_items_detailed(items, 0, &mut |u| {
        if u.item_done {
            progress(u.done_items, u.total_items);
        }
    });
}

/// True if item `i` is already inside another checked, found directory item
/// (so its size must not be counted twice).
pub fn covered(items: &[Item], i: usize) -> bool {
    let a = &items[i];
    if matches!(a.kind, Kind::Reg | Kind::Store | Kind::Run) {
        return false;
    }
    for (j, b) in items.iter().enumerate() {
        if j == i || !b.checked || !b.found || b.kind != Kind::Path {
            continue;
        }
        if a.path.len() <= b.path.len() || !a.path.is_char_boundary(b.path.len()) {
            continue;
        }
        if !a.path[..b.path.len()].eq_ignore_ascii_case(&b.path) {
            continue;
        }
        if a.path.as_bytes()[b.path.len()] != b'\\' {
            continue;
        }
        let rest = &a.path[b.path.len() + 1..];
        let comp = rest.split('\\').next().unwrap_or("");
        if !util::in_keep(comp, b.keep) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{Item, Kind, Label};
    use crate::win::Root;

    fn item(kind: Kind, path: &str, keep: Option<&'static str>) -> Item {
        Item {
            kind,
            level: 3,
            danger: false,
            found: true,
            checked: true,
            excluded: false,
            label: Label::Text(0),
            keep,
            path: path.into(),
            size: 10,
            files: 0,
            root: Root::Hkcu,
            run_value: None,
            profile: Some(0),
        }
    }

    fn plain(kind: Kind, path: &str) -> Item {
        item(kind, path, None)
    }

    #[test]
    fn child_of_checked_path_is_covered_unless_kept() {
        let root = item(
            Kind::Path,
            r"C:\Users\bob\AppData\Local\Roblox",
            Some("Plugins|Autosaves"),
        );
        let child = item(Kind::Path, r"C:\Users\bob\AppData\Local\Roblox\logs", None);
        let kept = item(
            Kind::Path,
            r"C:\Users\bob\AppData\Local\Roblox\Plugins",
            None,
        );
        let nested_kept = item(
            Kind::Path,
            r"C:\Users\bob\AppData\Local\Roblox\Plugins\x",
            None,
        );
        let same_prefix = item(Kind::Path, r"C:\Users\bob\AppData\Local\Roblox2\logs", None);
        let items = vec![root, child, kept, nested_kept, same_prefix];
        assert!(covered(&items, 1));
        assert!(!covered(&items, 2)); // kept top-level child of the directory
        assert!(covered(&items, 3)); // inside the kept child, but its component is "Plugins"
        assert!(!covered(&items, 4)); // different directory name
        assert!(!covered(&items, 0));
    }

    #[test]
    fn registry_items_are_never_covered() {
        let root = item(Kind::Path, r"C:\Users\bob\AppData\Local\Roblox", None);
        let reg = item(Kind::Reg, r"C:\Users\bob\AppData\Local\Roblox\x", None);
        let items = vec![root, reg];
        assert!(!covered(&items, 1));
    }

    #[test]
    fn scan_detects_paths_globs_old_versions_and_registry() {
        use crate::testutil::{self, RegGuard, TempDir};

        let root = TempDir::new("scan");
        let roblox = root.join("Roblox");
        testutil::write_file(&roblox.join("logs").join("direct.log"), 50);
        testutil::write_file(&roblox.join("logs").join("sub").join("nested.log"), 70);
        testutil::write_file(&roblox.join("Plugins").join("keep.lua"), 200);
        testutil::write_file(&roblox.join("rbx-storage-sc").join("cache.dat"), 30);
        testutil::write_file(&roblox.join("OTAPatchBackups").join("p.bin"), 40);
        testutil::write_file(&roblox.join("GlobalBasicSettings_13.xml"), 11);
        testutil::write_file(&roblox.join("GlobalBasicSettings_14.xml"), 22);
        testutil::write_file(&roblox.join("Other.xml"), 33);
        std::fs::create_dir_all(roblox.join("GlobalBasicSettings_dir.xml")).unwrap();
        testutil::write_file(
            &roblox
                .join("Versions")
                .join("version-old")
                .join("RobloxPlayerBeta.exe"),
            100,
        );
        std::thread::sleep(std::time::Duration::from_millis(30));
        testutil::write_file(
            &roblox
                .join("Versions")
                .join("version-new")
                .join("RobloxPlayerBeta.exe"),
            200,
        );

        let rstr = roblox.to_string_lossy().into_owned();
        let mut logs = plain(Kind::Path, &format!("{rstr}\\logs"));
        logs.found = false;
        logs.checked = true;
        scan_items(std::slice::from_mut(&mut logs));
        assert!(logs.found);
        assert!(!logs.checked);
        assert_eq!(logs.size, 120);

        let mut file = plain(Kind::Path, &format!("{rstr}\\Other.xml"));
        file.found = false;
        scan_items(std::slice::from_mut(&mut file));
        assert!(file.found);
        assert_eq!(file.size, 33);

        let mut kept = plain(Kind::Path, &rstr);
        kept.keep = Some("Plugins");
        kept.found = false;
        scan_items(std::slice::from_mut(&mut kept));
        assert!(kept.found);
        // Everything under the Roblox dir except Plugins: logs 120 + cache 30 + backup 40
        // + glob files 33 + other file 33 + version exes 300.
        assert_eq!(kept.size, 556);

        let mut glob = plain(Kind::Glob, &format!("{rstr}\\GlobalBasicSettings_*.xml"));
        glob.found = false;
        scan_items(std::slice::from_mut(&mut glob));
        assert!(glob.found);
        assert_eq!(glob.size, 33);

        let mut oldver = plain(Kind::OldVer, &format!("{rstr}\\Versions"));
        oldver.found = false;
        scan_items(std::slice::from_mut(&mut oldver));
        assert!(oldver.found);
        assert_eq!(oldver.size, 100);

        let mut missing = plain(Kind::Path, &root.join("DoesNotExist").to_string_lossy());
        missing.found = false;
        missing.checked = true;
        missing.size = 999;
        scan_items(std::slice::from_mut(&mut missing));
        assert!(!missing.found);
        assert!(!missing.checked);
        assert_eq!(missing.size, 0);

        let id = testutil::unique_id();
        let base = format!("Software\\rbxclean_test_scan_{}", id);
        let guard = RegGuard::new(Root::Hkcu, &base);
        guard.create_sub("Key");
        guard.set_sz(
            "Run",
            "RobloxTest",
            r"C:\Users\bob\Roblox\RobloxPlayerBeta.exe",
        );

        let mut reg = plain(Kind::Reg, &format!("{base}\\Key"));
        reg.found = false;
        scan_items(std::slice::from_mut(&mut reg));
        assert!(reg.found);

        let mut reg_missing = plain(Kind::Reg, &format!("{base}\\Missing"));
        reg_missing.found = true;
        scan_items(std::slice::from_mut(&mut reg_missing));
        assert!(!reg_missing.found);

        let mut run = plain(Kind::Run, &format!("{base}\\Run"));
        run.found = false;
        run.run_value = Some("RobloxTest".into());
        scan_items(std::slice::from_mut(&mut run));
        assert!(run.found);

        let mut run_missing = plain(Kind::Run, &format!("{base}\\Run"));
        run_missing.found = true;
        run_missing.run_value = Some("Missing".into());
        scan_items(std::slice::from_mut(&mut run_missing));
        assert!(!run_missing.found);
    }

    #[test]
    fn scan_progress_reports_every_item_and_completion() {
        let mut items = vec![
            plain(Kind::Path, r"C:\rbxclean_progress_missing_a"),
            plain(Kind::Glob, r"C:\rbxclean_progress_missing_*.tmp"),
            plain(Kind::Reg, r"Software\rbxclean_progress_missing_b"),
        ];
        let mut events = Vec::new();
        scan_items_with_progress(&mut items, &mut |done, total| events.push((done, total)));
        assert_eq!(events, vec![(1, 3), (2, 3), (3, 3)]);
        assert!(items.iter().all(|it| !it.found));
    }
}
