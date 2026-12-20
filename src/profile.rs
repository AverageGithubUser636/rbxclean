//! Windows user profiles and their registry hives (for the "All user profiles" mode).

use crate::win::{self, RegKey, Root};
use windows::Win32::System::Registry::{KEY_QUERY_VALUE, KEY_READ};

pub const MAX_PROF: usize = 12;

#[derive(Clone, Debug)]
pub struct Profile {
    pub dir: String,
    pub local: String,
    pub roam: String,
    pub temp: String,
    pub name: String,
    pub sid: String,
    /// Registry key prefix of the loaded NTUSER.DAT hive in HKEY_USERS ("" if unavailable).
    pub rpre: String,
    /// Registry key prefix of the loaded UsrClass.dat hive in HKEY_USERS ("" if unavailable).
    pub cpre: String,
    pub root: Root,
    pub cur: bool,
}

/// Loaded profiles plus the hives this process mounted for them. Hives are unloaded on drop.
pub struct ProfileSet {
    pub profiles: Vec<Profile>,
    loaded: Vec<String>,
}

impl Drop for ProfileSet {
    fn drop(&mut self) {
        for name in self.loaded.drain(..) {
            win::reg_unload_key(Root::Hku, &name);
        }
    }
}

impl ProfileSet {
    pub fn load(all: bool) -> Self {
        let mut set = ProfileSet {
            profiles: Vec::new(),
            loaded: Vec::new(),
        };
        set.profiles.push(Profile {
            dir: win::expand_env("%USERPROFILE%"),
            local: win::expand_env("%LOCALAPPDATA%"),
            roam: win::expand_env("%APPDATA%"),
            temp: win::expand_env("%TEMP%"),
            name: win::expand_env("%USERNAME%"),
            sid: String::new(),
            rpre: String::new(),
            cpre: String::new(),
            root: Root::Hkcu,
            cur: true,
        });
        if !all {
            return set;
        }
        win::enable_backup_privileges();
        let base = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList";
        let Some(k) = RegKey::open(Root::Hklm, base, KEY_READ) else {
            return set;
        };
        for sid in win::reg_enum_keys(k.raw()) {
            if !(sid.starts_with("S-1-5-21-") || sid.starts_with("S-1-12-1-")) {
                continue;
            }
            let Some(sk) = RegKey::open(Root::Hklm, &format!("{base}\\{sid}"), KEY_QUERY_VALUE)
            else {
                continue;
            };
            let Some(raw) = win::reg_query_string(sk.raw(), "ProfileImagePath") else {
                continue;
            };
            let t = win::expand_env(&raw);
            if win::path_attrs(&t).is_none() {
                continue;
            }
            if t.eq_ignore_ascii_case(&set.profiles[0].dir) {
                set.profiles[0].sid = sid;
                continue;
            }
            if set.profiles.len() >= MAX_PROF {
                break;
            }
            let idx = set.profiles.len();
            let local = format!("{t}\\AppData\\Local");
            let roam = format!("{t}\\AppData\\Roaming");
            let temp = format!("{local}\\Temp");
            let name = t.rsplit('\\').next().unwrap_or(&t).to_string();
            let rpre = set.hive_for(&sid, &format!("{t}\\NTUSER.DAT"), &format!("RbxTmp{idx}"));
            let cpre = set.hive_for(
                &format!("{sid}_Classes"),
                &format!("{local}\\Microsoft\\Windows\\UsrClass.dat"),
                &format!("RbxTmp{idx}C"),
            );
            set.profiles.push(Profile {
                dir: t,
                local,
                roam,
                temp,
                name,
                sid,
                rpre,
                cpre,
                root: Root::Hku,
                cur: false,
            });
        }
        set
    }

    /// Loads a hive under a temporary key name unless the user's key is already mounted.
    fn hive_for(&mut self, sid_or_name: &str, file: &str, tmpname: &str) -> String {
        if win::reg_key_exists(Root::Hku, sid_or_name) {
            return sid_or_name.to_string();
        }
        if win::reg_load_key(Root::Hku, tmpname, file) {
            self.loaded.push(tmpname.to_string());
            tmpname.to_string()
        } else {
            String::new()
        }
    }
}

/// Maps a registry template (`Software\...` relative to the user hive) to the actual key of `p`.
/// Returns None when the profile's hive is not available.
pub fn reg_path(tpl: &str, p: &Profile) -> Option<(Root, String)> {
    const CLASSES: &str = "Software\\Classes\\";
    if p.cur {
        return Some((Root::Hkcu, tpl.to_string()));
    }
    if let Some(rest) = tpl.strip_prefix(CLASSES) {
        if p.cpre.is_empty() {
            return None;
        }
        Some((Root::Hku, format!("{}\\{}", p.cpre, rest)))
    } else {
        if p.rpre.is_empty() {
            return None;
        }
        Some((Root::Hku, format!("{}\\{}", p.rpre, tpl)))
    }
}

const TOKENS: [&str; 4] = ["%LOCALAPPDATA%", "%APPDATA%", "%TEMP%", "%USERPROFILE%"];

/// Replaces the four profile environment tokens in a template with `p`'s directories.
pub fn subst(tpl: &str, p: &Profile) -> String {
    let mut out = String::with_capacity(tpl.len());
    let mut rest = tpl;
    while !rest.is_empty() {
        let mut hit = false;
        for (i, tok) in TOKENS.iter().enumerate() {
            if rest.len() >= tok.len()
                && rest.is_char_boundary(tok.len())
                && rest[..tok.len()].eq_ignore_ascii_case(tok)
            {
                let v = match i {
                    0 => &p.local,
                    1 => &p.roam,
                    2 => &p.temp,
                    _ => &p.dir,
                };
                out.push_str(v);
                rest = &rest[tok.len()..];
                hit = true;
                break;
            }
        }
        if !hit {
            let c = rest.chars().next().unwrap();
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(cur: bool) -> Profile {
        Profile {
            dir: r"C:\Users\bob".into(),
            local: r"C:\Users\bob\AppData\Local".into(),
            roam: r"C:\Users\bob\AppData\Roaming".into(),
            temp: r"C:\Users\bob\AppData\Local\Temp".into(),
            name: "bob".into(),
            sid: String::new(),
            rpre: if cur { String::new() } else { "RbxTmp1".into() },
            cpre: if cur {
                String::new()
            } else {
                "RbxTmp1C".into()
            },
            root: if cur { Root::Hkcu } else { Root::Hku },
            cur,
        }
    }

    #[test]
    fn substitutes_all_tokens_case_insensitively() {
        let p = profile(true);
        assert_eq!(
            subst(r"%LOCALAPPDATA%\Roblox\%temp%\%UserProfile%", &p),
            r"C:\Users\bob\AppData\Local\Roblox\C:\Users\bob\AppData\Local\Temp\C:\Users\bob"
        );
        assert_eq!(
            subst(r"%ProgramFiles%\Roblox", &p),
            r"%ProgramFiles%\Roblox"
        );
    }

    #[test]
    fn registry_paths_follow_the_profile_hive() {
        let cur = profile(true);
        assert_eq!(
            reg_path(r"Software\ROBLOX Corporation", &cur),
            Some((Root::Hkcu, r"Software\ROBLOX Corporation".into()))
        );
        let other = profile(false);
        assert_eq!(
            reg_path(r"Software\ROBLOX Corporation", &other),
            Some((Root::Hku, r"RbxTmp1\Software\ROBLOX Corporation".into()))
        );
        assert_eq!(
            reg_path(r"Software\Classes\roblox", &other),
            Some((Root::Hku, r"RbxTmp1C\roblox".into()))
        );
        let mut broken = profile(false);
        broken.rpre.clear();
        assert_eq!(reg_path(r"Software\ROBLOX Corporation", &broken), None);
    }
}
