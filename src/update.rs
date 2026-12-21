//! Best-effort GitHub release update check (WinHTTP, background thread).

use crate::win;

pub const REPO: &str = "AverageGithubUser636/rbxclean";
pub const API_LATEST: &str =
    "https://api.github.com/repos/AverageGithubUser636/rbxclean/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/AverageGithubUser636/rbxclean/releases/latest";

/// Extracts the string value of the top-level `"tag_name"` field from a JSON object.
pub fn tag_from_json(json: &str) -> Option<String> {
    let key = "\"tag_name\"";
    let start = json.find(key)? + key.len();
    let rest = json[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let mut chars = rest.strip_prefix('"')?.chars();
    let mut out = String::new();
    let mut escaped = false;
    for c in &mut chars {
        if escaped {
            out.push(c);
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

/// Parses `v2.0.1`, `2.0.1`, `2.0` into `(major, minor, patch)`. Prerelease/build suffixes
/// (after `-` or `+`) are ignored.
pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    let core = s.split(['-', '+']).next().unwrap_or("");
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

/// True when `latest` is a newer semantic version than `current`.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// Returns the newest release tag (e.g. `v2.1.0`) when it is newer than this build.
/// Blocks for at most a few seconds; call from a background executor thread.
pub fn check_blocking() -> Option<String> {
    let body = win::http_get(
        API_LATEST,
        "User-Agent: rbxclean\r\nAccept: application/vnd.github+json",
        3000,
    )?;
    let tag = tag_from_json(&body)?;
    if is_newer(&tag, env!("CARGO_PKG_VERSION")) {
        Some(tag)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_tag_name_from_release_json() {
        let json = r#"{"url":"https://api.github.com/x","tag_name": "v2.3.1","name":"v2.3.1"}"#;
        assert_eq!(tag_from_json(json).as_deref(), Some("v2.3.1"));
        assert_eq!(
            tag_from_json(r#"{"tag_name":"v2.0.0"}"#).as_deref(),
            Some("v2.0.0")
        );
        assert_eq!(tag_from_json(r#"{"name":"no tag"}"#), None);
        assert_eq!(tag_from_json(r#"{"tag_name":"unterminated}"#), None);
        assert_eq!(
            tag_from_json(r#"{"tag_name":"v2.0.0-beta"}"#).as_deref(),
            Some("v2.0.0-beta")
        );
    }

    #[test]
    fn parses_and_compares_versions() {
        assert_eq!(parse_version("v2.0.1"), Some((2, 0, 1)));
        assert_eq!(parse_version("2.1"), Some((2, 1, 0)));
        assert_eq!(parse_version("3.0.0-rc.1"), Some((3, 0, 0)));
        assert_eq!(parse_version("nope"), None);
        assert_eq!(parse_version(""), None);
        assert!(is_newer("v2.0.1", "2.0.0"));
        assert!(is_newer("2.1.0", "2.0.9"));
        assert!(is_newer("3.0", "2.99.99"));
        assert!(!is_newer("v2.0.0", "2.0.0"));
        assert!(!is_newer("1.9.9", "2.0.0"));
        assert!(!is_newer("garbage", "2.0.0"));
    }

    #[test]
    fn release_page_points_to_this_repository() {
        assert_eq!(
            RELEASES_PAGE,
            "https://github.com/AverageGithubUser636/rbxclean/releases/latest"
        );
        assert!(API_LATEST.contains(REPO));
    }
}
