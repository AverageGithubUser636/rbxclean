//! Shared helpers: size formatting, safety checks, wildcard matching.

use crate::i18n::{self, Arg};
use crate::lang_table::sid;

/// Size in the localized human-readable form ("1.5 GB", "12 KB", ...).
pub fn fmt_size(bytes: u64, lang: usize) -> String {
    if bytes >= (1u64 << 30) {
        i18n::tf(
            lang,
            sid::UNIT_GB,
            &[
                Arg::U(bytes >> 30),
                Arg::U(((bytes & ((1u64 << 30) - 1)) * 10) >> 30),
            ],
        )
    } else if bytes >= (1u64 << 20) {
        i18n::tf(
            lang,
            sid::UNIT_MB,
            &[
                Arg::U(bytes >> 20),
                Arg::U(((bytes & ((1u64 << 20) - 1)) * 10) >> 20),
            ],
        )
    } else if bytes >= 1024 {
        i18n::tf(lang, sid::UNIT_KB, &[Arg::U(bytes >> 10)])
    } else {
        i18n::tf(lang, sid::UNIT_B, &[Arg::U(bytes)])
    }
}

/// True if `name` is one of the `|`-separated top-level child names that must be kept.
pub fn in_keep(name: &str, keep: Option<&str>) -> bool {
    let Some(keep) = keep else { return false };
    keep.split('|')
        .any(|k| !k.is_empty() && k.eq_ignore_ascii_case(name))
}

/// Safety net: the last two path components must contain roblox / bloxstrap / fishstrap.
pub fn safe_path(p: &str) -> bool {
    if p.encode_utf16().count() < 20 {
        return false;
    }
    let Some(a) = p.rfind('\\') else { return false };
    let start = p[..a].rfind('\\').unwrap_or(0);
    let tail = p[start..].to_ascii_lowercase();
    tail.contains("roblox") || tail.contains("bloxstrap") || tail.contains("fishstrap")
}

/// Case-insensitive (ASCII) substring test.
pub fn contains_ignore_ascii_case(hay: &str, needle: &str) -> bool {
    hay.to_ascii_lowercase()
        .contains(&needle.to_ascii_lowercase())
}

/// Case-insensitive (ASCII) prefix test.
pub fn starts_with_ignore_ascii_case(s: &str, prefix: &str) -> bool {
    s.len() >= prefix.len()
        && s.is_char_boundary(prefix.len())
        && s[..prefix.len()].eq_ignore_ascii_case(prefix)
}

/// Shell-style wildcard match (`*` = any run, `?` = one character), ASCII case-insensitive.
/// Covers the masks used for Startup shortcuts and StartupApproved values.
pub fn path_match_spec(name: &str, spec: &str) -> bool {
    let n: Vec<char> = name.chars().map(|c| c.to_ascii_lowercase()).collect();
    let s: Vec<char> = spec.chars().map(|c| c.to_ascii_lowercase()).collect();
    let (mut ni, mut si) = (0usize, 0usize);
    let (mut star, mut mark) = (None::<usize>, 0usize);
    while ni < n.len() {
        if si < s.len() && (s[si] == '?' || s[si] == n[ni]) {
            ni += 1;
            si += 1;
        } else if si < s.len() && s[si] == '*' {
            star = Some(si);
            si += 1;
            mark = ni;
        } else if let Some(st) = star {
            si = st + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while si < s.len() && s[si] == '*' {
        si += 1;
    }
    si == s.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_list_matching() {
        assert!(in_keep("Plugins", Some("Plugins|Autosaves")));
        assert!(in_keep("autosaves", Some("Plugins|Autosaves")));
        assert!(!in_keep("Versions", Some("Plugins|Autosaves")));
        assert!(!in_keep("Plugins", None));
        assert!(!in_keep("Plugins ", Some("Plugins")));
    }

    #[test]
    fn safe_path_requires_roblox_like_tail() {
        assert!(safe_path(r"C:\Users\bob\AppData\Local\Roblox\logs"));
        assert!(safe_path(r"C:\Users\bob\AppData\Local\Bloxstrap\Logs"));
        assert!(safe_path(r"C:\Program Files\Fishstrap\Versions"));
        assert!(safe_path(
            r"C:\Users\bob\AppData\Local\Packages\ROBLOXCORPORATION.ROBLOX_abc"
        ));
        assert!(safe_path(
            r"C:\Users\bob\AppData\Local\Packages\ROBLOXCORPORATION.ROBLOXSTUDIO_abc"
        ));
        assert!(safe_path(
            r"C:\Users\bob\AppData\Local\Roblox\OTAPatchBackups"
        ));
        assert!(safe_path(
            r"C:\Users\bob\AppData\Local\Roblox\RobloxPlayerInstaller"
        ));
        assert!(safe_path(
            r"C:\Users\bob\AppData\Local\Roblox\rbx-storage-sc"
        ));
        assert!(safe_path(
            r"C:\Users\bob\AppData\Local\Roblox\tmp-capture-storage"
        ));
        // The heuristic only looks at the last two path components and length >= 20.
        assert!(safe_path(r"C:\Users\john\Documents\Roblox"));
        assert!(!safe_path(r"C:\Users\john\Documents\Other"));
        assert!(!safe_path(
            r"C:\Users\bob\AppData\Local\Temp\Other\file.txt"
        ));
        assert!(!safe_path(r"Roblox"));
        assert!(!safe_path(r"C:\Roblox"));
    }

    #[test]
    fn formats_sizes() {
        assert_eq!(fmt_size(500, 0), "500 B");
        assert_eq!(fmt_size(2048, 0), "2 KB");
        assert_eq!(fmt_size(1_572_864, 0), "1.5 MB");
        assert_eq!(fmt_size(1_610_612_736, 0), "1.5 GB");
        assert!(fmt_size(1024, 1).ends_with("КБ"));
    }

    #[test]
    fn wildcard_matching() {
        assert!(path_match_spec("Roblox Player.lnk", "*Roblox*.lnk"));
        assert!(path_match_spec("robloxplayer.lnk", "*Roblox*.lnk"));
        assert!(!path_match_spec("RobloxPlayer.url", "*Roblox*.lnk"));
        assert!(!path_match_spec("Bloxstrap.exe", "Bloxstrap*.lnk"));
        assert!(path_match_spec("BloxstrapShortcut.lnk", "Bloxstrap*.lnk"));
        assert!(path_match_spec("abc", "a?c"));
        assert!(path_match_spec("abc", "*"));
        assert!(!path_match_spec("abc", "a?d"));
    }
}
