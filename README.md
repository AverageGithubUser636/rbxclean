<div align="center">

<img src="docs/images/icon-256.png" width="120" alt="Roblox Cleaner icon">

# Roblox Cleaner

**Portable Roblox leftovers cleaner for Windows 10/11.**  
See what Roblox left behind, choose what to remove, and reclaim the space.

[![Latest release](https://img.shields.io/github/v/release/AverageGithubUser636/rbxclean?style=flat-square)](https://github.com/AverageGithubUser636/rbxclean/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/AverageGithubUser636/rbxclean/total?style=flat-square)](https://github.com/AverageGithubUser636/rbxclean/releases)
[![License: MIT](https://img.shields.io/github/license/AverageGithubUser636/rbxclean?style=flat-square)](LICENSE)
![Windows 10 | 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square)
![Size](https://img.shields.io/badge/size-~6%20MB-brightgreen?style=flat-square)
![Languages](https://img.shields.io/badge/languages-16-blue?style=flat-square)

**[⬇ Download the latest release](https://github.com/AverageGithubUser636/rbxclean/releases/latest)** ·
[Quick start](#quick-start) ·
[Command line](#command-line) ·
[What it removes](#what-it-removes) ·
[Safety](#safety-by-design) ·
[FAQ](#faq) ·
[Build](#build-from-source) ·
[Русский](README.ru.md)

<img src="docs/images/screenshot-main.png" width="720" alt="Roblox Cleaner main window: list of Roblox leftovers with sizes and cleanup levels">

</div>

## Contents

- [At a glance](#at-a-glance)
- [Why Roblox Cleaner](#why-roblox-cleaner)
- [Features](#features)
- [Quick start](#quick-start)
- [Command line](#command-line)
- [What it removes](#what-it-removes)
- [Safety by design](#safety-by-design)
- [Resource usage](#resource-usage)
- [Screenshots](#screenshots)
- [Languages](#languages)
- [FAQ](#faq)
- [Build from source](#build-from-source)
- [Contributing](#contributing)
- [Credits](#credits)
- [Disclaimer](#disclaimer)
- [License](#license)

## At a glance

| | |
|---|---|
| **Cleanup levels** | 4 — Light, Medium, Full, Radical |
| **Languages** | 16, follows your Windows language |
| **Size** | ~6 MB, one portable `.exe` |
| **Requirements** | Windows 10/11 (x64), no installer |
| **Network** | Update check and optional verified update download (GitHub) — no telemetry |
| **Undo** | Quarantine manager with per-backup restore, delete and retention limits |

## Why Roblox Cleaner

Roblox leaves a lot behind: old client versions, a multi-gigabyte cache, logs, settings, registry keys, shortcuts and startup entries. Uninstalling does not remove all of it.

Roblox Cleaner finds those leftovers, shows each one with its size **before** anything is deleted, and removes only what you select.

## Features

- **Four cleanup levels** — from cache and logs to Microsoft Store packages and third-party launchers.
- **Preview first** — every item is listed with its size; tick or untick items one by one.
- **Your Studio work is protected** — plugins, autosaves and `Documents\Roblox` are never ticked automatically.
- **All user profiles** — clean every account on a shared PC; administrator rights are requested on demand.
- **Registry and startup** — removes Roblox keys, protocol handlers, uninstall entries and `Run`/`Startup` entries.
- **Bloxstrap and Fishstrap** — detected and cleaned at level 4.
- **Splash and live progress** — a start-up splash with a loading bar, plus a work bar with per-item file and byte details during scans and cleanup.
- **Undo with backup manager** — removed files, folders and registry entries go to a quarantine folder. The **Backups** screen lists every session with its date, item count and size, and can restore or delete individual sessions, clear all backups, prune old ones or open the folder. **Restore backup** still restores the newest one with one click.
- **Quarantine retention** — at start-up (and after `--clean`) sessions older than 30 days are removed and the folder is kept below 500 MB by dropping the oldest sessions; both limits are configurable in Settings (0 disables a limit) and the newest session is always kept.
- **Cancel anytime** — stop a running cleanup after the current item with **Cancel** or `Esc`.
- **Completion summary** — after a cleanup open the log or export a TXT + CSV summary.
- **Settings screen** — change the theme (dark, light or system), language, automatic update check, quarantine folder, retention limits and exclusions; changes are saved to `HKCU\Software\rbxclean`.
- **Exclusions** — list full paths to files or folders that must never be removed. They are skipped (shown greyed out as *excluded*) by both the window and the CLI; a folder exclusion protects its contents, and container items holding an excluded path are left untouched.
- **In-app updater** — when a newer GitHub release exists a banner appears. **Download** fetches `rbxclean.exe` and `SHA256SUMS`, verifies the SHA-256 checksum and enables **Restart & update**, which replaces the executable after exit and relaunches it.
- **Keyboard navigation** — `↑`/`↓` select, `Space` toggles, `Enter` cleans, `F5` rescans, `Esc` cancels, closes menus or goes back from Settings/Backups.
- **Command line** — `--scan`, `--clean --level N`, `--restore`, `--quarantine list|restore|delete|clear|prune` and stable `--json` output for scripting.
- **16 languages** — picked from your Windows language or the language picker / Settings; the choice is remembered.
- **Portable** — a single `.exe`; nothing is installed. It writes `rbxclean.log`, exported summaries, the backup folder (`%LOCALAPPDATA%\rbxclean\quarantine` or your custom folder) and its HKCU settings; update downloads go to `%TEMP%` and are verified before use.

## Quick start

1. Download `rbxclean.exe` from the [latest release](https://github.com/AverageGithubUser636/rbxclean/releases/latest).
2. Run it. It scans automatically and lists what it found.
3. Choose a level (or tick items by hand), press **Clean selected**, then confirm.
4. Optional: tick **All user profiles** to clean every account on the PC.
5. Changed your mind? Press **Restore backup** (or run `rbxclean --restore`) to put the newest backup back, or open **Backups** to pick a specific earlier session.
6. Use **Settings** to change the theme/language, auto update check, quarantine folder, retention limits and excluded paths.

**Close Roblox** stops running Roblox processes; cleaning does it for you too. Clicking **Run** with no selection does the same.

## Command line

The same `rbxclean.exe` works as a small console tool (English output, stable JSON). Running it without arguments, or with `/all`, opens the windowed app.

```text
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
```

- `--level N` is 1..4. For `--scan` it defaults to 4; `--clean` requires it.
- `--all` includes every user profile and needs administrator rights (exit code 3 otherwise).
- `--json` prints one JSON object on stdout, for example `{"version":"2.2.0","level":2,"all":false,"selected_items":4,"selected_bytes":123456,"items":[{"label":"...","path":"...","kind":"path","level":1,"danger":false,"selected":true,"excluded":false,"size_bytes":1234,"files":3}]}` for `--scan`, or `{"removed_items":...,"removed_bytes":...,"failed":...,"pending_reboot":...,"cancelled":...,"backup_dir":...,"log_path":...,"items":[...]}` for `--clean`.
- `--clean` never removes **danger** items (Studio data) or paths excluded in Settings, confirms nothing interactively, closes Roblox processes, uses the same quarantine folder as the window and applies the retention limits afterwards.
- `--restore` restores the newest quarantine backup.
- `--quarantine list` prints every backup with its session name, date, item count and size; `restore <name>` / `delete <name>` work on one session; `clear` removes all backups; `prune` applies the age/size limits from Settings. `--quarantine list --json` returns `{"version":...,"root":...,"sessions":[{"name":...,"path":...,"date":...,"size_bytes":...,"items":...}]}`; the other subcommands return a single JSON object describing what was restored, deleted or pruned (exit code 1 if a session is missing).

| Exit code | Meaning |
|:---:|---|
| 0 | Success |
| 1 | Failures, or nothing to restore |
| 2 | Invalid command line |
| 3 | Administrator rights required (`--all`) |

## What it removes

| Level | Removes |
|:---:|---|
| **1 Light** | Old client versions (the newest Player and Studio stay), client logs, downloads, resource caches (`rbx-storage`, `rbx-storage-sc`), update backups, installer leftovers, temporary capture storage, `Temp\Roblox`, crash dumps |
| **2 Medium** | Level 1 + client local data, client and global settings |
| **3 Full** | Level 2 + the whole Roblox folder (client, Studio, versions), registry keys (`ROBLOX Corporation`, `roblox*` protocols, uninstall entries), Start menu folder, desktop shortcuts, Startup shortcuts and `Run` entries; Program Files copies (needs administrator) |
| **4 Radical** | Level 3 + Roblox and Roblox Studio from the Microsoft Store (packages and data), Bloxstrap and Fishstrap and their startup shortcuts |

> **Your data is never ticked automatically:** Studio plugins, Studio autosaves and `Documents\Roblox` (your places and projects) are marked **YOUR DATA** and trigger an extra warning.

Store packages (level 4) are uninstalled with `Remove-AppxPackage`; they are **not** backed up and cannot be restored by Roblox Cleaner.

## Safety by design

- **Update check and verified updates.** At start-up (unless disabled in Settings) the app asks GitHub's public API for the latest release tag (a few KB) and shows a banner if a newer version exists. **Download** fetches the release `rbxclean.exe` and `SHA256SUMS` over HTTPS, verifies the SHA-256 checksum, and only then offers **Restart & update**. Nothing is uploaded, there is no telemetry, and everything works offline when updates are not downloaded.
- **Roblox-only paths.** It refuses paths that do not look Roblox-related and does not follow junctions or symbolic links.
- **Preview and confirmation.** Nothing is deleted until you press the button and confirm. Studio data triggers an extra warning.
- **Exclusions.** Paths added in Settings are never deleted: matching items are marked *excluded*, unchecked and cannot be selected, and the CLI skips them too. Relative paths and registry keys are not matched by filesystem exclusions.
- **Log and summary.** Every action is written to `rbxclean.log` next to the exe. The completion dialog can open it or export a TXT + CSV summary next to the exe.
- **Undo with quarantine.** Removed files and folders are moved into `%LOCALAPPDATA%\rbxclean\quarantine\<timestamp>` (or your custom folder) and registry keys/values are snapshotted there first. **Backups** lists every session and lets you restore or delete one, clear all, prune or open the folder; **Restore backup** / `--restore` restores the newest session. Store packages are removed permanently and cannot be restored. Retention limits (default: older than 30 days, keep below 500 MB, newest session always kept) run at start-up, after `--clean` and from the **Prune old** button.
- **Save your work first.** Running Roblox and Studio processes are closed without a save prompt.

## Resource usage

Measured on the release build (Windows 11, 16 logical CPU cores, 16 GB RAM) with a test profile containing 12,000 Roblox files (~24 MB). Percentages are the total across all logical processors, the same way Task Manager shows them; real numbers depend on the number of files, the disk and your GPU.

| State | CPU | GPU | RAM |
|---|---:|---:|---:|
| Window open, idle | ~0% (avg 0.06%) | 0% | ~57 MB (~0.4% of RAM) |
| Start-up scan (12,000 files, 24 MB) | peak ~16% for a fraction of a second | <0.2% | ~67 MB (~0.4% of RAM) |
| CLI `--scan` / `--clean` (same data set) | ~4–6% | — (no window) | ~12 MB (~0.1% of RAM) |

The interface renders on the GPU through GPUI but only repaints when something changes, so GPU usage stays near zero when idle and below 0.2% during a scan. Cleanup is mostly disk I/O: the CLI cleaned the 24 MB test set in about 0.1 s, and the window runs the same background file-moving code, keeping the process around its 60–85 MB range with low CPU and GPU under one percent.

## Screenshots

<div align="center">

| Confirmation before deleting |
|:---:|
| <img src="docs/images/screenshot-confirm.png" width="640" alt="Confirmation dialog showing the number of items and the space that will be freed"> |

| Русский | Deutsch |
|:---:|:---:|
| <img src="docs/images/screenshot-ru.png" alt="Russian interface"> | <img src="docs/images/screenshot-de.png" alt="German interface"> |

</div>

## Languages

English (default) · Русский · Polski · Deutsch · Español · Português (BR) · Français · Türkçe · 中文 · 日本語 · 한국어 · Italiano · Nederlands · Українська · Čeština · Magyar

The language follows your Windows display language and can be changed with the drop-down in the top-right corner or on the Settings screen; the choice is remembered. Translations have not been reviewed by native speakers, so corrections are very welcome — see [Contributing](#contributing).

## FAQ

<details>
<summary><b>Windows SmartScreen or my antivirus warns about the file. Is it safe?</b></summary>

The executable is not code-signed yet, and a small, new, unsigned tool that deletes files and registry keys looks suspicious to heuristics. The full source is in this repository, network access is limited to the update check against `api.github.com` and, if you click **Download** in the update banner, the release files from GitHub (verified against `SHA256SUMS` before use), removed items go to a local backup folder, and every release lists its SHA-256 in `SHA256SUMS` (`Get-FileHash .\rbxclean.exe -Algorithm SHA256` in PowerShell). You can also upload the file to VirusTotal to double-check it.

If SmartScreen blocks it: **More info → Run anyway**, but only for a file whose hash matches the release.
</details>

<details>
<summary><b>Will it delete my Roblox account, games or purchases?</b></summary>

No. Those live on Roblox servers. Only files on this PC are removed. After a deep cleanup you will have to reinstall Roblox and may have to sign in again.
</details>

<details>
<summary><b>Will it delete my Studio projects?</b></summary>

Not unless you tick them yourself. Plugins, autosaves and `Documents\Roblox` are marked **YOUR DATA**, never selected automatically, and trigger an extra warning.
</details>

<details>
<summary><b>Why does "All user profiles" need administrator rights?</b></summary>

Other users' files and registry hives are protected by Windows. The program asks to restart itself as administrator only when you tick that option.
</details>

<details>
<summary><b>Does it work with the Microsoft Store version, Bloxstrap and Fishstrap?</b></summary>

Yes, at level 4. Bloxstrap/Fishstrap folders and startup shortcuts are covered. The Microsoft Store packages have not been verified on a real system yet, and some less common paths are unconfirmed. Please [open an issue](https://github.com/AverageGithubUser636/rbxclean/issues/new/choose) with the log if something is missed.
</details>

<details>
<summary><b>Where is the log?</b></summary>

`rbxclean.log`, next to `rbxclean.exe`. If the exe sits in a read-only folder no log can be written, so run it from a writable folder (for example Downloads or the Desktop).
</details>

<details>
<summary><b>Where is the backup and how do I undo a cleanup?</b></summary>

Every cleanup creates `%LOCALAPPDATA%\rbxclean\quarantine\<timestamp>` containing the moved files and a manifest with snapshotted registry data. Press **Restore backup** in the app or run `rbxclean --restore` to restore the newest backup; the **Backups** screen (or `rbxclean --quarantine list`) shows all sessions so you can restore or delete a specific one, clear everything or prune old ones. Files are moved back and registry entries are recreated. Store packages removed at level 4 are not backed up. Backups older than 30 days are pruned automatically and the folder is kept below 500 MB (adjustable in Settings; the newest session is always kept), and you can set a custom folder in Settings or with `RBXCLEAN_QUARANTINE_DIR`.
</details>

<details>
<summary><b>Does it need an internet connection?</b></summary>

No. By default the only request is a best-effort HTTPS check at start-up to GitHub's `releases/latest` API for the update banner; you can turn it off in Settings. A download only happens if you click **Download** in the banner, and the file is discarded unless its SHA-256 matches the release checksum. If the connection fails, the app simply starts normally without a banner.
</details>

<details>
<summary><b>How does the in-app updater work?</b></summary>

The update banner downloads `rbxclean.exe` and `SHA256SUMS` from the GitHub release into `%TEMP%`, checks the file's SHA-256 against the checksum list and deletes it if it does not match. **Restart & update** copies the current executable to a temporary helper, exits the app, waits for the old process to end, replaces the executable next to where it was running and starts the new version. The folder containing `rbxclean.exe` must be writable; if it is not, use the release page link instead. Checks are done over HTTPS and no code signing is involved yet.
</details>

<details>
<summary><b>How do exclusions work?</b></summary>

Open **Settings**, type a full absolute path (for example `C:\Backups` or `C:\Users\Me\Documents\Roblox`) and press Enter or **Add**. Matching files/folders are never removed: the item is greyed out as *excluded*, unchecked and cannot be selected, and parent folder items that contain an excluded path are also excluded to keep it safe. Exclusions are stored in `HKCU\Software\rbxclean` and apply to the window, `--scan` and `--clean`. Relative paths are ignored and filesystem exclusions do not affect registry items.
</details>

<details>
<summary><b>Where are settings stored?</b></summary>

In the registry under `HKCU\Software\rbxclean` (language, auto update check, quarantine folder, retention days/MB, exclusions and theme). `RBXCLEAN_QUARANTINE_DIR` overrides the quarantine folder for the current process.
</details>

<details>
<summary><b>Can I use it from scripts?</b></summary>

Yes. `rbxclean --scan --json`, `rbxclean --clean --level 2 --json`, `rbxclean --restore --json` and `rbxclean --quarantine list|restore|delete|clear|prune --json` print one JSON object and return meaningful exit codes; see [Command line](#command-line). `--clean` never removes Studio data (danger items) or paths excluded in Settings; the JSON item objects include an `excluded` flag.
</details>

## Build from source

Requires the [Rust toolchain](https://rustup.rs/) (stable) and the Windows SDK (`rc.exe`, included with Visual Studio Build Tools) on Windows 10/11.

```powershell
cargo build --release
```

The binary is written to `target/release/rbxclean.exe`. Since version 2.0.0 the application is written in Rust with a [GPUI](https://www.gpui.rs/) interface.

| Task | Command |
|---|---|
| Run tests | `cargo test` |
| Lint | `cargo clippy --all-targets -- -D warnings` |
| Check formatting | `cargo fmt --all -- --check` |
| Regenerate translations (`src/lang_table.rs`) | `python tools/genlang.py src/lang_table.rs 16` |
| Regenerate the icon | `python tools/mkicon.py` (needs Pillow) |

### Project layout

```text
src/main.rs        binary entry point
src/lib.rs         CLI dispatch and GPUI window bootstrap
src/cli.rs         --scan / --clean / --restore / --quarantine command line and JSON output
src/app.rs         GPUI interface (list, dialogs, progress, settings, backups, updater)
src/lang_table.rs  generated string table (16 languages)
src/win.rs         Win32 API wrappers (registry, files, processes, console, HTTP)
src/items.rs       target definitions per cleanup level
src/scan.rs        detection of existing traces with detailed progress
src/clean.rs       cleanup worker (quarantine, cancellation, per-item records)
src/quarantine.rs  backup sessions, manifest, registry snapshots, restore, delete and prune
src/settings.rs    HKCU settings persistence and path exclusion matching
src/sha256.rs      pure Rust SHA-256 for update verification
src/report.rs      TXT / CSV summary export
src/theme.rs       light/dark/system palettes and saved theme preference
src/update.rs      GitHub update check, verified download and self-update helper
src/log.rs         rbxclean.log writer
src/profile.rs     Roblox profile discovery (all-profiles mode)
src/fsops.rs       deletion and directory size helpers
src/proc.rs        Roblox process lookup and termination
src/i18n.rs        localization and placeholder formatting
rbxclean.rc        icon and version info (rustc embeds its own app manifest)
rbxclean.manifest  reference manifest: asInvoker, Windows 10/11, DPI awareness
legacy/            archived C implementation (1.x)
tools/             translation and icon generators
docs/              release checklist, images
```

## Contributing

- **Translations:** edit the strings in `tools/genlang.py`, run it, rebuild, and open a pull request. Or just open a "Translation fix" issue.
- **Missed or wrongly removed items:** open a "Bug report" issue and attach the relevant part of `rbxclean.log`.

## Credits

Roblox Cleaner started as a C/WinAPI project by [Sidoyman](https://github.com/Sidoyman). This repository is a Rust/GPUI fork maintained by [AverageGithubUser636](https://github.com/AverageGithubUser636).

## Disclaimer

Roblox Cleaner is an unofficial community tool. It is **not affiliated with, authorized or endorsed by Roblox Corporation**. Roblox is a trademark of Roblox Corporation. Use at your own risk; see the [license](LICENSE).

## License

[MIT](LICENSE) © 2026 Sidoyman · Rust/GPUI fork maintained by AverageGithubUser636
