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
| **Network** | Update check only (GitHub API) — no telemetry |
| **Undo** | Quarantine backup with one-click restore |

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
- **Undo with backup** — removed files, folders and registry entries go to a quarantine folder and can be restored with **Restore backup**.
- **Cancel anytime** — stop a running cleanup after the current item with **Cancel** or `Esc`.
- **Completion summary** — after a cleanup open the log or export a TXT + CSV summary.
- **Dark, light or system theme** — cycle the theme from the toolbar; the choice is remembered.
- **Update check** — shows a banner when a newer GitHub release exists; **Download** opens the release page.
- **Keyboard navigation** — `↑`/`↓` select, `Space` toggles, `Enter` cleans, `F5` rescans, `Esc` cancels or closes menus.
- **Command line** — `--scan`, `--clean --level N`, `--restore` and stable `--json` output for scripting.
- **16 languages** — picked from your Windows language and switchable in the window.
- **Portable** — a single `.exe`; nothing is installed. It only writes `rbxclean.log`, the summary files you export, and the backup folder in `%LOCALAPPDATA%\rbxclean\quarantine`.

## Quick start

1. Download `rbxclean.exe` from the [latest release](https://github.com/AverageGithubUser636/rbxclean/releases/latest).
2. Run it. It scans automatically and lists what it found.
3. Choose a level (or tick items by hand), press **Clean selected**, then confirm.
4. Optional: tick **All user profiles** to clean every account on the PC.
5. Changed your mind? Press **Restore backup** (or run `rbxclean --restore`) to put the newest backup back.

**Close Roblox** stops running Roblox processes; cleaning does it for you too. Clicking **Run** with no selection does the same.

## Command line

The same `rbxclean.exe` works as a small console tool (English output, stable JSON). Running it without arguments, or with `/all`, opens the windowed app.

```text
rbxclean                                  Start the windowed app
rbxclean /all                             Start the app for all user profiles
rbxclean --scan [--level N] [--all] [--json]
rbxclean --clean --level N [--all] [--json]
rbxclean --restore [--json]
rbxclean --help | --version
```

- `--level N` is 1..4. For `--scan` it defaults to 4; `--clean` requires it.
- `--all` includes every user profile and needs administrator rights (exit code 3 otherwise).
- `--json` prints one JSON object on stdout, for example `{"version":"2.0.0","level":2,"all":false,"selected_items":4,"selected_bytes":123456,"items":[{"label":"...","path":"...","kind":"path","level":1,"danger":false,"selected":true,"size_bytes":1234,"files":3}]}` for `--scan`, or `{"removed_items":...,"removed_bytes":...,"failed":...,"pending_reboot":...,"cancelled":...,"backup_dir":...,"log_path":...,"items":[...]}` for `--clean`.
- `--clean` never removes **danger** items (Studio data), confirms nothing interactively, closes Roblox processes and uses the same quarantine backup as the window.
- `--restore` restores the newest quarantine backup.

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

- **Update check only.** At start-up the app asks GitHub's public API for the latest release tag (a few KB) and shows a banner if a newer version exists; **Download** opens the release page. Nothing is uploaded, there is no telemetry, and everything works offline.
- **Roblox-only paths.** It refuses paths that do not look Roblox-related and does not follow junctions or symbolic links.
- **Preview and confirmation.** Nothing is deleted until you press the button and confirm. Studio data triggers an extra warning.
- **Log and summary.** Every action is written to `rbxclean.log` next to the exe. The completion dialog can open it or export a TXT + CSV summary next to the exe.
- **Undo with quarantine.** Removed files and folders are moved into `%LOCALAPPDATA%\rbxclean\quarantine\<timestamp>` and registry keys/values are snapshotted there first. **Restore backup** (or `--restore`) restores the newest backup. Store packages are removed permanently and cannot be restored. You can delete the quarantine folder at any time to free the space.
- **Save your work first.** Running Roblox and Studio processes are closed without a save prompt.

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

The language follows your Windows display language and can be changed with the drop-down in the top-right corner. Translations have not been reviewed by native speakers, so corrections are very welcome — see [Contributing](#contributing).

## FAQ

<details>
<summary><b>Windows SmartScreen or my antivirus warns about the file. Is it safe?</b></summary>

The executable is not code-signed yet, and a small, new, unsigned tool that deletes files and registry keys looks suspicious to heuristics. The full source is in this repository, the only network access is the update check against `api.github.com`, removed items go to a local backup folder, and every release lists its SHA-256 in `SHA256SUMS` (`Get-FileHash .\rbxclean.exe -Algorithm SHA256` in PowerShell). You can also upload the file to VirusTotal to double-check it.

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

Every cleanup creates `%LOCALAPPDATA%\rbxclean\quarantine\<timestamp>` containing the moved files and a manifest with snapshotted registry data. Press **Restore backup** in the app or run `rbxclean --restore` to restore the newest backup; files are moved back and registry entries are recreated. Store packages removed at level 4 are not backed up. Backups are kept until restored, and old quarantine folders can be deleted manually. Set `RBXCLEAN_QUARANTINE_DIR` to use a different backup location.
</details>

<details>
<summary><b>Does it need an internet connection?</b></summary>

No. The only network access is a best-effort HTTPS request at start-up to GitHub's `releases/latest` API for the update banner. If the connection fails, the app simply starts normally without a banner.
</details>

<details>
<summary><b>Can I use it from scripts?</b></summary>

Yes. `rbxclean --scan --json`, `rbxclean --clean --level 2 --json` and `rbxclean --restore --json` print one JSON object and return meaningful exit codes; see [Command line](#command-line). `--clean` never removes Studio data (danger items).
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
src/cli.rs         --scan / --clean / --restore command line and JSON output
src/app.rs         GPUI interface (list, dialogs, progress, theme, keyboard)
src/lang_table.rs  generated string table (16 languages)
src/win.rs         Win32 API wrappers (registry, files, processes, console, HTTP)
src/items.rs       target definitions per cleanup level
src/scan.rs        detection of existing traces with detailed progress
src/clean.rs       cleanup worker (quarantine, cancellation, per-item records)
src/quarantine.rs  backup folder, manifest, registry snapshots and restore
src/report.rs      TXT / CSV summary export
src/theme.rs       light/dark/system palettes and saved theme preference
src/update.rs      GitHub release update check and version comparison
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
