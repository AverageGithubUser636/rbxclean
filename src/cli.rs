//! Command-line interface: `--scan`, `--clean`, `--restore`, `--help`, `--version`.
//! Output is English; `--json` produces a stable machine-readable schema.

use std::path::Path;

use crate::clean::{self, CleanOptions, CleanOutcome};
use crate::items;
use crate::quarantine;
use crate::scan;
use crate::settings::{self, Settings};
use crate::util;
use crate::win;

pub const HELP: &str = "\
rbxclean - Roblox Cleaner

Usage:
  rbxclean                                  Start the windowed app
  rbxclean /all                             Start the app for all user profiles
  rbxclean --scan [--level N] [--all] [--json]
  rbxclean --clean --level N [--all] [--json]
  rbxclean --restore [--json]
  rbxclean --quarantine list [--json]
  rbxclean --quarantine restore <name> [--json]
  rbxclean --quarantine delete <name> [--json]
  rbxclean --quarantine clear [--json]
  rbxclean --quarantine prune [--json]
  rbxclean --help | --version

Options:
  --level N    Cleanup level 1..4 (for --scan the default is 4; --clean requires it)
  --all        Include every user profile (requires administrator rights)
  --json       Print machine-readable JSON on stdout
  -h, --help   Show this help
  -V, --version  Show the version

Safety:
  Removed files and registry data are moved to the quarantine folder
  (default %LOCALAPPDATA%\\rbxclean\\quarantine, configurable in Settings)
  and can be restored with --restore or the backup manager. Store packages
  are removed permanently. Danger items (level 4 Studio settings) are never
  cleaned by the CLI, and paths excluded in Settings are never removed.
  `--quarantine prune` applies the retention limits from Settings.

Exit codes:
  0  success
  1  failures, or nothing to restore
  2  invalid command line
  3  administrator rights required (--all)
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Scan {
        level: u8,
        all: bool,
        json: bool,
    },
    Clean {
        level: u8,
        all: bool,
        json: bool,
    },
    Restore {
        json: bool,
    },
    QuarantineList {
        json: bool,
    },
    QuarantineRestore {
        name: String,
        json: bool,
    },
    QuarantineDelete {
        name: String,
        json: bool,
    },
    QuarantineClear {
        json: bool,
    },
    QuarantinePrune {
        json: bool,
    },
    /// Hidden helper mode used by the in-app updater.
    ApplyUpdate {
        pid: u32,
        target: String,
        new_file: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    Gui { all: bool },
    Cli(Command),
}

fn parse_level(value: &str) -> Result<u8, String> {
    let n: u8 = value
        .parse()
        .map_err(|_| format!("invalid --level value: {value} (expected 1-4)"))?;
    if !(1..=4).contains(&n) {
        return Err(format!("invalid --level value: {n} (expected 1-4)"));
    }
    Ok(n)
}

fn parse_quarantine(args: &[String]) -> Result<Command, String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err(
            "--quarantine requires a subcommand: list, restore <name>, delete <name>, clear, prune"
                .into(),
        );
    };
    let mut json = false;
    let mut name: Option<String> = None;
    for arg in &args[1..] {
        if arg == "--json" {
            json = true;
        } else if arg.starts_with('-') {
            return Err(format!("unknown option for --quarantine: {arg}"));
        } else if matches!(sub, "restore" | "delete") && name.is_none() {
            name = Some(arg.clone());
        } else {
            return Err(format!("unexpected argument for --quarantine {sub}: {arg}"));
        }
    }
    match sub {
        "list" => Ok(Command::QuarantineList { json }),
        "restore" => Ok(Command::QuarantineRestore {
            name: name.ok_or_else(|| "--quarantine restore requires a session name".to_string())?,
            json,
        }),
        "delete" => Ok(Command::QuarantineDelete {
            name: name.ok_or_else(|| "--quarantine delete requires a session name".to_string())?,
            json,
        }),
        "clear" => Ok(Command::QuarantineClear { json }),
        "prune" => Ok(Command::QuarantinePrune { json }),
        other => Err(format!("unknown --quarantine subcommand: {other}")),
    }
}

/// Parses command-line arguments (without the program name).
pub fn parse_args(args: &[String]) -> Result<Parsed, String> {
    if args.is_empty() {
        return Ok(Parsed::Gui { all: false });
    }
    if args.len() == 1 && args[0].eq_ignore_ascii_case("/all") {
        return Ok(Parsed::Gui { all: true });
    }
    match args[0].as_str() {
        "--help" | "-h" | "/?" => return Ok(Parsed::Cli(Command::Help)),
        "--version" | "-V" => return Ok(Parsed::Cli(Command::Version)),
        "--quarantine" => return parse_quarantine(&args[1..]).map(Parsed::Cli),
        "--apply-update" => {
            if args.len() != 4 {
                return Err("--apply-update requires <pid> <target> <new_file>".into());
            }
            let pid = args[1]
                .parse::<u32>()
                .map_err(|_| format!("invalid --apply-update pid: {}", args[1]))?;
            return Ok(Parsed::Cli(Command::ApplyUpdate {
                pid,
                target: args[2].clone(),
                new_file: args[3].clone(),
            }));
        }
        "--scan" | "--clean" | "--restore" => {}
        other => return Err(format!("unknown argument: {other}")),
    }
    let mode = args[0].as_str();
    let mut level: Option<u8> = None;
    let mut all = false;
    let mut json = false;
    let mut i = 1;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--level" => {
                if mode == "--restore" {
                    return Err(format!("option not valid for --restore: {arg}"));
                }
                let Some(value) = args.get(i + 1) else {
                    return Err("--level requires a value (1-4)".into());
                };
                level = Some(parse_level(value)?);
                i += 2;
                continue;
            }
            _ if arg.starts_with("--level=") => {
                if mode == "--restore" {
                    return Err("option not valid for --restore: --level".into());
                }
                level = Some(parse_level(&arg["--level=".len()..])?);
            }
            "--all" => {
                if mode == "--restore" {
                    return Err(format!("option not valid for --restore: {arg}"));
                }
                all = true;
            }
            "--json" => json = true,
            other => return Err(format!("unknown option: {other}")),
        }
        i += 1;
    }
    let cmd = match mode {
        "--scan" => Command::Scan {
            level: level.unwrap_or(4),
            all,
            json,
        },
        "--clean" => Command::Clean {
            level: level.ok_or_else(|| "--clean requires --level 1-4".to_string())?,
            all,
            json,
        },
        "--restore" => Command::Restore { json },
        _ => unreachable!(),
    };
    Ok(Parsed::Cli(cmd))
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_opt_str(s: Option<&str>) -> String {
    match s {
        Some(v) => json_str(v),
        None => "null".to_string(),
    }
}

fn out(s: &str) {
    win::console_write(s);
}

fn out_line(s: &str) {
    win::console_write(&format!("{s}\n"));
}

fn err_line(s: &str) {
    win::console_write_err(&format!("{s}\n"));
}

fn fail(json: bool, code: i32, msg: &str) -> i32 {
    if json {
        out_line(&format!("{{\"ok\":false,\"error\":{}}}", json_str(msg)));
    } else {
        err_line(&format!("error: {msg}"));
    }
    code
}

fn exe_dir() -> String {
    let path = win::exe_path();
    Path::new(&path)
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn item_json(it: &items::Item, selected: bool) -> String {
    format!(
        "{{\"label\":{},\"path\":{},\"kind\":{},\"level\":{},\"danger\":{},\"selected\":{},\"excluded\":{},\"size_bytes\":{},\"files\":{}}}",
        json_str(&it.label(0)),
        json_str(&it.path),
        json_str(clean::kind_name(it.kind)),
        it.level,
        it.danger,
        selected,
        it.excluded,
        it.size,
        it.files
    )
}

fn cmd_scan(level: u8, all: bool, json: bool) -> i32 {
    if all && !win::is_elevated() {
        return fail(json, 3, "administrator rights required for --all");
    }
    let settings = Settings::load();
    let mut set = items::build_targets(all);
    scan::scan_items_detailed(&mut set.items, 0, &mut |_| {});
    settings::apply_exclusions(&mut set.items, &settings.exclusions);
    for it in set.items.iter_mut() {
        it.checked = it.found && !it.danger && !it.excluded && it.level <= level;
    }
    let shown: Vec<usize> = set
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, it)| (it.found && it.level <= level).then_some(i))
        .collect();
    let selected_items = set.items.iter().filter(|it| it.found && it.checked).count();
    let selected_bytes: u64 = set
        .items
        .iter()
        .enumerate()
        .filter(|(i, it)| it.found && it.checked && !scan::covered(&set.items, *i))
        .map(|(_, it)| it.size)
        .sum();

    if json {
        let items_json: Vec<String> = shown
            .iter()
            .map(|&i| {
                let it = &set.items[i];
                item_json(it, it.checked)
            })
            .collect();
        out_line(&format!(
            "{{\"version\":{},\"level\":{},\"all\":{},\"selected_items\":{},\"selected_bytes\":{},\"items\":[{}]}}",
            json_str(env!("CARGO_PKG_VERSION")),
            level,
            all,
            selected_items,
            selected_bytes,
            items_json.join(",")
        ));
        return 0;
    }

    out_line(&format!(
        "rbxclean {} - scan (level {}, {})",
        env!("CARGO_PKG_VERSION"),
        level,
        if all { "all profiles" } else { "current user" }
    ));
    if shown.is_empty() {
        out_line(&format!("No Roblox traces found at level {level}."));
        return 0;
    }
    out_line(&format!(
        "Selected: {} item(s), {}",
        selected_items,
        util::fmt_size(selected_bytes, 0)
    ));
    for &i in &shown {
        let it = &set.items[i];
        let mark = if it.excluded {
            "x"
        } else if it.danger {
            "!"
        } else if it.checked {
            "*"
        } else {
            "-"
        };
        let size = if matches!(it.kind, items::Kind::Reg | items::Kind::Run) {
            "registry".to_string()
        } else {
            format!("{}, {} file(s)", util::fmt_size(it.size, 0), it.files)
        };
        out_line(&format!(
            "  {mark} {} [level {}, {size}]",
            it.label(0),
            it.level
        ));
        out_line(&format!("      {}", it.path));
        if it.excluded {
            out_line("      (excluded in settings: never removed)");
        }
        if it.danger {
            out_line("      (danger: never cleaned by the CLI)");
        }
    }
    0
}

fn outcome_json(level: u8, all: bool, outcome: &CleanOutcome) -> String {
    let records: Vec<String> = outcome
        .records
        .iter()
        .map(|r| {
            format!(
                "{{\"label\":{},\"path\":{},\"kind\":{},\"status\":{},\"size_bytes\":{},\"files\":{},\"backup_folder\":{}}}",
                json_str(&r.label),
                json_str(&r.path),
                json_str(r.kind),
                json_str(r.status.as_str()),
                r.size,
                r.files,
                json_opt_str(r.backup.as_deref())
            )
        })
        .collect();
    format!(
        "{{\"version\":{},\"level\":{},\"all\":{},\"removed_items\":{},\"removed_bytes\":{},\"failed\":{},\"pending_reboot\":{},\"cancelled\":{},\"backup_dir\":{},\"log_path\":{},\"items\":[{}]}}",
        json_str(env!("CARGO_PKG_VERSION")),
        level,
        all,
        outcome.removed_items,
        outcome.removed_bytes,
        outcome.stats.failed,
        outcome.stats.pending,
        outcome.cancelled,
        json_opt_str(outcome.quarantine_dir.as_deref()),
        json_str(&outcome.log_path),
        records.join(",")
    )
}

fn cmd_clean(level: u8, all: bool, json: bool) -> i32 {
    if all && !win::is_elevated() {
        return fail(json, 3, "administrator rights required for --all");
    }
    let settings = Settings::load();
    let mut set = items::build_targets(all);
    scan::scan_items_detailed(&mut set.items, 0, &mut |_| {});
    settings::apply_exclusions(&mut set.items, &settings.exclusions);
    let selected: Vec<items::Item> = set
        .items
        .iter_mut()
        .filter_map(|it| {
            let sel = it.found && !it.danger && !it.excluded && it.level <= level;
            it.checked = sel;
            sel.then(|| it.clone())
        })
        .collect();
    let profiles = set.profiles.profiles.clone();
    let dir = exe_dir();
    let opts = CleanOptions {
        lang: 0,
        all,
        kill_processes: true,
        quarantine_root: None,
        cancel: None,
    };
    let outcome = clean::clean_with_options(
        &selected,
        &profiles,
        &dir,
        &opts,
        &mut |line| {
            if !json {
                err_line(line);
            }
        },
        &mut |_, _| {},
        &mut |_| {},
    );
    let _pruned = quarantine::prune_in(
        &quarantine::default_root(),
        settings.max_age_days,
        settings.max_size_mb,
    );

    if json {
        out_line(&outcome_json(level, all, &outcome));
    } else {
        out_line(&format!(
            "Removed: {} item(s), {} freed",
            outcome.removed_items,
            util::fmt_size(outcome.removed_bytes, 0)
        ));
        if let Some(dir) = &outcome.quarantine_dir {
            out_line(&format!("Backup folder: {dir}"));
        }
        out_line(&format!("Failed: {}", outcome.stats.failed));
        out_line(&format!("Pending reboot: {}", outcome.stats.pending));
        out_line(&format!("Log: {}", outcome.log_path));
    }
    if outcome.stats.failed > 0 { 1 } else { 0 }
}

fn cmd_restore(json: bool) -> i32 {
    match quarantine::restore_latest() {
        None => {
            if json {
                out_line("{\"restored\":0,\"failed\":0,\"backup_found\":false}");
            } else {
                err_line("No backup to restore.");
            }
            1
        }
        Some(stats) => {
            if json {
                out_line(&format!(
                    "{{\"restored\":{},\"failed\":{},\"backup_found\":true}}",
                    stats.restored, stats.failed
                ));
            } else {
                out_line(&format!(
                    "Restored: {}, failed: {}",
                    stats.restored, stats.failed
                ));
            }
            if stats.failed > 0 { 1 } else { 0 }
        }
    }
}

fn cmd_quarantine_list(json: bool) -> i32 {
    let root = quarantine::default_root();
    let sessions = quarantine::list_sessions_info_in(&root);
    if json {
        let items: Vec<String> = sessions
            .iter()
            .map(|s| {
                format!(
                    "{{\"name\":{},\"path\":{},\"date\":{},\"size_bytes\":{},\"items\":{}}}",
                    json_str(&s.name),
                    json_str(&s.path.to_string_lossy()),
                    json_str(&s.date),
                    s.bytes,
                    s.items
                )
            })
            .collect();
        out_line(&format!(
            "{{\"version\":{},\"root\":{},\"sessions\":[{}]}}",
            json_str(env!("CARGO_PKG_VERSION")),
            json_str(&root.to_string_lossy()),
            items.join(",")
        ));
        return 0;
    }
    out_line(&format!("Quarantine root: {}", root.to_string_lossy()));
    if sessions.is_empty() {
        out_line("No backups.");
        return 0;
    }
    for s in &sessions {
        out_line(&format!(
            "  {}  {}  {} item(s), {}",
            s.date,
            s.name,
            s.items,
            util::fmt_size(s.bytes, 0)
        ));
    }
    0
}

fn cmd_quarantine_restore(name: &str, json: bool) -> i32 {
    let root = quarantine::default_root();
    match quarantine::restore_session_in(root.as_path(), name) {
        None => fail(json, 1, &format!("backup not found: {name}")),
        Some(stats) => {
            if json {
                out_line(&format!(
                    "{{\"name\":{},\"restored\":{},\"failed\":{}}}",
                    json_str(name),
                    stats.restored,
                    stats.failed
                ));
            } else {
                out_line(&format!(
                    "Restored: {}, failed: {}",
                    stats.restored, stats.failed
                ));
            }
            if stats.failed > 0 { 1 } else { 0 }
        }
    }
}

fn cmd_quarantine_delete(name: &str, json: bool) -> i32 {
    let root = quarantine::default_root();
    if quarantine::delete_session_in(&root, name) {
        if json {
            out_line(&format!("{{\"name\":{},\"deleted\":true}}", json_str(name)));
        } else {
            out_line(&format!("Deleted backup: {name}"));
        }
        0
    } else {
        fail(json, 1, &format!("backup not found: {name}"))
    }
}

fn cmd_quarantine_clear(json: bool) -> i32 {
    let removed = quarantine::clear();
    if json {
        out_line(&format!("{{\"removed\":{removed}}}"));
    } else {
        out_line(&format!("Deleted backups: {removed}"));
    }
    0
}

fn cmd_quarantine_prune(json: bool) -> i32 {
    let s = Settings::load();
    let root = quarantine::default_root();
    let r = quarantine::prune_in(&root, s.max_age_days, s.max_size_mb);
    if json {
        out_line(&format!(
            "{{\"removed\":{},\"freed_bytes\":{},\"max_age_days\":{},\"max_size_mb\":{}}}",
            r.removed, r.freed, s.max_age_days, s.max_size_mb
        ));
    } else {
        out_line(&format!(
            "Pruned backups: {}, freed {}",
            r.removed,
            util::fmt_size(r.freed, 0)
        ));
    }
    0
}

/// Executes a parsed CLI command and returns the process exit code.
pub fn run_cli(cmd: Command) -> i32 {
    match cmd {
        Command::Help => {
            out(HELP);
            0
        }
        Command::Version => {
            out_line(&format!("rbxclean {}", env!("CARGO_PKG_VERSION")));
            0
        }
        Command::Scan { level, all, json } => cmd_scan(level, all, json),
        Command::Clean { level, all, json } => cmd_clean(level, all, json),
        Command::Restore { json } => cmd_restore(json),
        Command::QuarantineList { json } => cmd_quarantine_list(json),
        Command::QuarantineRestore { name, json } => cmd_quarantine_restore(&name, json),
        Command::QuarantineDelete { name, json } => cmd_quarantine_delete(&name, json),
        Command::QuarantineClear { json } => cmd_quarantine_clear(json),
        Command::QuarantinePrune { json } => cmd_quarantine_prune(json),
        Command::ApplyUpdate {
            pid,
            target,
            new_file,
        } => {
            if crate::update::apply_update_blocking(pid, &target, &new_file) {
                0
            } else {
                1
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_gui_and_help_invocations() {
        assert_eq!(parse_args(&[]), Ok(Parsed::Gui { all: false }));
        assert_eq!(parse_args(&args(&["/ALL"])), Ok(Parsed::Gui { all: true }));
        assert_eq!(
            parse_args(&args(&["--help"])),
            Ok(Parsed::Cli(Command::Help))
        );
        assert_eq!(parse_args(&args(&["-h"])), Ok(Parsed::Cli(Command::Help)));
        assert_eq!(
            parse_args(&args(&["--version"])),
            Ok(Parsed::Cli(Command::Version))
        );
    }

    #[test]
    fn parses_scan_clean_restore_options() {
        assert_eq!(
            parse_args(&args(&["--scan"])),
            Ok(Parsed::Cli(Command::Scan {
                level: 4,
                all: false,
                json: false
            }))
        );
        assert_eq!(
            parse_args(&args(&["--scan", "--level", "2", "--all", "--json"])),
            Ok(Parsed::Cli(Command::Scan {
                level: 2,
                all: true,
                json: true
            }))
        );
        assert_eq!(
            parse_args(&args(&["--scan", "--level=1"])),
            Ok(Parsed::Cli(Command::Scan {
                level: 1,
                all: false,
                json: false
            }))
        );
        assert_eq!(
            parse_args(&args(&["--clean", "--level", "3"])),
            Ok(Parsed::Cli(Command::Clean {
                level: 3,
                all: false,
                json: false
            }))
        );
        assert_eq!(
            parse_args(&args(&["--restore", "--json"])),
            Ok(Parsed::Cli(Command::Restore { json: true }))
        );
    }

    #[test]
    fn parses_quarantine_and_helper_commands() {
        assert_eq!(
            parse_args(&args(&["--quarantine", "list"])),
            Ok(Parsed::Cli(Command::QuarantineList { json: false }))
        );
        assert_eq!(
            parse_args(&args(&["--quarantine", "list", "--json"])),
            Ok(Parsed::Cli(Command::QuarantineList { json: true }))
        );
        assert_eq!(
            parse_args(&args(&[
                "--quarantine",
                "restore",
                "20261223-101112",
                "--json"
            ])),
            Ok(Parsed::Cli(Command::QuarantineRestore {
                name: "20261223-101112".into(),
                json: true
            }))
        );
        assert_eq!(
            parse_args(&args(&["--quarantine", "delete", "20261223-101112"])),
            Ok(Parsed::Cli(Command::QuarantineDelete {
                name: "20261223-101112".into(),
                json: false
            }))
        );
        assert_eq!(
            parse_args(&args(&["--quarantine", "clear", "--json"])),
            Ok(Parsed::Cli(Command::QuarantineClear { json: true }))
        );
        assert_eq!(
            parse_args(&args(&["--quarantine", "prune"])),
            Ok(Parsed::Cli(Command::QuarantinePrune { json: false }))
        );
        assert_eq!(
            parse_args(&args(&[
                "--apply-update",
                "123",
                r"C:\rbxclean.exe",
                r"C:\x.new"
            ])),
            Ok(Parsed::Cli(Command::ApplyUpdate {
                pid: 123,
                target: r"C:\rbxclean.exe".into(),
                new_file: r"C:\x.new".into()
            }))
        );
    }

    #[test]
    fn rejects_invalid_arguments() {
        assert!(parse_args(&args(&["--clean"])).is_err());
        assert!(parse_args(&args(&["--clean", "--level", "0"])).is_err());
        assert!(parse_args(&args(&["--clean", "--level", "5"])).is_err());
        assert!(parse_args(&args(&["--scan", "--level"])).is_err());
        assert!(parse_args(&args(&["--scan", "--level", "x"])).is_err());
        assert!(parse_args(&args(&["--restore", "--all"])).is_err());
        assert!(parse_args(&args(&["--restore", "--level", "1"])).is_err());
        assert!(parse_args(&args(&["--bogus"])).is_err());
        assert!(parse_args(&args(&["--scan", "--bogus"])).is_err());
        assert!(parse_args(&args(&["--quarantine"])).is_err());
        assert!(parse_args(&args(&["--quarantine", "bogus"])).is_err());
        assert!(parse_args(&args(&["--quarantine", "restore"])).is_err());
        assert!(parse_args(&args(&["--quarantine", "delete"])).is_err());
        assert!(parse_args(&args(&["--quarantine", "list", "extra"])).is_err());
        assert!(parse_args(&args(&["--quarantine", "restore", "a", "b"])).is_err());
        assert!(parse_args(&args(&["--quarantine", "list", "--bogus"])).is_err());
        assert!(parse_args(&args(&["--apply-update", "x", "a", "b"])).is_err());
        assert!(parse_args(&args(&["--apply-update", "1", "a"])).is_err());
    }

    #[test]
    fn json_escaping_covers_special_characters() {
        assert_eq!(json_str("a\"b\\c\n\r\t"), "\"a\\\"b\\\\c\\n\\r\\t\"");
        assert_eq!(json_str("\u{1}"), "\"\\u0001\"");
        assert_eq!(json_opt_str(None), "null");
        assert_eq!(json_opt_str(Some("x")), "\"x\"");
    }
}
