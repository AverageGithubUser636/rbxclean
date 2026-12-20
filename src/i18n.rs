//! Localization: language detection, string lookup and `%1..%4` / `%1!u!` formatting.

use crate::lang_table::{LANGS, STRINGS};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

/// Picks the UI language from the Windows display language, falling back to English.
pub fn detect_lang() -> usize {
    let primary = unsafe { GetUserDefaultUILanguage() } & 0x3ff;
    LANGS.iter().position(|l| l.lang_id == primary).unwrap_or(0)
}

pub fn tr(lang: usize, id: usize) -> &'static str {
    STRINGS[lang][id]
}

#[derive(Clone, Copy, Debug)]
pub enum Arg<'a> {
    S(&'a str),
    U(u64),
}

impl<'a> From<&'a str> for Arg<'a> {
    fn from(s: &'a str) -> Self {
        Arg::S(s)
    }
}

impl<'a> From<u64> for Arg<'a> {
    fn from(v: u64) -> Self {
        Arg::U(v)
    }
}

impl<'a> From<u32> for Arg<'a> {
    fn from(v: u32) -> Self {
        Arg::U(v as u64)
    }
}

impl<'a> From<usize> for Arg<'a> {
    fn from(v: usize) -> Self {
        Arg::U(v as u64)
    }
}

/// Substitutes `%N` (text/argument N-1) and `%N!u!` (number N-1) in a string-table template.
pub fn fmt(template: &str, args: &[Arg]) -> String {
    let mut out = String::with_capacity(template.len() + 8);
    let mut rest = template;
    while let Some(pos) = rest.find('%') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        let mut it = after.chars();
        let Some(d) = it.next() else {
            out.push('%');
            rest = "";
            break;
        };
        let Some(n) = d.to_digit(10).filter(|n| *n >= 1) else {
            out.push('%');
            rest = after;
            continue;
        };
        let mut consumed = d.len_utf8();
        let remainder = &after[d.len_utf8()..];
        if remainder.starts_with("!u!") {
            consumed += 3;
        }
        match args.get((n - 1) as usize) {
            Some(Arg::S(s)) => out.push_str(s),
            Some(Arg::U(u)) => out.push_str(&u.to_string()),
            None => {}
        }
        rest = &after[consumed..];
    }
    out.push_str(rest);
    out
}

/// Translated string without arguments.
pub fn t(lang: usize, id: usize) -> &'static str {
    tr(lang, id)
}

/// Translated string with `%1..%4` substitution.
pub fn tf(lang: usize, id: usize, args: &[Arg]) -> String {
    fmt(tr(lang, id), args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang_table::{NLANG, NSTR};

    fn placeholders(s: &str) -> Vec<(u8, bool)> {
        let mut out = Vec::new();
        let b = s.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'%' && i + 1 < b.len() && b[i + 1].is_ascii_digit() {
                let n = b[i + 1] - b'0';
                let numeric = s[i + 2..].starts_with("!u!");
                out.push((n, numeric));
                i += if numeric { 5 } else { 2 };
            } else {
                i += 1;
            }
        }
        out
    }

    #[test]
    fn table_shape_is_consistent() {
        assert_eq!(LANGS.len(), NLANG);
        assert_eq!(NSTR, 66);
        assert_eq!(STRINGS.len(), NLANG);
        for row in &STRINGS {
            assert_eq!(row.len(), NSTR);
        }
    }

    #[test]
    fn every_language_has_the_same_placeholders_as_english() {
        for id in 0..NSTR {
            let base = placeholders(STRINGS[0][id]);
            for (l, row) in STRINGS.iter().enumerate().skip(1) {
                assert_eq!(
                    placeholders(row[id]),
                    base,
                    "placeholder mismatch in {} string {}",
                    LANGS[l].code,
                    id
                );
            }
        }
    }

    #[test]
    fn format_text_and_numbers() {
        assert_eq!(
            fmt(
                "Selected: %1!u!, will free ≈ %2",
                &[Arg::U(3), Arg::S("1.5 GB")]
            ),
            "Selected: 3, will free ≈ 1.5 GB"
        );
        assert_eq!(fmt("%1!u!.%2!u! GB", &[Arg::U(1), Arg::U(5)]), "1.5 GB");
        assert_eq!(fmt("A %1 B %1", &[Arg::S("x")]), "A x B x");
        assert_eq!(fmt("no args", &[]), "no args");
        assert_eq!(fmt("100% done", &[]), "100% done");
    }
}
