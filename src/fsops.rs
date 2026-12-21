//! Filesystem size calculation and deletion primitives.

use crate::util;
use crate::win;
use windows::Win32::Foundation::FILETIME;

#[derive(Default, Clone, Copy, Debug)]
pub struct DeleteStats {
    pub failed: u32,
    pub pending: u32,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeWalk {
    pub bytes: u64,
    pub files: u64,
}

fn walk_size(
    dir: &str,
    keep: Option<&str>,
    top: bool,
    walk: &mut SizeWalk,
    on_progress: &mut dyn FnMut(u64, u64),
) {
    let pat = format!("{dir}\\*");
    for e in win::find_files(&pat, true) {
        if e.name == "." || e.name == ".." {
            continue;
        }
        if top && util::in_keep(&e.name, keep) {
            continue;
        }
        if e.is_reparse() {
            continue;
        }
        if e.is_dir() {
            walk_size(
                &format!("{dir}\\{}", e.name),
                None,
                false,
                walk,
                on_progress,
            );
        } else {
            walk.files += 1;
            walk.bytes += e.size;
            on_progress(walk.files, walk.bytes);
        }
    }
}

/// Total size and file count under `dir`. Does not follow reparse points (symlinks/junctions).
pub fn dir_size_detailed(
    dir: &str,
    keep: Option<&str>,
    top: bool,
    on_progress: &mut dyn FnMut(u64, u64),
) -> SizeWalk {
    let mut walk = SizeWalk::default();
    walk_size(dir, keep, top, &mut walk, on_progress);
    walk
}

/// Total size of files under `dir`. Does not follow reparse points (symlinks/junctions).
pub fn dir_size(dir: &str, keep: Option<&str>, top: bool) -> u64 {
    dir_size_detailed(dir, keep, top, &mut |_, _| {}).bytes
}

fn compare_filetime(a: &FILETIME, b: &FILETIME) -> i32 {
    if a.dwHighDateTime != b.dwHighDateTime {
        if a.dwHighDateTime > b.dwHighDateTime {
            1
        } else {
            -1
        }
    } else if a.dwLowDateTime != b.dwLowDateTime {
        if a.dwLowDateTime > b.dwLowDateTime {
            1
        } else {
            -1
        }
    } else {
        0
    }
}

/// Lists the old `version-*` folders in a `Versions` folder. In each kind (Player/Studio)
/// the newest version (judging by folder creation time) stays; incomplete folders are skipped.
pub fn old_version_dirs(vdir: &str) -> Vec<String> {
    struct Ver {
        name: String,
        t: FILETIME,
        ty: u8,
    }
    let mut v: Vec<Ver> = Vec::new();
    for e in win::find_files(&format!("{vdir}\\version-*"), false) {
        if !e.is_dir() || e.is_reparse() {
            continue;
        }
        if e.name.encode_utf16().count() >= 64 {
            continue;
        }
        let player = format!("{vdir}\\{}\\RobloxPlayerBeta.exe", e.name);
        let ty = if win::path_attrs(&player).is_some() {
            1
        } else {
            let studio = format!("{vdir}\\{}\\RobloxStudioBeta.exe", e.name);
            // 0 = incomplete folder, left untouched
            if win::path_attrs(&studio).is_some() {
                2
            } else {
                0
            }
        };
        v.push(Ver {
            name: e.name,
            t: e.creation,
            ty,
        });
    }
    let mut newest: [Option<usize>; 3] = [None, None, None];
    for (i, e) in v.iter().enumerate() {
        if e.ty == 0 {
            continue;
        }
        let ty = e.ty as usize;
        match newest[ty] {
            Some(ni) if compare_filetime(&e.t, &v[ni].t) <= 0 => {}
            _ => newest[ty] = Some(i),
        }
    }
    let mut out = Vec::new();
    for (i, e) in v.iter().enumerate() {
        if e.ty == 0 || newest[e.ty as usize] == Some(i) {
            continue;
        }
        out.push(format!("{vdir}\\{}", e.name));
    }
    out
}

/// In every `Versions` folder the newest Player and the newest Studio version stay
/// (judging by folder creation time); other `version-*` folders are reported as old.
/// With `delete = true` they are removed. Returns the total size of the old versions.
pub fn old_versions(vdir: &str, delete: bool, stats: &mut DeleteStats) -> u64 {
    let mut total = 0u64;
    for child in old_version_dirs(vdir) {
        total += dir_size(&child, None, false);
        if delete {
            del_tree(&child, None, false, stats);
        }
    }
    total
}

/// Deletes a single file, falling back to delete-on-reboot when it is locked.
pub fn del_file(p: &str, stats: &mut DeleteStats) {
    win::set_normal_attr(p);
    if !win::delete_file_raw(p) {
        if win::move_delay_until_reboot(p) {
            stats.pending += 1;
        } else {
            stats.failed += 1;
        }
    }
}

fn remove_dir(p: &str, stats: &mut DeleteStats) {
    if !win::remove_dir_raw(p) {
        if win::move_delay_until_reboot(p) {
            stats.pending += 1;
        } else {
            stats.failed += 1;
        }
    }
}

/// Recursively deletes `dir`; reparse points are removed themselves, their targets are untouched.
/// At the top level, children listed in `keep` ("A|B") are preserved and the directory is kept.
pub fn del_tree(dir: &str, keep: Option<&str>, top: bool, stats: &mut DeleteStats) {
    let mut kept = false;
    for e in win::find_files(&format!("{dir}\\*"), false) {
        if e.name == "." || e.name == ".." {
            continue;
        }
        if top && util::in_keep(&e.name, keep) {
            kept = true;
            continue;
        }
        let child = format!("{dir}\\{}", e.name);
        if e.is_reparse() {
            if e.is_dir() {
                if !win::remove_dir_raw(&child) {
                    stats.failed += 1;
                }
            } else {
                del_file(&child, stats);
            }
        } else if e.is_dir() {
            del_tree(&child, None, false, stats);
        } else {
            del_file(&child, stats);
        }
    }
    if kept {
        return;
    }
    remove_dir(dir, stats);
}

/// Deletes all non-directory files matching a wildcard mask (`C:\dir\*.lnk`).
pub fn del_glob(mask: &str, stats: &mut DeleteStats) {
    let Some(sep) = mask.rfind('\\') else { return };
    let dir = &mask[..sep];
    for e in win::find_files(mask, false) {
        if e.is_dir() {
            continue;
        }
        let full = format!("{dir}\\{}", e.name);
        del_file(&full, stats);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rbxclean_test_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn dir_size_respects_keep_at_top_level_only() {
        let d = temp_dir("size");
        fs::create_dir_all(d.join("Plugins").join("sub")).unwrap();
        fs::create_dir_all(d.join("logs")).unwrap();
        fs::write(d.join("Plugins").join("sub").join("a.txt"), vec![0u8; 100]).unwrap();
        fs::write(d.join("logs").join("b.txt"), vec![0u8; 40]).unwrap();
        let p = d.to_string_lossy().to_string();
        assert_eq!(dir_size(&p, Some("Plugins"), true), 40);
        assert_eq!(dir_size(&p, None, true), 140);
        assert_eq!(dir_size(&p, None, false), 140);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn del_tree_keeps_protected_children() {
        let d = temp_dir("deltree");
        fs::create_dir_all(d.join("Plugins")).unwrap();
        fs::create_dir_all(d.join("logs").join("nested")).unwrap();
        fs::write(d.join("Plugins").join("keep.txt"), b"keep").unwrap();
        fs::write(d.join("logs").join("nested").join("x.txt"), b"x").unwrap();
        fs::write(d.join("root.txt"), b"root").unwrap();
        let p = d.to_string_lossy().to_string();
        let mut stats = DeleteStats::default();
        del_tree(&p, Some("Plugins"), true, &mut stats);
        assert!(d.join("Plugins").join("keep.txt").exists());
        assert!(!d.join("logs").exists());
        assert!(!d.join("root.txt").exists());
        assert_eq!(stats.failed, 0);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn del_glob_only_removes_matching_files() {
        let d = temp_dir("delglob");
        fs::write(d.join("Roblox Player.lnk"), b"a").unwrap();
        fs::write(d.join("Roblox Studio.lnk"), b"a").unwrap();
        fs::write(d.join("Other.lnk"), b"a").unwrap();
        let mask = format!("{}\\*Roblox*.lnk", d.to_string_lossy());
        let mut stats = DeleteStats::default();
        del_glob(&mask, &mut stats);
        assert!(!d.join("Roblox Player.lnk").exists());
        assert!(!d.join("Roblox Studio.lnk").exists());
        assert!(d.join("Other.lnk").exists());
        assert_eq!(stats.failed, 0);
        fs::remove_dir_all(&d).unwrap();
    }

    fn version_dir(root: &std::path::Path, name: &str, exe: Option<&str>, payload: usize) {
        let dir = root.join(name);
        fs::create_dir_all(&dir).unwrap();
        if let Some(exe) = exe {
            fs::write(dir.join(exe), vec![0u8; 10]).unwrap();
        }
        fs::write(dir.join("payload.bin"), vec![0u8; payload]).unwrap();
    }

    #[test]
    fn old_versions_keeps_newest_player_and_studio_per_kind() {
        let d = temp_dir("oldver");
        let v = d.join("Versions");
        fs::create_dir_all(&v).unwrap();
        version_dir(&v, "version-old-player", Some("RobloxPlayerBeta.exe"), 100);
        version_dir(&v, "version-old-studio", Some("RobloxStudioBeta.exe"), 200);
        std::thread::sleep(std::time::Duration::from_millis(40));
        version_dir(&v, "version-new-player", Some("RobloxPlayerBeta.exe"), 300);
        version_dir(&v, "version-new-studio", Some("RobloxStudioBeta.exe"), 400);
        version_dir(&v, "version-incomplete", None, 500);
        fs::write(v.join("version-file"), b"not a directory").unwrap();

        let vs = v.to_string_lossy().to_string();
        let mut stats = DeleteStats::default();
        let total = old_versions(&vs, false, &mut stats);
        assert_eq!(total, (10 + 100) + (10 + 200));
        assert_eq!(stats.failed, 0);
        for name in [
            "version-old-player",
            "version-old-studio",
            "version-new-player",
            "version-new-studio",
            "version-incomplete",
        ] {
            assert!(
                v.join(name).is_dir(),
                "{name} must still exist without delete"
            );
        }

        let mut stats = DeleteStats::default();
        let total = old_versions(&vs, true, &mut stats);
        assert_eq!(total, (10 + 100) + (10 + 200));
        assert_eq!(stats.failed, 0);
        assert!(!v.join("version-old-player").exists());
        assert!(!v.join("version-old-studio").exists());
        assert!(v.join("version-new-player").exists());
        assert!(v.join("version-new-studio").exists());
        assert!(v.join("version-incomplete").exists());
        assert!(v.join("version-file").exists());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn sizing_and_deletion_do_not_follow_junctions() {
        let d = temp_dir("junction");
        let target = d.join("target");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("precious.txt"), vec![0u8; 123]).unwrap();
        let parent = d.join("parent");
        fs::create_dir_all(&parent).unwrap();
        fs::write(parent.join("own.txt"), vec![0u8; 10]).unwrap();
        let junction = parent.join("link");
        let out = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&junction)
            .arg(&target)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "mklink /J failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );

        let parent_str = parent.to_string_lossy().to_string();
        assert_eq!(dir_size(&parent_str, None, true), 10);

        let mut stats = DeleteStats::default();
        del_tree(&parent_str, None, true, &mut stats);
        assert_eq!(stats.failed, 0);
        assert!(!parent.exists());
        assert!(target.join("precious.txt").exists());
        assert_eq!(fs::read(target.join("precious.txt")).unwrap().len(), 123);
        fs::remove_dir_all(&d).unwrap();
    }
}
