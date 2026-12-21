//! Plain-text and CSV summary export for a cleanup run.

use std::fs;
use std::path::PathBuf;

use crate::clean::CleanOutcome;
use crate::win;

fn stamp() -> (String, String) {
    let (y, mo, d, h, mi, s) = win::local_time();
    (
        format!("{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}"),
        format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}"),
    )
}

fn csv_field(s: &str) -> String {
    if s.chars().any(|c| matches!(c, ',' | '"' | '\n' | '\r')) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn build_txt(date: &str, outcome: &CleanOutcome) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "Roblox Cleaner {} - cleanup summary\r\n",
        env!("CARGO_PKG_VERSION")
    ));
    out.push_str(&format!("Date: {date}\r\n"));
    out.push_str(&format!("Removed items: {}\r\n", outcome.removed_items));
    out.push_str(&format!("Removed bytes: {}\r\n", outcome.removed_bytes));
    out.push_str(&format!("Failed: {}\r\n", outcome.stats.failed));
    out.push_str(&format!("Pending reboot: {}\r\n", outcome.stats.pending));
    out.push_str(&format!(
        "Cancelled: {}\r\n",
        if outcome.cancelled { "yes" } else { "no" }
    ));
    if let Some(dir) = &outcome.quarantine_dir {
        out.push_str(&format!("Backup folder: {dir}\r\n"));
    } else {
        out.push_str("Backup folder: (none)\r\n");
    }
    out.push_str(&format!("Log: {}\r\n", outcome.log_path));
    out.push_str("\r\nItems:\r\n");
    for r in &outcome.records {
        out.push_str(&format!(
            "- [{}] {} [{}] - {} ({} bytes, {} files)\r\n",
            r.status.as_str(),
            r.label,
            r.kind,
            r.path,
            r.size,
            r.files
        ));
    }
    out
}

fn build_csv(outcome: &CleanOutcome) -> String {
    let mut out = String::from("\u{feff}");
    out.push_str("label,kind,path,size_bytes,files,status,backup_folder\r\n");
    for r in &outcome.records {
        out.push_str(&format!(
            "{},{},{},{},{},{},{}\r\n",
            csv_field(&r.label),
            csv_field(r.kind),
            csv_field(&r.path),
            r.size,
            r.files,
            csv_field(r.status.as_str()),
            csv_field(r.backup.as_deref().unwrap_or(""))
        ));
    }
    out
}

/// Writes `<exe_dir>\rbxclean-summary-<timestamp>.txt` and `.csv`.
/// Returns the two paths, or an error message when either file could not be written.
pub fn write_summary(exe_dir: &str, outcome: &CleanOutcome) -> Result<(String, String), String> {
    let (file_stamp, date) = stamp();
    let base_dir = PathBuf::from(exe_dir);
    let mut n = 0u32;
    let (txt_name, csv_name) = loop {
        let suffix = if n == 0 {
            String::new()
        } else {
            format!("-{n}")
        };
        let txt = format!("rbxclean-summary-{file_stamp}{suffix}.txt");
        let csv = format!("rbxclean-summary-{file_stamp}{suffix}.csv");
        if !base_dir.join(&txt).exists() && !base_dir.join(&csv).exists() {
            break (txt, csv);
        }
        n += 1;
    };
    let txt_path = base_dir.join(&txt_name);
    let csv_path = base_dir.join(&csv_name);
    fs::write(&txt_path, build_txt(&date, outcome))
        .map_err(|_| txt_path.to_string_lossy().into_owned())?;
    if fs::write(&csv_path, build_csv(outcome)).is_err() {
        let _ = fs::remove_file(&txt_path);
        return Err(csv_path.to_string_lossy().into_owned());
    }
    Ok((
        txt_path.to_string_lossy().into_owned(),
        csv_path.to_string_lossy().into_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clean::{CleanRecord, ItemStatus};
    use crate::fsops::DeleteStats;
    use crate::testutil::TempDir;

    fn sample_outcome() -> CleanOutcome {
        CleanOutcome {
            stats: DeleteStats {
                failed: 1,
                pending: 0,
            },
            removed_items: 1,
            removed_bytes: 42,
            records: vec![
                CleanRecord {
                    label: "Logs, \"old\"".into(),
                    path: r"C:\Users\Bob\AppData\Local\Roblox\logs".into(),
                    kind: "path",
                    size: 42,
                    files: 2,
                    status: ItemStatus::Removed,
                    backup: Some(
                        r"C:\Users\Bob\AppData\Local\rbxclean\quarantine\20261221-101112".into(),
                    ),
                },
                CleanRecord {
                    label: "Registry".into(),
                    path: r"HKCU\Software\Roblox".into(),
                    kind: "registry_key",
                    size: 0,
                    files: 0,
                    status: ItemStatus::Failed,
                    backup: None,
                },
            ],
            quarantine_dir: Some(r"C:\q\20261221-101112".into()),
            cancelled: false,
            log_path: r"C:\app\rbxclean.log".into(),
        }
    }

    #[test]
    fn csv_fields_quote_commas_quotes_and_newlines() {
        assert_eq!(csv_field("plain"), "plain");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("a\"b"), "\"a\"\"b\"");
        assert_eq!(csv_field("a\nb"), "\"a\nb\"");
    }

    #[test]
    fn writes_txt_and_csv_with_records_and_unique_names() {
        let dir = TempDir::new("report");
        let outcome = sample_outcome();
        let (txt, csv) = write_summary(&dir.str(), &outcome).unwrap();
        let txt_text = fs::read_to_string(&txt).unwrap();
        assert!(txt_text.contains("Removed items: 1"));
        assert!(txt_text.contains("Failed: 1"));
        assert!(txt_text.contains("Backup folder: C:\\q\\20261221-101112"));
        assert!(txt_text.contains("- [removed] Logs"));
        assert!(txt_text.contains(r"C:\Users\Bob\AppData\Local\Roblox\logs"));
        assert!(txt_text.contains("- [failed] Registry"));

        let csv_text = fs::read_to_string(&csv).unwrap();
        assert!(csv_text.starts_with('\u{feff}'));
        assert!(csv_text.contains("label,kind,path,size_bytes,files,status,backup_folder\r\n"));
        assert!(csv_text.contains("\"Logs, \"\"old\"\"\",path,"));
        assert!(csv_text.contains(",42,2,removed,"));
        assert!(csv_text.contains(",0,0,failed,\r\n"));

        let (txt2, csv2) = write_summary(&dir.str(), &outcome).unwrap();
        assert_ne!(txt, txt2);
        assert_ne!(csv, csv2);
        assert!(PathBuf::from(&txt2).exists());
    }

    #[test]
    fn missing_directory_is_reported_as_error() {
        let dir = TempDir::new("report_missing");
        let missing = dir.join("does-not-exist");
        let err = write_summary(&missing.to_string_lossy(), &sample_outcome()).unwrap_err();
        assert!(err.contains("does-not-exist"));
    }
}
