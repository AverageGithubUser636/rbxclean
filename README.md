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
| **Network** | None — no telemetry, no downloads |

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
- **Splash and live progress** — a start-up splash with a loading bar, plus a work bar during scans and cleanup.
- **16 languages** — picked from your Windows language and switchable in the window.
- **Portable** — a single `.exe`; nothing is installed and only `rbxclean.log` is left behind.

## Quick start

1. Download `rbxclean.exe` from the [latest release](https://github.com/AverageGithubUser636/rbxclean/releases/latest).
2. Run it. It scans automatically and lists what it found.
3. Choose a level (or tick items by hand), press **Clean selected**, then confirm.
4. Optional: tick **All user profiles** to clean every account on the PC.

**Close Roblox** stops running Roblox processes; cleaning does it for you too.

From the command line: `rbxclean.exe /all` starts in all-profiles mode.

## What it removes

| Level | Removes |
|:---:|---|
| **1 Light** | Old client versions (the newest Player and Studio stay), client logs, downloads, resource caches (`rbx-storage`, `rbx-storage-sc`), update backups, installer leftovers, temporary capture storage, `Temp\Roblox`, crash dumps |
| **2 Medium** | Level 1 + client local data, client and global settings |
| **3 Full** | Level 2 + the whole Roblox folder (client, Studio, versions), registry keys (`ROBLOX Corporation`, `roblox*` protocols, uninstall entries), Start menu folder, desktop shortcuts, Startup shortcuts and `Run` entries; Program Files copies (needs administrator) |
| **4 Radical** | Level 3 + Roblox and Roblox Studio from the Microsoft Store (packages and data), Bloxstrap and Fishstrap and their startup shortcuts |

> **Your data is never ticked automatically:** Studio plugins, Studio autosaves and `Documents\Roblox` (your places and projects) are marked **YOUR DATA** and trigger an extra warning.

## Safety by design

- **No network access.** The program does not connect to the internet and has no telemetry.
- **Roblox-only paths.** It refuses paths that do not look Roblox-related and does not follow junctions or symbolic links.
- **Preview and confirmation.** Nothing is deleted until you press the button and confirm. Studio data triggers an extra warning.
- **Log.** Every action is written to `rbxclean.log` next to the exe.
- **No undo.** Deletion is permanent (no Recycle Bin) and registry keys are removed without a backup; Roblox recreates them on the next install.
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

The executable is not code-signed yet, and a small, new, unsigned tool that deletes files and registry keys looks suspicious to heuristics. The full source is in this repository, the program has no network code, and every release lists its SHA-256 in `SHA256SUMS` (`Get-FileHash .\rbxclean.exe -Algorithm SHA256` in PowerShell). You can also upload the file to VirusTotal to double-check it.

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
src/lib.rs         window bootstrap and application start-up
src/app.rs         GPUI interface (list, dialogs, progress)
src/lang_table.rs  generated string table (16 languages)
src/win.rs         Win32 API wrappers (registry, files, processes)
src/items.rs       target definitions per cleanup level
src/scan.rs        detection of existing traces
src/clean.rs       cleanup worker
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
