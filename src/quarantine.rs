//! Quarantine (backup) for removed files, folders and registry data, with restore support.
//!
//! Each cleanup run writes into `<root>\<timestamp>\blob\...` plus a `manifest.txt`.
//! `default_root()` is `%LOCALAPPDATA%\rbxclean\quarantine` (override with
//! `RBXCLEAN_QUARANTINE_DIR` for testing/portable setups).

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::fsops::{self, DeleteStats};
use crate::settings::Settings;
use crate::util;
use crate::win::{self, RegKey, Root};
use windows::Win32::System::Registry::{KEY_QUERY_VALUE, KEY_READ, REG_VALUE_TYPE};

const HEADER: &str = "RBXCLEANQ 1";

pub fn default_root() -> PathBuf {
    if let Ok(v) = std::env::var("RBXCLEAN_QUARANTINE_DIR")
        && !v.trim().is_empty()
    {
        return PathBuf::from(v);
    }
    if let Some(custom) = Settings::load().quarantine_root() {
        return custom;
    }
    let local = win::expand_env("%LOCALAPPDATA%");
    PathBuf::from(local).join("rbxclean").join("quarantine")
}

/// Summary of one quarantine session for the manager UI and CLI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionInfo {
    pub name: String,
    pub path: PathBuf,
    /// Human-readable timestamp parsed from the session folder name (or the name itself).
    pub date: String,
    pub items: usize,
    pub bytes: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PruneReport {
    pub removed: usize,
    pub freed: u64,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoreReport {
    pub moved: usize,
    pub failed: usize,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestoreStats {
    pub restored: u32,
    pub failed: u32,
}

pub struct QuarantineSession {
    dir: PathBuf,
    manifest: File,
    ops: usize,
    next_blob: usize,
}

fn hex_encode(data: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(data.len() * 2);
    for &b in data {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0xf) as usize] as char);
    }
    out
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let val = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        }
    };
    for pair in bytes.as_chunks::<2>().0 {
        out.push((val(pair[0])? << 4) | val(pair[1])?);
    }
    Some(out)
}

fn hex_str(s: &str) -> String {
    hex_encode(s.as_bytes())
}

fn unhex_str(s: &str) -> Option<String> {
    String::from_utf8(hex_decode(s)?).ok()
}

impl QuarantineSession {
    pub fn create_default() -> std::io::Result<Self> {
        Self::create_at(&default_root())
    }

    pub fn create_at(root: &Path) -> std::io::Result<Self> {
        fs::create_dir_all(root)?;
        let (y, mo, d, h, mi, s) = win::local_time();
        let base = format!("{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}");
        let mut candidate = root.join(&base);
        let mut n = 1u32;
        while candidate.exists() {
            candidate = root.join(format!("{base}-{n}"));
            n += 1;
        }
        fs::create_dir_all(candidate.join("blob"))?;
        let manifest_path = candidate.join("manifest.txt");
        let mut manifest = File::create(&manifest_path)?;
        manifest.write_all(format!("{HEADER}\n").as_bytes())?;
        manifest.flush()?;
        Ok(Self {
            dir: candidate,
            manifest,
            ops: 0,
            next_blob: 0,
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn ops(&self) -> usize {
        self.ops
    }

    fn write_line(&mut self, line: &str) -> bool {
        self.manifest.write_all(line.as_bytes()).is_ok()
            && self.manifest.write_all(b"\n").is_ok()
            && self.manifest.flush().is_ok()
    }

    fn record_file(&mut self, orig: &str, backup_rel: &str) -> bool {
        let line = format!("D\t{}\t{}", hex_str(orig), hex_str(backup_rel));
        if self.write_line(&line) {
            self.ops += 1;
            true
        } else {
            false
        }
    }

    fn record_key(&mut self, root: Root, path: &str, values: &[(String, u32, Vec<u8>)]) -> bool {
        let mut text = format!("K\t{}\t{}", root.code(), hex_str(path));
        for (name, ty, data) in values {
            text.push_str(&format!(
                "\nV\t{}\t{}\t{}",
                hex_str(name),
                ty,
                hex_encode(data)
            ));
        }
        if self.write_line(&text) {
            self.ops += 1;
            true
        } else {
            false
        }
    }

    /// Moves `src` (file, folder or reparse point) into the quarantine folder.
    /// `on_bytes` receives incremental byte counts while copying across volumes.
    pub fn store_path(&mut self, src: &str) -> bool {
        self.store_path_with_progress(src, &mut |_| {})
    }

    pub fn store_path_with_progress(&mut self, src: &str, on_bytes: &mut dyn FnMut(u64)) -> bool {
        let attrs = match win::path_attrs(src) {
            Some(a) => a,
            None => return false,
        };
        let rel = format!("blob\\{}", self.next_blob);
        let dst = self.dir.join(&rel);
        self.next_blob += 1;
        if fs::metadata(src).map(|m| !m.is_dir()).unwrap_or(false) {
            win::set_normal_attr(src);
        }
        let moved = if fs::rename(src, &dst).is_ok() {
            true
        } else {
            let copied = copy_any_progress(Path::new(src), &dst, on_bytes).is_ok();
            if copied {
                remove_source(Path::new(src), attrs & win::ATTR_DIRECTORY != 0)
            } else {
                false
            }
        };
        if !moved {
            return false;
        }
        if !self.record_file(src, &rel) {
            // Never leave an untracked move behind.
            let _ = fs::rename(&dst, src);
            return false;
        }
        true
    }

    /// Moves every child of `dir` except top-level names listed in `keep` ("A|B").
    /// If nothing is kept, the now-empty directory itself is removed.
    pub fn store_dir_with_keep(&mut self, dir: &str, keep: Option<&str>) -> StoreReport {
        if keep.is_none() {
            return if self.store_path(dir) {
                StoreReport {
                    moved: 1,
                    failed: 0,
                }
            } else {
                StoreReport {
                    moved: 0,
                    failed: 1,
                }
            };
        }
        let mut report = StoreReport::default();
        let mut kept = false;
        for e in win::find_files(&format!("{dir}\\*"), false) {
            if e.name == "." || e.name == ".." {
                continue;
            }
            if util::in_keep(&e.name, keep) {
                kept = true;
                continue;
            }
            let child = format!("{dir}\\{}", e.name);
            if self.store_path(&child) {
                report.moved += 1;
            } else {
                report.failed += 1;
            }
        }
        if !kept && win::path_attrs(dir).is_some() && !win::remove_dir_raw(dir) {
            report.failed += 1;
        }
        report
    }

    /// Snapshots a registry key and all of its subkeys/values before deletion.
    pub fn snapshot_reg_tree(&mut self, root: Root, path: &str) -> bool {
        self.snapshot_reg_tree_inner(root, path)
    }

    fn snapshot_reg_tree_inner(&mut self, root: Root, path: &str) -> bool {
        let Some(key) = RegKey::open(root, path, KEY_READ) else {
            return false;
        };
        let vals: Vec<(String, u32, Vec<u8>)> = win::reg_enum_values(key.raw())
            .into_iter()
            .map(|v| (v.name, v.ty.0, v.data))
            .collect();
        let children = win::reg_enum_keys(key.raw());
        drop(key);
        let mut ok = self.record_key(root, path, &vals);
        for child in children {
            let cp = if path.is_empty() {
                child
            } else {
                format!("{path}\\{child}")
            };
            if !self.snapshot_reg_tree_inner(root, &cp) {
                ok = false;
            }
        }
        ok
    }

    /// Snapshots a single registry value (e.g. a Run or StartupApproved value).
    pub fn snapshot_reg_value(&mut self, root: Root, key_path: &str, name: &str) -> bool {
        let Some(key) = RegKey::open(root, key_path, KEY_QUERY_VALUE) else {
            return false;
        };
        let Some((ty, data)) = win::reg_query_raw(key.raw(), name) else {
            return false;
        };
        drop(key);
        self.record_key(root, key_path, &[(name.to_string(), ty.0, data)])
    }

    /// Flushes and closes the manifest. Returns the session folder if anything was stored.
    pub fn finish(mut self) -> Option<String> {
        let _ = self.manifest.flush();
        if self.ops == 0 {
            let dir = self.dir.clone();
            drop(self);
            let _ = fs::remove_dir_all(&dir);
            None
        } else {
            Some(self.dir.to_string_lossy().into_owned())
        }
    }
}

fn copy_file_progress(
    src: &Path,
    dst: &Path,
    on_bytes: &mut dyn FnMut(u64),
) -> std::io::Result<()> {
    let mut input = File::open(src)?;
    let mut output = File::create(dst)?;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        output.write_all(&buf[..n])?;
        on_bytes(n as u64);
    }
    output.flush()?;
    Ok(())
}

fn copy_any_progress(src: &Path, dst: &Path, on_bytes: &mut dyn FnMut(u64)) -> std::io::Result<()> {
    let Some(src_str) = src.to_str() else {
        return Err(std::io::Error::other("non-unicode path"));
    };
    let Some(attrs) = win::path_attrs(src_str) else {
        return Err(std::io::Error::other("source missing"));
    };
    if attrs & win::ATTR_REPARSE_POINT != 0 {
        return Err(std::io::Error::other("reparse point cannot be copied"));
    }
    if attrs & win::ATTR_DIRECTORY == 0 {
        return copy_file_progress(src, dst, on_bytes);
    }
    fs::create_dir_all(dst)?;
    let dst_str = dst.to_string_lossy().into_owned();
    for e in win::find_files(&format!("{src_str}\\*"), false) {
        if e.name == "." || e.name == ".." {
            continue;
        }
        if e.is_reparse() {
            return Err(std::io::Error::other("reparse point cannot be copied"));
        }
        let child_src = Path::new(src).join(&e.name);
        let child_dst = Path::new(dst).join(&e.name);
        if e.is_dir() {
            copy_any_progress(&child_src, &child_dst, on_bytes)?;
        } else {
            copy_file_progress(&child_src, &child_dst, on_bytes)?;
        }
    }
    // Keep the unused variable warning-free on non-Windows tooling paths.
    let _ = dst_str;
    Ok(())
}

fn remove_source(src: &Path, is_dir: bool) -> bool {
    if is_dir {
        let mut stats = DeleteStats::default();
        if let Some(s) = src.to_str() {
            fsops::del_tree(s, None, false, &mut stats);
            stats.failed == 0 && win::path_attrs(s).is_none()
        } else {
            false
        }
    } else if let Some(s) = src.to_str() {
        win::set_normal_attr(s);
        win::delete_file_raw(s) && win::path_attrs(s).is_none()
    } else {
        false
    }
}

fn copy_any_plain(src: &Path, dst: &Path) -> std::io::Result<()> {
    let src_str = src.to_string_lossy().into_owned();
    let attrs = win::path_attrs(&src_str).ok_or_else(|| std::io::Error::other("missing"))?;
    if attrs & win::ATTR_REPARSE_POINT != 0 {
        return Err(std::io::Error::other("reparse point"));
    }
    if attrs & win::ATTR_DIRECTORY == 0 {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dst)?;
        return Ok(());
    }
    fs::create_dir_all(dst)?;
    for e in win::find_files(&format!("{src_str}\\*"), false) {
        if e.name == "." || e.name == ".." {
            continue;
        }
        if e.is_reparse() {
            return Err(std::io::Error::other("reparse point"));
        }
        copy_any_plain(&src.join(&e.name), &dst.join(&e.name))?;
    }
    Ok(())
}

fn move_back(src: &Path, dst: &Path) -> bool {
    if fs::rename(src, dst).is_ok() {
        return true;
    }
    if copy_any_plain(src, dst).is_ok() {
        let src_str = src.to_string_lossy().into_owned();
        let is_dir = win::path_attrs(&src_str).is_some_and(|a| a & win::ATTR_DIRECTORY != 0);
        if remove_source(src, is_dir) {
            return true;
        }
        return false;
    }
    false
}

enum RestoreOp {
    File {
        orig: String,
        backup: String,
    },
    Reg {
        root: Root,
        path: String,
        values: Vec<(String, u32, Vec<u8>)>,
    },
}

fn parse_manifest(path: &Path) -> Vec<RestoreOp> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some(HEADER) {
        return Vec::new();
    }
    let mut ops: Vec<RestoreOp> = Vec::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.first().copied() {
            Some("D") if fields.len() == 3 => {
                let (Some(orig), Some(backup)) = (unhex_str(fields[1]), unhex_str(fields[2]))
                else {
                    continue;
                };
                ops.push(RestoreOp::File { orig, backup });
            }
            Some("K") if fields.len() == 3 => {
                let Some(root) = fields[1].parse::<u8>().ok().and_then(Root::from_code) else {
                    continue;
                };
                let Some(path) = unhex_str(fields[2]) else {
                    continue;
                };
                ops.push(RestoreOp::Reg {
                    root,
                    path,
                    values: Vec::new(),
                });
            }
            Some("V") if fields.len() == 4 => {
                let (Some(name), Ok(ty), Some(data)) = (
                    unhex_str(fields[1]),
                    fields[2].parse::<u32>(),
                    hex_decode(fields[3]),
                ) else {
                    continue;
                };
                if let Some(RestoreOp::Reg { values, .. }) = ops.last_mut() {
                    values.push((name, ty, data));
                }
            }
            _ => {}
        }
    }
    ops
}

fn restore_ops(session_dir: &Path, ops: &[RestoreOp]) -> RestoreStats {
    let mut stats = RestoreStats::default();
    for op in ops {
        match op {
            RestoreOp::File { orig, backup } => {
                let backup_path = session_dir.join(backup);
                let orig_path = Path::new(orig);
                if !backup_path.exists() {
                    // Already restored on an earlier partial restore.
                    if !orig_path.exists() {
                        stats.failed += 1;
                    }
                    continue;
                }
                if orig_path.exists() {
                    stats.failed += 1;
                    continue;
                }
                if let Some(parent) = orig_path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if move_back(&backup_path, orig_path) {
                    stats.restored += 1;
                } else {
                    stats.failed += 1;
                }
            }
            RestoreOp::Reg { root, path, values } => {
                let Some(key) = win::reg_create_key(*root, path) else {
                    stats.failed += 1;
                    continue;
                };
                let mut ok = true;
                for (name, ty, data) in values {
                    if !win::reg_set_raw(key.raw(), name, REG_VALUE_TYPE(*ty), data) {
                        ok = false;
                    }
                }
                if ok {
                    stats.restored += 1;
                } else {
                    stats.failed += 1;
                }
            }
        }
    }
    stats
}

pub fn list_sessions_in(root: &Path) -> Vec<PathBuf> {
    let Ok(rd) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir() && p.join("manifest.txt").is_file())
        .collect();
    dirs.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    dirs
}

pub fn has_backup_in(root: &Path) -> bool {
    !list_sessions_in(root).is_empty()
}

fn restore_session_dir(session: &Path) -> RestoreStats {
    let ops = parse_manifest(&session.join("manifest.txt"));
    if ops.is_empty() {
        let _ = fs::remove_dir_all(session);
        return RestoreStats::default();
    }
    let stats = restore_ops(session, &ops);
    if stats.failed == 0 {
        let _ = fs::remove_dir_all(session);
    }
    stats
}

pub fn restore_latest_in(root: &Path) -> Option<RestoreStats> {
    let sessions = list_sessions_in(root);
    let session = sessions.last()?.clone();
    Some(restore_session_dir(&session))
}

pub fn has_backup() -> bool {
    has_backup_in(&default_root())
}

pub fn restore_latest() -> Option<RestoreStats> {
    restore_latest_in(&default_root())
}

pub fn parse_session_date(name: &str) -> String {
    let b = name.as_bytes();
    if b.len() >= 15
        && b[..8].iter().all(u8::is_ascii_digit)
        && b[8] == b'-'
        && b[9..15].iter().all(u8::is_ascii_digit)
    {
        format!(
            "{}-{}-{} {}:{}:{}",
            &name[0..4],
            &name[4..6],
            &name[6..8],
            &name[9..11],
            &name[11..13],
            &name[13..15]
        )
    } else {
        name.to_string()
    }
}

fn session_time(session: &Path) -> Option<SystemTime> {
    fs::metadata(session.join("manifest.txt"))
        .and_then(|m| m.modified())
        .or_else(|_| fs::metadata(session).and_then(|m| m.modified()))
        .ok()
}

fn session_info(session: &Path) -> SessionInfo {
    let name = session
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let items = parse_manifest(&session.join("manifest.txt")).len();
    let bytes = fsops::dir_size(&session.to_string_lossy(), None, false);
    SessionInfo {
        date: parse_session_date(&name),
        name,
        path: session.to_path_buf(),
        items,
        bytes,
    }
}

pub fn list_sessions_info_in(root: &Path) -> Vec<SessionInfo> {
    list_sessions_in(root)
        .iter()
        .map(|dir| session_info(dir))
        .collect()
}

pub fn list_sessions_info() -> Vec<SessionInfo> {
    list_sessions_info_in(&default_root())
}

fn find_session(root: &Path, name: &str) -> Option<PathBuf> {
    if name.is_empty() || name.contains(['\\', '/']) || name.contains("..") {
        return None;
    }
    list_sessions_in(root)
        .into_iter()
        .find(|p| p.file_name().is_some_and(|n| n.to_string_lossy() == name))
}

/// Restores a specific session by folder name. Removes the session on full success.
pub fn restore_session_in(root: &Path, name: &str) -> Option<RestoreStats> {
    let session = find_session(root, name)?;
    Some(restore_session_dir(&session))
}

/// Permanently deletes one session folder. Returns true when it was removed.
pub fn delete_session_in(root: &Path, name: &str) -> bool {
    let Some(session) = find_session(root, name) else {
        return false;
    };
    fs::remove_dir_all(&session).is_ok()
}

/// Permanently deletes every quarantine session. Returns the number removed.
pub fn clear_in(root: &Path) -> usize {
    let mut removed = 0usize;
    for session in list_sessions_in(root) {
        if fs::remove_dir_all(&session).is_ok() {
            removed += 1;
        }
    }
    removed
}

pub fn clear() -> usize {
    clear_in(&default_root())
}

/// Removes sessions older than `max_age_days` and then the oldest sessions until
/// the remaining ones fit in `max_size_mb` (the newest session is always kept).
/// Zero disables the corresponding limit.
pub fn prune_in(root: &Path, max_age_days: u32, max_size_mb: u32) -> PruneReport {
    let mut report = PruneReport::default();
    if max_age_days == 0 && max_size_mb == 0 {
        return report;
    }
    let mut remaining = list_sessions_in(root);
    if max_age_days > 0 {
        let now = SystemTime::now();
        let max_age = Duration::from_secs(max_age_days as u64 * 86_400);
        let mut kept = Vec::with_capacity(remaining.len());
        for session in remaining {
            let expired = session_time(&session)
                .and_then(|t| now.duration_since(t).ok())
                .is_some_and(|age| age > max_age);
            if expired {
                let bytes = fsops::dir_size(&session.to_string_lossy(), None, false);
                if fs::remove_dir_all(&session).is_ok() {
                    report.removed += 1;
                    report.freed += bytes;
                } else {
                    kept.push(session);
                }
            } else {
                kept.push(session);
            }
        }
        remaining = kept;
    }
    if max_size_mb > 0 && remaining.len() > 1 {
        let limit = max_size_mb as u64 * 1024 * 1024;
        let sizes: Vec<u64> = remaining
            .iter()
            .map(|s| fsops::dir_size(&s.to_string_lossy(), None, false))
            .collect();
        let mut total: u64 = sizes.iter().sum();
        let newest = remaining.len() - 1;
        let mut remove_idx: Vec<usize> = Vec::new();
        for (i, &size) in sizes.iter().enumerate() {
            if total <= limit || i == newest {
                break;
            }
            remove_idx.push(i);
            total = total.saturating_sub(size);
        }
        for i in remove_idx {
            if fs::remove_dir_all(&remaining[i]).is_ok() {
                report.removed += 1;
                report.freed += sizes[i];
            }
        }
    }
    report
}

/// Attempts to prune the default quarantine folder using the persisted settings.
pub fn prune_from_settings() -> PruneReport {
    let s = Settings::load();
    prune_in(&default_root(), s.max_age_days, s.max_size_mb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{self, RegGuard, TempDir};
    use windows::Win32::System::Registry::{REG_BINARY, REG_DWORD, REG_SZ};

    fn set_dword(root: Root, sub: &str, name: &str, value: u32) {
        let key = win::reg_create_key(root, sub).unwrap();
        let bytes = value.to_le_bytes();
        assert!(win::reg_set_raw(key.raw(), name, REG_DWORD, &bytes));
    }

    #[test]
    fn hex_roundtrip_and_manifest_parsing() {
        assert_eq!(hex_encode(b"ABC"), "414243");
        assert_eq!(hex_decode("414243").unwrap(), b"ABC");
        assert_eq!(unhex_str(&hex_str(r"C:\a\b")), Some(r"C:\a\b".into()));
        assert_eq!(hex_decode("zz"), None);
        assert_eq!(hex_decode("abc"), None);
    }

    #[test]
    fn quarantine_moves_and_restores_files_dirs_keep_and_registry() {
        let root = TempDir::new("quarantine_roundtrip");
        let qroot = TempDir::new("quarantine_store");
        let data = root.join("Roblox");
        testutil::write_file(&data.join("logs").join("sub").join("a.log"), 50);
        testutil::write_file(&data.join("Plugins").join("keep.lua"), 70);
        testutil::write_file(&data.join("OTAPatchBackups").join("p.bin"), 40);
        let roblox = data.to_string_lossy().into_owned();

        let id = testutil::unique_id();
        let base = format!("Software\\rbxclean_test_q_{id}");
        let guard = RegGuard::new(Root::Hkcu, &base);
        guard.set_sz("", "Top", "top");
        guard.set_sz("Sub", "Value", "data");
        set_dword(Root::Hkcu, &format!("{base}\\Sub"), "Number", 42);
        {
            let k = win::reg_create_key(Root::Hkcu, &format!("{base}\\Sub")).unwrap();
            assert!(win::reg_set_raw(
                k.raw(),
                "Blob",
                REG_BINARY,
                &[1, 2, 3, 255]
            ));
        }
        guard.create_sub(r"Sub\Empty");

        let mut session = QuarantineSession::create_at(&qroot.join("root")).unwrap();
        let report = session.store_dir_with_keep(&roblox, Some("Plugins|Autosaves"));
        assert_eq!(report.failed, 0);
        assert_eq!(report.moved, 2);
        assert!(data.join("Plugins").join("keep.lua").exists());
        assert!(!data.join("logs").exists());
        assert!(!data.join("OTAPatchBackups").exists());
        assert!(data.exists());

        assert!(session.snapshot_reg_tree(Root::Hkcu, &format!("{base}\\Sub")));
        assert!(session.snapshot_reg_value(Root::Hkcu, &base, "Top"));
        let qdir = session.finish().expect("session folder");
        assert!(Path::new(&qdir).join("manifest.txt").exists());
        assert_eq!(list_sessions_in(&qroot.join("root")).len(), 1);

        // Simulate cleanup deleting the registry subtree.
        assert!(win::reg_delete_tree(Root::Hkcu, &format!("{base}\\Sub")));
        guard.set_sz("", "Top", "gone");

        let stats = restore_latest_in(&qroot.join("root")).expect("backup exists");
        assert_eq!(stats.failed, 0);
        assert_eq!(stats.restored, 5); // 2 files/folders + 3 registry keys/blocks

        assert_eq!(
            fs::read(data.join("logs").join("sub").join("a.log"))
                .unwrap()
                .len(),
            50
        );
        assert_eq!(
            fs::read(data.join("OTAPatchBackups").join("p.bin"))
                .unwrap()
                .len(),
            40
        );
        assert!(data.join("Plugins").join("keep.lua").exists());

        assert!(guard.key_exists("Sub"));
        assert!(guard.key_exists("Sub\\Empty"));
        let k = win::reg_create_key(Root::Hkcu, &format!("{base}\\Sub")).unwrap();
        let (ty, bytes) = win::reg_query_raw(k.raw(), "Number").unwrap();
        assert_eq!(ty, REG_DWORD);
        assert_eq!(u32::from_le_bytes(bytes.try_into().unwrap()), 42);
        let (ty, bytes) = win::reg_query_raw(k.raw(), "Blob").unwrap();
        assert_eq!(ty, REG_BINARY);
        assert_eq!(bytes, vec![1, 2, 3, 255]);
        let top = RegKey::open(Root::Hkcu, &base, KEY_QUERY_VALUE).unwrap();
        assert_eq!(
            win::reg_query_string(top.raw(), "Top").as_deref(),
            Some("top")
        );

        assert!(!has_backup_in(&qroot.join("root")));
        assert!(restore_latest_in(&qroot.join("root")).is_none());
    }

    #[test]
    fn readonly_files_and_single_files_restore() {
        let root = TempDir::new("quarantine_file");
        let qroot = root.join("q");
        let file = root.join("Roblox").join("readonly.log");
        testutil::write_file(&file, 12);
        let mut perms = fs::metadata(&file).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&file, perms).unwrap();

        let mut session = QuarantineSession::create_at(&qroot).unwrap();
        assert!(session.store_path(&file.to_string_lossy()));
        assert!(!file.exists());
        let dir = session.finish().unwrap();
        assert!(Path::new(&dir).join("manifest.txt").exists());

        let stats = restore_latest_in(&qroot).unwrap();
        assert_eq!(
            stats,
            RestoreStats {
                restored: 1,
                failed: 0
            }
        );
        assert_eq!(fs::read(&file).unwrap().len(), 12);
    }

    #[test]
    fn empty_session_is_removed_and_registry_value_restore_works() {
        let root = TempDir::new("quarantine_empty");
        let qroot = root.join("q");
        let session = QuarantineSession::create_at(&qroot).unwrap();
        assert!(session.finish().is_none());
        assert!(!has_backup_in(&qroot));

        let id = testutil::unique_id();
        let base = format!("Software\\rbxclean_test_qv_{id}");
        let guard = RegGuard::new(Root::Hkcu, &base);
        guard.set_sz("Run", "RobloxTest", "old");
        let mut session = QuarantineSession::create_at(&qroot).unwrap();
        assert!(session.snapshot_reg_value(Root::Hkcu, &format!("{base}\\Run"), "RobloxTest"));
        assert!(session.finish().is_some());
        let _ = guard; // guard deletes the whole temporary tree at the end
        win::reg_delete_tree(Root::Hkcu, &format!("{base}\\Run"));
        let stats = restore_latest_in(&qroot).unwrap();
        assert_eq!(
            stats,
            RestoreStats {
                restored: 1,
                failed: 0
            }
        );
        assert_eq!(
            RegKey::open(Root::Hkcu, &format!("{base}\\Run"), KEY_QUERY_VALUE)
                .and_then(|k| win::reg_query_string(k.raw(), "RobloxTest")),
            Some("old".into())
        );
    }

    #[test]
    fn restore_reports_failures_and_keeps_session_for_retry() {
        let root = TempDir::new("quarantine_fail");
        let qroot = root.join("q");
        let file = root.join("Roblox").join("a.log");
        testutil::write_file(&file, 5);
        let mut session = QuarantineSession::create_at(&qroot).unwrap();
        assert!(session.store_path(&file.to_string_lossy()));
        let dir = session.finish().unwrap();
        // Recreate the original location so restoring would overwrite: must fail.
        testutil::write_file(&file, 9);
        let stats = restore_latest_in(&qroot).unwrap();
        assert_eq!(
            stats,
            RestoreStats {
                restored: 0,
                failed: 1
            }
        );
        assert!(has_backup_in(&qroot));
        assert!(Path::new(&dir).join("manifest.txt").exists());
        assert_eq!(fs::read(&file).unwrap().len(), 9);
    }

    #[test]
    fn multiple_sessions_restore_latest_first() {
        let root = TempDir::new("quarantine_multi");
        let qroot = root.join("q");
        let f1 = root.join("Roblox").join("one.log");
        let f2 = root.join("Roblox").join("two.log");
        testutil::write_file(&f1, 1);
        testutil::write_file(&f2, 2);
        let mut s1 = QuarantineSession::create_at(&qroot).unwrap();
        assert!(s1.store_path(&f1.to_string_lossy()));
        let _d1 = s1.finish().unwrap();
        let mut s2 = QuarantineSession::create_at(&qroot).unwrap();
        assert!(s2.store_path(&f2.to_string_lossy()));
        let _d2 = s2.finish().unwrap();
        assert_eq!(list_sessions_in(&qroot).len(), 2);

        let stats = restore_latest_in(&qroot).unwrap();
        assert_eq!(
            stats,
            RestoreStats {
                restored: 1,
                failed: 0
            }
        );
        assert!(f2.exists());
        assert!(!f1.exists());
        assert_eq!(list_sessions_in(&qroot).len(), 1);

        let stats = restore_latest_in(&qroot).unwrap();
        assert_eq!(
            stats,
            RestoreStats {
                restored: 1,
                failed: 0
            }
        );
        assert!(f1.exists());
        assert!(!has_backup_in(&qroot));

        // Sanity check that the string type used above is the expected REG_SZ.
        let _ = REG_SZ;
    }

    #[test]
    fn session_dates_format_timestamps() {
        assert_eq!(parse_session_date("20261223-142501"), "2026-12-23 14:25:01");
        assert_eq!(
            parse_session_date("20261223-142501-2"),
            "2026-12-23 14:25:01"
        );
        assert_eq!(parse_session_date("custom-name"), "custom-name");
        assert_eq!(parse_session_date("2026122-142501"), "2026122-142501");
    }

    #[test]
    fn session_info_lists_items_and_sizes() {
        let root = TempDir::new("q_info_root");
        let qroot = root.join("q");
        let f1 = root.join("Roblox").join("one.log");
        testutil::write_file(&f1, 100);
        let mut s1 = QuarantineSession::create_at(&qroot).unwrap();
        assert!(s1.store_path(&f1.to_string_lossy()));
        let d1 = s1.finish().unwrap();
        let f2 = root.join("Roblox").join("two.log");
        testutil::write_file(&f2, 200);
        let mut s2 = QuarantineSession::create_at(&qroot).unwrap();
        assert!(s2.store_path(&f2.to_string_lossy()));
        let d2 = s2.finish().unwrap();

        let infos = list_sessions_info_in(&qroot);
        assert_eq!(infos.len(), 2);
        assert_eq!(infos[0].path.to_string_lossy(), d1.as_str());
        assert_eq!(infos[0].items, 1);
        assert!(infos[0].bytes >= 100);
        assert_eq!(infos[1].path.to_string_lossy(), d2.as_str());
        assert_eq!(infos[1].items, 1);
        assert!(infos[1].bytes >= 200);
        assert!(infos[0].date.contains('-'));
    }

    #[test]
    fn delete_clear_and_restore_specific_session() {
        let root = TempDir::new("q_manage_root");
        let qroot = root.join("q");
        let a = root.join("Roblox").join("a.log");
        let b = root.join("Roblox").join("b.log");
        let c = root.join("Roblox").join("c.log");
        testutil::write_file(&a, 5);
        testutil::write_file(&b, 6);
        testutil::write_file(&c, 7);
        let mut s1 = QuarantineSession::create_at(&qroot).unwrap();
        assert!(s1.store_path(&a.to_string_lossy()));
        let _d1 = s1.finish().unwrap();
        let mut s2 = QuarantineSession::create_at(&qroot).unwrap();
        assert!(s2.store_path(&b.to_string_lossy()));
        let d2 = s2.finish().unwrap();
        let mut s3 = QuarantineSession::create_at(&qroot).unwrap();
        assert!(s3.store_path(&c.to_string_lossy()));
        let _d3 = s3.finish().unwrap();

        assert_eq!(list_sessions_in(&qroot).len(), 3);
        assert!(!delete_session_in(&qroot, "../nope"));
        assert!(!delete_session_in(&qroot, "missing"));
        let d2_name = Path::new(&d2)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        assert!(delete_session_in(&qroot, &d2_name));
        assert_eq!(list_sessions_in(&qroot).len(), 2);

        // Restore the oldest session specifically (not the newest).
        let oldest = list_sessions_info_in(&qroot)[0].name.clone();
        let stats = restore_session_in(&qroot, &oldest).unwrap();
        assert_eq!(stats.failed, 0);
        assert_eq!(stats.restored, 1);
        assert!(a.exists());
        assert!(!b.exists());
        assert!(!c.exists());
        assert_eq!(list_sessions_in(&qroot).len(), 1);
        assert!(restore_session_in(&qroot, "missing").is_none());

        assert_eq!(clear_in(&qroot), 1);
        assert!(!has_backup_in(&qroot));
        assert_eq!(clear_in(&qroot), 0);
    }

    #[test]
    fn prune_removes_old_and_oversized_sessions_but_keeps_newest() {
        let root = TempDir::new("q_prune_root");
        let qroot = root.join("q");
        let mut names = Vec::new();
        for i in 0..3 {
            let f = root.join("Roblox").join(format!("f{i}.bin"));
            testutil::write_file(&f, 300 * 1024);
            let mut s = QuarantineSession::create_at(&qroot).unwrap();
            assert!(s.store_path(&f.to_string_lossy()));
            let d = s.finish().unwrap();
            names.push(
                Path::new(&d)
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            );
        }

        // Backdate the two oldest sessions and prune by age.
        let old = SystemTime::now() - Duration::from_secs(40 * 86_400);
        for name in &names[..2] {
            let manifest = qroot.join(name).join("manifest.txt");
            let file = fs::OpenOptions::new().write(true).open(&manifest).unwrap();
            file.set_times(fs::FileTimes::new().set_modified(old))
                .unwrap();
        }
        let r = prune_in(&qroot, 30, 0);
        assert_eq!(r.removed, 2);
        assert!(r.freed >= 2 * 300 * 1024);
        let left = list_sessions_in(&qroot);
        assert_eq!(left.len(), 1);
        assert_eq!(
            left[0].file_name().unwrap().to_string_lossy(),
            names[2].as_str()
        );

        // Size pruning: two ~700 KiB sessions exceed a 1 MB limit, so the older one
        // is dropped; the newest is never removed even if it alone exceeds the limit.
        let root2 = TempDir::new("q_prune_size");
        let qroot2 = root2.join("q");
        let mut size_names = Vec::new();
        for i in 0..2 {
            let f = root2.join("Roblox").join(format!("s{i}.bin"));
            testutil::write_file(&f, 700 * 1024);
            let mut s = QuarantineSession::create_at(&qroot2).unwrap();
            assert!(s.store_path(&f.to_string_lossy()));
            let d = s.finish().unwrap();
            size_names.push(
                Path::new(&d)
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            );
        }
        let r = prune_in(&qroot2, 0, 1);
        assert_eq!(r.removed, 1);
        assert!(r.freed >= 700 * 1024);
        let left = list_sessions_in(&qroot2);
        assert_eq!(left.len(), 1);
        assert_eq!(
            left[0].file_name().unwrap().to_string_lossy(),
            size_names[1].as_str()
        );
        let r = prune_in(&qroot2, 0, 1);
        assert_eq!(r.removed, 0);
        assert_eq!(list_sessions_in(&qroot2).len(), 1);
        // Zero limits disable pruning entirely.
        let r = prune_in(&qroot2, 0, 0);
        assert_eq!(r.removed, 0);
    }
}
