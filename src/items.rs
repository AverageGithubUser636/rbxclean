//! The table of cleanup targets (what can be removed) and its construction.

use crate::i18n::{self, Arg};
use crate::lang_table::sid;
use crate::profile::{Profile, ProfileSet, reg_path, subst};
use crate::util;
use crate::win::{self, RegKey, Root};
use windows::Win32::System::Registry::{KEY_QUERY_VALUE, REG_EXPAND_SZ, REG_SZ};
use windows::Win32::UI::Shell::{CSIDL_DESKTOPDIRECTORY, CSIDL_PERSONAL};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Path,
    Glob,
    Reg,
    Store,
    Run,
    OldVer,
}

/// Localized label of a row. Rendered on demand so switching language needs no rebuild.
#[derive(Clone, Debug)]
pub enum Label {
    /// Plain string-table id.
    Text(usize),
    /// String-table id with one `%1` argument.
    Arg1(usize, String),
    /// PFOLD / PFALL: `%1` directory name, `%2` optional administrator suffix.
    ProgramFiles { id: usize, dir: String, admin: bool },
    /// Startup registry value: hive label, value name, data, optional administrator suffix.
    Run {
        hive: String,
        name: String,
        data: String,
        admin: bool,
    },
}

impl Label {
    pub fn text(&self, lang: usize) -> String {
        match self {
            Label::Text(id) => i18n::t(lang, *id).to_string(),
            Label::Arg1(id, a) => i18n::tf(lang, *id, &[Arg::S(a)]),
            Label::ProgramFiles { id, dir, admin } => {
                let suffix = if *admin {
                    i18n::t(lang, sid::ADMIN)
                } else {
                    ""
                };
                i18n::tf(lang, *id, &[Arg::S(dir), Arg::S(suffix)])
            }
            Label::Run {
                hive,
                name,
                data,
                admin,
            } => {
                let suffix = if *admin {
                    i18n::t(lang, sid::ADMIN)
                } else {
                    ""
                };
                i18n::tf(
                    lang,
                    sid::RUN,
                    &[Arg::S(hive), Arg::S(name), Arg::S(data), Arg::S(suffix)],
                )
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub kind: Kind,
    pub level: u8,
    pub danger: bool,
    pub found: bool,
    pub checked: bool,
    /// True when the user excluded this path in the settings; never cleaned.
    pub excluded: bool,
    pub label: Label,
    /// Top-level child names of a directory that must be kept, separated by `|`.
    pub keep: Option<&'static str>,
    /// Full path, glob mask, or registry key path.
    pub path: String,
    pub size: u64,
    /// Number of files discovered by the last scan (for detailed progress/reports).
    pub files: u64,
    pub root: Root,
    /// For `Kind::Run`: the name of the registry value to delete.
    pub run_value: Option<String>,
    /// Index into `ProfileSet::profiles`, or `None` for system-wide entries.
    pub profile: Option<usize>,
}

impl Item {
    pub fn label(&self, lang: usize) -> String {
        self.label.text(lang)
    }
}

/// All targets for one scan plus the profiles (and mounted hives) they belong to.
pub struct TargetSet {
    pub profiles: ProfileSet,
    pub items: Vec<Item>,
}

type ProfRef<'a> = Option<(usize, &'a Profile)>;

#[allow(clippy::too_many_arguments)]
fn add(
    items: &mut Vec<Item>,
    prof: ProfRef<'_>,
    kind: Kind,
    level: u8,
    danger: bool,
    label: Label,
    tpl: &str,
    keep: Option<&'static str>,
) {
    let (root, path) = match kind {
        Kind::Reg => {
            let Some((_, p)) = prof else { return };
            let Some((root, path)) = reg_path(tpl, p) else {
                return;
            };
            (root, path)
        }
        Kind::Run => match prof {
            Some((_, p)) => {
                let Some((root, path)) = reg_path(tpl, p) else {
                    return;
                };
                (root, path)
            }
            None => (Root::Hklm, tpl.to_string()),
        },
        _ => match prof {
            Some((_, p)) => (p.root, subst(tpl, p)),
            None => (Root::Hklm, win::expand_env(tpl)),
        },
    };
    items.push(Item {
        kind,
        level,
        danger,
        found: false,
        checked: false,
        excluded: false,
        label,
        keep,
        path,
        size: 0,
        files: 0,
        root,
        run_value: None,
        profile: prof.map(|(i, _)| i),
    });
}

#[allow(clippy::too_many_arguments)]
fn add_text(
    items: &mut Vec<Item>,
    prof: ProfRef<'_>,
    kind: Kind,
    level: u8,
    danger: bool,
    id: usize,
    tpl: &str,
    keep: Option<&'static str>,
) {
    add(items, prof, kind, level, danger, Label::Text(id), tpl, keep);
}

#[allow(clippy::too_many_arguments)]
fn add_arg1(
    items: &mut Vec<Item>,
    prof: ProfRef<'_>,
    kind: Kind,
    level: u8,
    danger: bool,
    id: usize,
    arg: &str,
    tpl: &str,
    keep: Option<&'static str>,
) {
    add(
        items,
        prof,
        kind,
        level,
        danger,
        Label::Arg1(id, arg.to_string()),
        tpl,
        keep,
    );
}

#[allow(clippy::too_many_arguments)]
fn add_pf(
    items: &mut Vec<Item>,
    prof: ProfRef<'_>,
    kind: Kind,
    level: u8,
    danger: bool,
    id: usize,
    dir: &str,
    admin: bool,
    tpl: &str,
    keep: Option<&'static str>,
) {
    add(
        items,
        prof,
        kind,
        level,
        danger,
        Label::ProgramFiles {
            id,
            dir: dir.to_string(),
            admin,
        },
        tpl,
        keep,
    );
}

/// Adds Run/RunOnce registry values that point to Roblox/Bloxstrap/Fishstrap.
fn add_run(
    items: &mut Vec<Item>,
    profiles: &ProfileSet,
    profile: Option<usize>,
    machine: bool,
    tpl: &str,
    hname: &str,
) {
    let (root, path) = if machine {
        (Root::Hklm, tpl.to_string())
    } else {
        let Some(idx) = profile else { return };
        let Some((root, path)) = reg_path(tpl, &profiles.profiles[idx]) else {
            return;
        };
        (root, path)
    };
    let Some(key) = RegKey::open(root, &path, KEY_QUERY_VALUE) else {
        return;
    };
    for v in win::reg_enum_values(key.raw()) {
        if v.ty != REG_SZ && v.ty != REG_EXPAND_SZ {
            continue;
        }
        let data = v.as_string();
        let interesting = util::contains_ignore_ascii_case(&data, "roblox")
            || util::contains_ignore_ascii_case(&data, "bloxstrap")
            || util::contains_ignore_ascii_case(&data, "fishstrap")
            || util::contains_ignore_ascii_case(&v.name, "roblox");
        if !interesting {
            continue;
        }
        let label = Label::Run {
            hive: hname.to_string(),
            name: v.name.clone(),
            data,
            admin: machine,
        };
        let mut item = Item {
            kind: Kind::Run,
            level: 3,
            danger: false,
            found: false,
            checked: false,
            excluded: false,
            label,
            keep: None,
            path: path.clone(),
            size: 0,
            files: 0,
            root,
            run_value: Some(v.name),
            profile,
        };
        // Keep the same construction path as other items (path already resolved).
        item.found = false;
        items.push(item);
    }
}

/// Adds a `Kind::Store` item for every directory in `<local>\Packages` matching `pattern`.
fn add_store_packages(items: &mut Vec<Item>, prof: ProfRef<'_>, pattern: &str, label_id: usize) {
    let Some((_, p)) = prof else { return };
    let base = format!(r"{}\Packages", p.local);
    let pat = format!("{base}\\{pattern}");
    for fd in win::find_files(&pat, false) {
        if !fd.is_dir() {
            continue;
        }
        let d = format!("{base}\\{}", fd.name);
        add_text(items, prof, Kind::Store, 4, false, label_id, &d, None);
    }
}

fn build_profile(items: &mut Vec<Item>, profiles: &ProfileSet, idx: usize) {
    let p = &profiles.profiles[idx];
    let prof = Some((idx, p));

    // Level 1: cache, logs, temporary files.
    add_text(
        items,
        prof,
        Kind::OldVer,
        1,
        false,
        sid::OLDVER,
        r"%LOCALAPPDATA%\Roblox\Versions",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        1,
        false,
        sid::LOGS,
        r"%LOCALAPPDATA%\Roblox\logs",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        1,
        false,
        sid::DOWNLOADS,
        r"%LOCALAPPDATA%\Roblox\Downloads",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        1,
        false,
        sid::CACHE,
        r"%LOCALAPPDATA%\Roblox\rbx-storage",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Glob,
        1,
        false,
        sid::CACHEDB,
        r"%LOCALAPPDATA%\Roblox\rbx-storage.*",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        1,
        false,
        sid::STORAGE_SC,
        r"%LOCALAPPDATA%\Roblox\rbx-storage-sc",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        1,
        false,
        sid::OTA_BACKUPS,
        r"%LOCALAPPDATA%\Roblox\OTAPatchBackups",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        1,
        false,
        sid::INSTALLER_TMP,
        r"%LOCALAPPDATA%\Roblox\RobloxPlayerInstaller",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        1,
        false,
        sid::CAPTURE_TMP,
        r"%LOCALAPPDATA%\Roblox\tmp-capture-storage",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        1,
        false,
        sid::TEMP,
        r"%TEMP%\Roblox",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Glob,
        1,
        false,
        sid::DUMPS,
        r"%LOCALAPPDATA%\CrashDumps\Roblox*.dmp",
        None,
    );

    // Level 2: settings and local client data.
    add_text(
        items,
        prof,
        Kind::Path,
        2,
        false,
        sid::LOCALSTORE,
        r"%LOCALAPPDATA%\Roblox\LocalStorage",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        2,
        false,
        sid::CLIENTSET,
        r"%LOCALAPPDATA%\Roblox\ClientSettings",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Glob,
        2,
        false,
        sid::GBS,
        r"%LOCALAPPDATA%\Roblox\GlobalBasicSettings_*.xml",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Glob,
        2,
        false,
        sid::GS,
        r"%LOCALAPPDATA%\Roblox\GlobalSettings_*.xml",
        None,
    );

    // Your Studio data: never checked automatically.
    add_text(
        items,
        prof,
        Kind::Path,
        4,
        true,
        sid::PLUGINS,
        r"%LOCALAPPDATA%\Roblox\Plugins",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        4,
        true,
        sid::AUTOSAVES,
        r"%LOCALAPPDATA%\Roblox\Autosaves",
        None,
    );
    if p.cur {
        if let Some(doc) = win::shell_folder(CSIDL_PERSONAL) {
            let t = format!("{doc}\\Roblox");
            add_text(items, prof, Kind::Path, 4, true, sid::DOCS, &t, None);
        }
    } else {
        add_text(
            items,
            prof,
            Kind::Path,
            4,
            true,
            sid::DOCS,
            r"%USERPROFILE%\Documents\Roblox",
            None,
        );
        add_text(
            items,
            prof,
            Kind::Path,
            4,
            true,
            sid::DOCS_OD,
            r"%USERPROFILE%\OneDrive\Documents\Roblox",
            None,
        );
    }

    // Level 3: client, Studio, registry, shortcuts.
    add_text(
        items,
        prof,
        Kind::Path,
        3,
        false,
        sid::ROOTDIR,
        r"%LOCALAPPDATA%\Roblox",
        Some("Plugins|Autosaves"),
    );
    add_arg1(
        items,
        prof,
        Kind::Reg,
        3,
        false,
        sid::REG,
        "ROBLOX Corporation",
        r"Software\ROBLOX Corporation",
        None,
    );
    for prot in [
        "roblox",
        "roblox-player",
        "roblox-studio",
        "roblox-studio-auth",
    ] {
        let t = format!(r"Software\Classes\{prot}");
        add_arg1(
            items,
            prof,
            Kind::Reg,
            3,
            false,
            sid::REG_PROTO,
            prot,
            &t,
            None,
        );
    }
    add_arg1(
        items,
        prof,
        Kind::Reg,
        3,
        false,
        sid::REG_UNINST,
        "Player",
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\roblox-player",
        None,
    );
    add_arg1(
        items,
        prof,
        Kind::Reg,
        3,
        false,
        sid::REG_UNINST,
        "Studio",
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\roblox-studio",
        None,
    );
    add_text(
        items,
        prof,
        Kind::Path,
        3,
        false,
        sid::STARTMENU,
        r"%APPDATA%\Microsoft\Windows\Start Menu\Programs\Roblox",
        None,
    );
    if p.cur {
        if let Some(desk) = win::shell_folder(CSIDL_DESKTOPDIRECTORY) {
            let t = format!("{desk}\\Roblox Player.lnk");
            add_arg1(
                items,
                prof,
                Kind::Path,
                3,
                false,
                sid::DESK,
                "Roblox Player",
                &t,
                None,
            );
            let t = format!("{desk}\\Roblox Studio.lnk");
            add_arg1(
                items,
                prof,
                Kind::Path,
                3,
                false,
                sid::DESK,
                "Roblox Studio",
                &t,
                None,
            );
        }
    } else {
        add_arg1(
            items,
            prof,
            Kind::Path,
            3,
            false,
            sid::DESK,
            "Roblox Player",
            r"%USERPROFILE%\Desktop\Roblox Player.lnk",
            None,
        );
        add_arg1(
            items,
            prof,
            Kind::Path,
            3,
            false,
            sid::DESK,
            "Roblox Studio",
            r"%USERPROFILE%\Desktop\Roblox Studio.lnk",
            None,
        );
        add_arg1(
            items,
            prof,
            Kind::Path,
            3,
            false,
            sid::DESK_OD,
            "Roblox Player",
            r"%USERPROFILE%\OneDrive\Desktop\Roblox Player.lnk",
            None,
        );
        add_arg1(
            items,
            prof,
            Kind::Path,
            3,
            false,
            sid::DESK_OD,
            "Roblox Studio",
            r"%USERPROFILE%\OneDrive\Desktop\Roblox Studio.lnk",
            None,
        );
    }
    add_text(
        items,
        prof,
        Kind::Glob,
        3,
        false,
        sid::STARTUP_LNK,
        r"%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\*Roblox*.lnk",
        None,
    );
    add_run(
        items,
        profiles,
        Some(idx),
        false,
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        "Run",
    );
    add_run(
        items,
        profiles,
        Some(idx),
        false,
        r"Software\Microsoft\Windows\CurrentVersion\RunOnce",
        "RunOnce",
    );

    // Level 4: Microsoft Store versions and third-party launchers.
    add_store_packages(items, prof, "ROBLOXCORPORATION.ROBLOX_*", sid::STORE);
    add_store_packages(
        items,
        prof,
        "ROBLOXCORPORATION.ROBLOXSTUDIO_*",
        sid::STORE_STUDIO,
    );
    add_arg1(
        items,
        prof,
        Kind::Path,
        4,
        false,
        sid::LAUNCHER,
        "Bloxstrap",
        r"%LOCALAPPDATA%\Bloxstrap",
        None,
    );
    add_arg1(
        items,
        prof,
        Kind::Path,
        4,
        false,
        sid::LAUNCHER,
        "Fishstrap",
        r"%LOCALAPPDATA%\Fishstrap",
        None,
    );
    add_arg1(
        items,
        prof,
        Kind::Glob,
        4,
        false,
        sid::STARTUP_STRAP,
        "Bloxstrap",
        r"%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\Bloxstrap*.lnk",
        None,
    );
    add_arg1(
        items,
        prof,
        Kind::Glob,
        4,
        false,
        sid::STARTUP_STRAP,
        "Fishstrap",
        r"%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\Fishstrap*.lnk",
        None,
    );
}

fn build_system(items: &mut Vec<Item>, profiles: &ProfileSet) {
    add_pf(
        items,
        None,
        Kind::OldVer,
        1,
        false,
        sid::PFOLD,
        "Program Files (x86)",
        true,
        r"%ProgramFiles(x86)%\Roblox\Versions",
        None,
    );
    add_pf(
        items,
        None,
        Kind::OldVer,
        1,
        false,
        sid::PFOLD,
        "Program Files",
        true,
        r"%ProgramFiles%\Roblox\Versions",
        None,
    );
    add_pf(
        items,
        None,
        Kind::Path,
        3,
        false,
        sid::PFALL,
        "Program Files (x86)",
        true,
        r"%ProgramFiles(x86)%\Roblox",
        None,
    );
    add_pf(
        items,
        None,
        Kind::Path,
        3,
        false,
        sid::PFALL,
        "Program Files",
        true,
        r"%ProgramFiles%\Roblox",
        None,
    );
    add_run(
        items,
        profiles,
        None,
        true,
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        "HKLM Run",
    );
    add_run(
        items,
        profiles,
        None,
        true,
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
        "HKLM Run x86",
    );
    add_run(
        items,
        profiles,
        None,
        true,
        r"Software\Microsoft\Windows\CurrentVersion\RunOnce",
        "HKLM RunOnce",
    );
}

/// Builds the complete target table for the current user or for every profile (`all`).
pub fn build_targets(all: bool) -> TargetSet {
    let profiles = ProfileSet::load(all);
    let mut items = Vec::new();
    for idx in 0..profiles.profiles.len() {
        build_profile(&mut items, &profiles, idx);
    }
    build_system(&mut items, &profiles);
    TargetSet { profiles, items }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{self, TempDir};
    use crate::win::Root;

    #[test]
    fn build_targets_includes_new_cleanup_items() {
        let set = build_targets(false);
        let local = win::expand_env("%LOCALAPPDATA%");
        for (label_id, dir) in [
            (sid::STORAGE_SC, "rbx-storage-sc"),
            (sid::OTA_BACKUPS, "OTAPatchBackups"),
            (sid::INSTALLER_TMP, "RobloxPlayerInstaller"),
            (sid::CAPTURE_TMP, "tmp-capture-storage"),
        ] {
            let path = format!("{local}\\Roblox\\{dir}");
            let it = set
                .items
                .iter()
                .find(|it| it.kind == Kind::Path && it.path.eq_ignore_ascii_case(&path))
                .unwrap_or_else(|| panic!("missing cleanup target {dir}"));
            assert_eq!(it.level, 1);
            assert!(!it.danger);
            assert!(!it.found);
            assert!(!it.checked);
            assert_eq!(it.keep, None);
            assert_eq!(it.profile, Some(0));
            assert_eq!(it.label(0), i18n::t(0, label_id));
            assert_eq!(it.label(15), i18n::t(15, label_id));
        }

        let root_path = format!("{local}\\Roblox");
        let root_idx = set
            .items
            .iter()
            .position(|it| {
                it.kind == Kind::Path && it.level == 3 && it.path.eq_ignore_ascii_case(&root_path)
            })
            .expect("missing Roblox root directory item");
        let root = &set.items[root_idx];
        assert_eq!(root.keep, Some("Plugins|Autosaves"));
        assert_eq!(root.label(0), i18n::t(0, sid::ROOTDIR));

        let child_idx = set
            .items
            .iter()
            .position(|it| it.path.ends_with("\\OTAPatchBackups"))
            .expect("missing OTA backups item");
        let mut items = set.items.clone();
        items[root_idx].found = true;
        items[root_idx].checked = true;
        items[child_idx].found = true;
        items[child_idx].checked = true;
        assert!(crate::scan::covered(&items, child_idx));

        for it in &set.items {
            assert!(!it.label(0).is_empty());
            assert!(!it.label(15).is_empty());
        }
    }

    fn test_profile(local: &str) -> Profile {
        Profile {
            dir: r"C:\Users\test".into(),
            local: local.into(),
            roam: r"C:\Users\test\AppData\Roaming".into(),
            temp: r"C:\Users\test\AppData\Local\Temp".into(),
            name: "test".into(),
            sid: String::new(),
            rpre: String::new(),
            cpre: String::new(),
            root: Root::Hkcu,
            cur: true,
        }
    }

    #[test]
    fn store_package_discovery_splits_roblox_and_studio() {
        let root = TempDir::new("items_store");
        let packages = root.join("Packages");
        let roblox = packages.join("ROBLOXCORPORATION.ROBLOX_55nm5eh3cm0pr");
        let studio = packages.join("ROBLOXCORPORATION.ROBLOXSTUDIO_55nm5eh3cm0pr");
        let other = packages.join("OtherPublisher.Other_abc");
        for d in [&roblox, &studio, &other] {
            std::fs::create_dir_all(d).unwrap();
        }
        testutil::write_file(&packages.join("ROBLOXCORPORATION.ROBLOX_file"), 10);

        let p = test_profile(&root.str());
        let prof = Some((0, &p));

        let mut roblox_items = Vec::new();
        add_store_packages(
            &mut roblox_items,
            prof,
            "ROBLOXCORPORATION.ROBLOX_*",
            sid::STORE,
        );
        assert_eq!(roblox_items.len(), 1);
        let it = &roblox_items[0];
        assert_eq!(it.kind, Kind::Store);
        assert_eq!(it.level, 4);
        assert!(!it.danger);
        assert_eq!(it.path, roblox.to_string_lossy().into_owned());
        assert_eq!(it.label(0), i18n::t(0, sid::STORE));

        let mut studio_items = Vec::new();
        add_store_packages(
            &mut studio_items,
            prof,
            "ROBLOXCORPORATION.ROBLOXSTUDIO_*",
            sid::STORE_STUDIO,
        );
        assert_eq!(studio_items.len(), 1);
        let it = &studio_items[0];
        assert_eq!(it.kind, Kind::Store);
        assert_eq!(it.level, 4);
        assert!(!it.danger);
        assert_eq!(it.path, studio.to_string_lossy().into_owned());
        assert_eq!(it.label(0), i18n::t(0, sid::STORE_STUDIO));
    }
}
