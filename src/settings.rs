//! Persisted user settings (HKCU\Software\rbxclean) and path exclusion matching.

use std::path::{Path, PathBuf};

use crate::items::{Item, Kind};
use crate::lang_table::LANGS;
use crate::win::{self, RegKey, Root};
use windows::Win32::System::Registry::KEY_QUERY_VALUE;

pub const SETTINGS_KEY: &str = r"Software\rbxclean";
pub const DEFAULT_MAX_AGE_DAYS: u32 = 30;
pub const DEFAULT_MAX_SIZE_MB: u32 = 500;

const V_LANG: &str = "Language";
const V_CHECK_UPDATES: &str = "AutoUpdateCheck";
const V_QUARANTINE_DIR: &str = "QuarantineDir";
const V_MAX_DAYS: &str = "QuarantineMaxDays";
const V_MAX_MB: &str = "QuarantineMaxMB";
const V_EXCLUSIONS: &str = "Exclusions";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Selected UI language index; `None` follows the Windows display language.
    pub lang: Option<usize>,
    pub check_updates: bool,
    /// Custom quarantine root; `None` uses `%LOCALAPPDATA%\rbxclean\quarantine`.
    pub quarantine_dir: Option<String>,
    /// Delete quarantine sessions older than this many days (0 = never).
    pub max_age_days: u32,
    /// Keep quarantine below this many MB by removing the oldest sessions (0 = unlimited).
    pub max_size_mb: u32,
    /// Paths that are never removed (files or folders, including their contents).
    pub exclusions: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: None,
            check_updates: true,
            quarantine_dir: None,
            max_age_days: DEFAULT_MAX_AGE_DAYS,
            max_size_mb: DEFAULT_MAX_SIZE_MB,
            exclusions: Vec::new(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        Self::load_from_key(SETTINGS_KEY)
    }

    pub fn load_from_key(key_path: &str) -> Self {
        let mut s = Settings::default();
        let Some(key) = RegKey::open(Root::Hkcu, key_path, KEY_QUERY_VALUE) else {
            return s;
        };
        let raw = key.raw();
        if let Some(code) = win::reg_query_string(raw, V_LANG) {
            s.lang = Settings::lang_from_code(&code);
        }
        if let Some(v) = win::reg_query_string(raw, V_CHECK_UPDATES) {
            s.check_updates = v.trim() != "0";
        }
        if let Some(v) = win::reg_query_string(raw, V_QUARANTINE_DIR) {
            let v = v.trim().to_string();
            if !v.is_empty() {
                s.quarantine_dir = Some(v);
            }
        }
        if let Some(v) = win::reg_query_string(raw, V_MAX_DAYS)
            && let Ok(n) = v.trim().parse::<u32>()
        {
            s.max_age_days = n;
        }
        if let Some(v) = win::reg_query_string(raw, V_MAX_MB)
            && let Ok(n) = v.trim().parse::<u32>()
        {
            s.max_size_mb = n;
        }
        if let Some(v) = win::reg_query_string(raw, V_EXCLUSIONS) {
            s.exclusions = Settings::parse_exclusions(&v);
        }
        s
    }

    pub fn save(&self) {
        self.save_to_key(SETTINGS_KEY);
    }

    pub fn save_to_key(&self, key_path: &str) {
        let lang = self
            .lang
            .and_then(|i| LANGS.get(i).map(|l| l.code))
            .unwrap_or("");
        let _ = win::reg_set_string(Root::Hkcu, key_path, V_LANG, lang);
        let _ = win::reg_set_string(
            Root::Hkcu,
            key_path,
            V_CHECK_UPDATES,
            if self.check_updates { "1" } else { "0" },
        );
        let qdir = self.quarantine_dir.as_deref().unwrap_or("");
        let _ = win::reg_set_string(Root::Hkcu, key_path, V_QUARANTINE_DIR, qdir);
        let _ = win::reg_set_string(
            Root::Hkcu,
            key_path,
            V_MAX_DAYS,
            &self.max_age_days.to_string(),
        );
        let _ = win::reg_set_string(
            Root::Hkcu,
            key_path,
            V_MAX_MB,
            &self.max_size_mb.to_string(),
        );
        let _ = win::reg_set_string(
            Root::Hkcu,
            key_path,
            V_EXCLUSIONS,
            &self.encode_exclusions(),
        );
    }

    pub fn lang_from_code(code: &str) -> Option<usize> {
        let code = code.trim().to_ascii_lowercase();
        LANGS.iter().position(|l| l.code == code)
    }

    pub fn lang_index(&self) -> Option<usize> {
        self.lang.filter(|&i| i < LANGS.len())
    }

    pub fn parse_exclusions(text: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for line in text.lines() {
            let p = line.trim();
            if p.is_empty() {
                continue;
            }
            if !out.iter().any(|e| e.eq_ignore_ascii_case(p)) {
                out.push(p.to_string());
            }
        }
        out
    }

    pub fn encode_exclusions(&self) -> String {
        self.exclusions.join("\n")
    }

    /// Custom quarantine root when configured, otherwise `None` (default folder).
    pub fn quarantine_root(&self) -> Option<PathBuf> {
        let raw = self.quarantine_dir.as_deref()?.trim();
        if raw.is_empty() {
            return None;
        }
        let expanded = win::expand_env(raw);
        if !is_absolute_path(&expanded) {
            return None;
        }
        Some(PathBuf::from(expanded))
    }
}

pub fn is_absolute_path(s: &str) -> bool {
    let s = s.trim();
    !s.is_empty() && Path::new(s).is_absolute()
}

/// Expands environment variables and normalizes separators and trailing slashes.
pub fn normalize_path(path: &str) -> String {
    let expanded = win::expand_env(path.trim());
    let mut s = expanded.replace('/', "\\");
    while s.len() > 3 && s.ends_with('\\') {
        s.pop();
    }
    if s.len() == 3 && s.ends_with('\\') {
        // keep drive roots like C:\
    }
    s
}

fn is_absolute_normalized(p: &str) -> bool {
    (p.len() >= 3
        && p.as_bytes()[0].is_ascii_alphabetic()
        && p.as_bytes()[1] == b':'
        && p.as_bytes()[2] == b'\\')
        || p.starts_with("\\\\")
}

/// Case-insensitive check: `path` equals `base` or lies inside `base`.
pub fn is_within(path: &str, base: &str) -> bool {
    let p = path.as_bytes();
    let b = base.as_bytes();
    if b.is_empty() || p.len() < b.len() {
        return false;
    }
    if !p[..b.len()].eq_ignore_ascii_case(b) {
        return false;
    }
    if p.len() == b.len() {
        return true;
    }
    b.last() == Some(&b'\\') || p[b.len()] == b'\\'
}

fn parent_dir(path: &str) -> &str {
    match path.rfind('\\') {
        Some(i) if i > 2 => &path[..i],
        _ => path,
    }
}

/// True when the item must be skipped because an exclusion covers it, or because the
/// item is a directory/glob container holding an excluded path (conservative: keeps
/// excluded files safe without walking into them).
pub fn item_excluded(it: &Item, exclusions: &[String]) -> bool {
    let p = normalize_path(&it.path);
    for ex in exclusions {
        let e = normalize_path(ex);
        if !is_absolute_normalized(&e) {
            continue;
        }
        if is_within(&p, &e) {
            return true;
        }
        let container = match it.kind {
            Kind::Path | Kind::Store | Kind::OldVer => p.as_str(),
            Kind::Glob => parent_dir(&p),
            Kind::Reg | Kind::Run => continue,
        };
        if is_within(&e, container) {
            return true;
        }
    }
    false
}

/// Marks found items covered by the exclusions and clears their checkmarks.
/// Returns the number of items excluded.
pub fn apply_exclusions(items: &mut [Item], exclusions: &[String]) -> usize {
    if exclusions.is_empty() {
        return 0;
    }
    let mut count = 0;
    for it in items {
        if it.found && item_excluded(it, exclusions) {
            it.excluded = true;
            it.checked = false;
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Label;
    use crate::testutil::{self, RegGuard, TempDir};
    use std::path::PathBuf;

    fn links_item(kind: Kind, path: &str) -> Item {
        Item {
            kind,
            level: 3,
            danger: false,
            found: true,
            checked: true,
            excluded: false,
            label: Label::Text(0),
            keep: None,
            path: path.to_string(),
            size: 1,
            files: 1,
            root: Root::Hkcu,
            run_value: None,
            profile: None,
        }
    }

    #[test]
    fn registry_settings_roundtrip() {
        let id = testutil::unique_id();
        let base = format!("Software\\rbxclean_test_settings_{id}");
        let guard = RegGuard::new(Root::Hkcu, &base);
        let s = Settings {
            lang: Some(15),
            check_updates: false,
            quarantine_dir: Some(r"D:\Backups\rbxclean".into()),
            max_age_days: 7,
            max_size_mb: 0,
            exclusions: vec![r"C:\Keep".into(), r"D:\Data\Roblox".into()],
        };
        s.save_to_key(&base);
        assert_eq!(Settings::load_from_key(&base), s);
        // Defaults when the key has no values yet.
        assert_eq!(Settings::default().max_age_days, DEFAULT_MAX_AGE_DAYS);
        assert!(Settings::default().check_updates);
        let empty = Settings::parse_exclusions("  \n C:\\a \n\nc:\\A\n D:\\b ");
        assert_eq!(empty, vec!["C:\\a".to_string(), "D:\\b".to_string()]);
        let _ = guard;
    }

    #[test]
    fn exclusion_matching_is_case_insensitive_and_conservative() {
        let ex = vec![r"C:\Users\Bob\AppData\Local\Roblox\Plugins".to_string()];
        assert!(item_excluded(
            &links_item(Kind::Path, r"c:\users\bob\appdata\local\roblox\plugins"),
            &ex
        ));
        assert!(item_excluded(
            &links_item(Kind::Path, r"C:\Users\Bob\AppData\Local\Roblox\Plugins\sub"),
            &ex
        ));
        // Parent directory item is excluded so the protected child is never removed.
        assert!(item_excluded(
            &links_item(Kind::Path, r"C:\Users\Bob\AppData\Local\Roblox"),
            &ex
        ));
        assert!(item_excluded(
            &links_item(Kind::Glob, r"C:\Users\Bob\AppData\Local\Roblox\*.xml"),
            &ex
        ));
        assert!(!item_excluded(
            &links_item(Kind::Path, r"C:\Users\Bob\AppData\Local\Roblox2"),
            &ex
        ));
        // Sibling folder is not excluded.
        let ex2 = vec![r"C:\Users\Bob\AppData\Local\Roblox\Plugins".to_string()];
        assert!(!item_excluded(
            &links_item(Kind::Path, r"C:\Users\Bob\AppData\Local\Roblox\logs"),
            &ex2
        ));
        // Registry items are not affected by filesystem exclusions.
        assert!(!item_excluded(
            &links_item(Kind::Reg, r"Software\ROBLOX Corporation"),
            &ex
        ));
        // Relative exclusions are ignored.
        let rel = vec!["Plugins".to_string()];
        assert!(!item_excluded(
            &links_item(Kind::Path, r"C:\Roblox\Plugins"),
            &rel
        ));
    }

    #[test]
    fn apply_exclusions_marks_only_found_items() {
        let ex = vec![r"C:\Roblox\logs".to_string()];
        let mut items = vec![
            links_item(Kind::Path, r"C:\Roblox\logs"),
            links_item(Kind::Path, r"C:\Roblox\Downloads"),
            {
                let mut it = links_item(Kind::Path, r"C:\Roblox\logs\sub");
                it.found = false;
                it
            },
        ];
        assert_eq!(apply_exclusions(&mut items, &ex), 1);
        assert!(items[0].excluded && !items[0].checked);
        assert!(!items[1].excluded && items[1].checked);
        assert!(!items[2].excluded);
    }

    #[test]
    fn settings_quarantine_root_requires_absolute_path() {
        let mut s = Settings::default();
        assert_eq!(s.quarantine_root(), None);
        s.quarantine_dir = Some("relative\\dir".into());
        assert_eq!(s.quarantine_root(), None);
        let d = TempDir::new("settings_qroot");
        s.quarantine_dir = Some(d.str());
        assert_eq!(s.quarantine_root(), Some(PathBuf::from(d.str())));
        assert!(is_absolute_path(r"C:\x"));
        assert!(!is_absolute_path("x\\y"));
        assert_eq!(normalize_path(r"C:\a\b\"), r"C:\a\b");
        assert!(is_within(r"C:\a\b", r"c:\A"));
        assert!(!is_within(r"C:\ab", r"C:\a"));
    }
}
