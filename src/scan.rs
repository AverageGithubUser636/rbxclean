//! Target scanning (existence + size) and overlap detection.

use crate::fsops::{self, DeleteStats};
use crate::items::{Item, Kind};
use crate::util;
use crate::win::{self, RegKey};
use windows::Win32::System::Registry::{KEY_QUERY_VALUE, KEY_READ};

fn scan_one(it: &mut Item) {
    it.found = false;
    it.size = 0;
    it.checked = false;
    match it.kind {
        Kind::Reg => {
            it.found = RegKey::open(it.root, &it.path, KEY_READ).is_some();
        }
        Kind::OldVer => {
            if win::path_attrs(&it.path).is_some() {
                let mut stats = DeleteStats::default();
                it.size = fsops::old_versions(&it.path, false, &mut stats);
                it.found = it.size > 0;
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
                it.size += e.size;
            }
        }
        Kind::Path | Kind::Store => {
            if let Some((attrs, size)) = win::path_attrs_size(&it.path) {
                it.found = true;
                if attrs & win::ATTR_REPARSE_POINT != 0 {
                    it.size = 0;
                } else if attrs & win::ATTR_DIRECTORY != 0 {
                    it.size = fsops::dir_size(&it.path, it.keep, true);
                } else {
                    it.size = size;
                }
            }
        }
    }
}

pub fn scan_items(items: &mut [Item]) {
    for it in items.iter_mut() {
        scan_one(it);
    }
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
            label: Label::Text(0),
            keep,
            path: path.into(),
            size: 10,
            root: Root::Hkcu,
            run_value: None,
            profile: Some(0),
        }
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
}
