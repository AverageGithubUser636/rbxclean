//! GitHub release update check, verified download and self-update helper.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::win;

pub const REPO: &str = "AverageGithubUser636/rbxclean";
pub const API_LATEST: &str =
    "https://api.github.com/repos/AverageGithubUser636/rbxclean/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/AverageGithubUser636/rbxclean/releases/latest";
const USER_AGENT: &str = "User-Agent: rbxclean";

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

/// Download URLs for the portable executable and its `SHA256SUMS` file.
pub fn asset_urls(tag: &str) -> Option<(String, String)> {
    let tag = tag.trim();
    if tag.is_empty()
        || !tag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return None;
    }
    let base = format!("https://github.com/{REPO}/releases/download/{tag}");
    Some((format!("{base}/rbxclean.exe"), format!("{base}/SHA256SUMS")))
}

/// Extracts the expected SHA-256 for `asset` from a `sha256sum`-style checksum file.
pub fn parse_sums(text: &str, asset: &str) -> Option<String> {
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(name) = parts.next() else {
            continue;
        };
        let name = name.trim_start_matches('*');
        if name == asset && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn temp_download_path(dest: &Path) -> PathBuf {
    let mut os = dest.as_os_str().to_os_string();
    os.push(".part");
    PathBuf::from(os)
}

/// Downloads the release executable for `tag`, verifies it against `SHA256SUMS` and
/// atomically stores it at `dest`. Returns an English error string on failure.
pub fn download_blocking(
    tag: &str,
    dest: &Path,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<(), String> {
    let (exe_url, sums_url) = asset_urls(tag).ok_or_else(|| "invalid release tag".to_string())?;
    let sums = win::http_get(&sums_url, USER_AGENT, 15000)
        .ok_or_else(|| "could not download SHA256SUMS".to_string())?;
    let expected =
        parse_sums(&sums, "rbxclean.exe").ok_or_else(|| "checksum missing".to_string())?;
    let tmp = temp_download_path(dest);
    let _ = std::fs::remove_file(&tmp);
    if let Err(e) = win::http_download(&exe_url, USER_AGENT, 30000, &tmp_str(&tmp), progress) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    let actual = match crate::sha256::file_hex(&tmp) {
        Ok(h) => h,
        Err(_) => {
            let _ = std::fs::remove_file(&tmp);
            return Err("could not read downloaded file".into());
        }
    };
    if !actual.eq_ignore_ascii_case(&expected) {
        let _ = std::fs::remove_file(&tmp);
        return Err("checksum mismatch".into());
    }
    let _ = std::fs::remove_file(dest);
    if std::fs::rename(&tmp, dest).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return Err("could not store update".into());
    }
    Ok(())
}

fn tmp_str(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// Best-effort removal of old updater helpers left in the temp folder.
fn cleanup_stale_helpers(keep: &Path) {
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for entry in rd.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if name.starts_with("rbxclean-update-") && name.ends_with(".exe") {
            let path = entry.path();
            if path != keep {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

/// Copies the current executable to a temporary helper and starts it to replace
/// `target_exe` with `new_file` once the current process (`pid`) has exited.
pub fn launch_apply_helper(current_exe: &str, target_exe: &str, new_file: &str) -> bool {
    let pid = win::current_pid();
    let helper = std::env::temp_dir().join(format!("rbxclean-update-{pid}.exe"));
    let _ = std::fs::remove_file(&helper);
    if std::fs::copy(current_exe, &helper).is_err() {
        return false;
    }
    cleanup_stale_helpers(&helper);
    let helper_s = tmp_str(&helper);
    let pid_s = pid.to_string();
    if win::spawn_process(&helper_s, &["--apply-update", &pid_s, target_exe, new_file]) {
        true
    } else {
        let _ = std::fs::remove_file(&helper);
        false
    }
}

/// Helper mode: waits for the old process to exit, replaces its executable and
/// starts the new version. Returns true when the replacement and launch succeeded.
pub fn apply_update_blocking(pid: u32, target_exe: &str, new_file: &str) -> bool {
    let _ = win::move_delay_until_reboot(&win::exe_path());
    if !win::wait_process_exit(pid, 60_000) {
        return false;
    }
    let mut replaced = false;
    for _ in 0..20 {
        if win::move_replace(new_file, target_exe) {
            replaced = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if !replaced {
        return false;
    }
    win::spawn_process(target_exe, &[])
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

    #[test]
    fn asset_urls_are_built_for_valid_tags_only() {
        let (exe, sums) = asset_urls("v2.2.0").unwrap();
        assert_eq!(
            exe,
            "https://github.com/AverageGithubUser636/rbxclean/releases/download/v2.2.0/rbxclean.exe"
        );
        assert_eq!(
            sums,
            "https://github.com/AverageGithubUser636/rbxclean/releases/download/v2.2.0/SHA256SUMS"
        );
        assert!(asset_urls("").is_none());
        assert!(asset_urls("../evil").is_none());
        assert!(asset_urls("v2.2.0/x").is_none());
    }

    #[test]
    fn parses_sha256sums_with_one_or_two_spaces() {
        let h = "d047131f2a7a366ce5b7dbe20ac305f7409f90e76fa038ac8cfb42833e6c4e13";
        let text = format!("{h}  rbxclean.exe\ndeadbeef  other.txt\n");
        assert_eq!(parse_sums(&text, "rbxclean.exe").as_deref(), Some(h));
        let star = format!("{h} *rbxclean.exe\n");
        assert_eq!(parse_sums(&star, "rbxclean.exe").as_deref(), Some(h));
        let upper = format!("{}  rbxclean.exe\n", h.to_uppercase());
        assert_eq!(parse_sums(&upper, "rbxclean.exe").as_deref(), Some(h));
        assert_eq!(parse_sums("short  rbxclean.exe\n", "rbxclean.exe"), None);
        assert_eq!(parse_sums(&text, "missing.exe"), None);
        assert_eq!(parse_sums("malformed\n", "rbxclean.exe"), None);
    }
}
