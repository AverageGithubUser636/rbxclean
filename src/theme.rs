//! Theme preference (system / light / dark) and the light/dark colour palettes.

use crate::lang_table::sid;
use crate::win::{self, RegKey, Root};
use windows::Win32::System::Registry::KEY_QUERY_VALUE;

const SETTINGS_KEY: &str = r"Software\rbxclean";
const THEME_VALUE: &str = "Theme";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "light" => ThemeMode::Light,
            "dark" => ThemeMode::Dark,
            _ => ThemeMode::System,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ThemeMode::System => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::System,
        }
    }

    pub fn label_id(self) -> usize {
        match self {
            ThemeMode::System => sid::THEME_SYSTEM,
            ThemeMode::Light => sid::THEME_LIGHT,
            ThemeMode::Dark => sid::THEME_DARK,
        }
    }

    /// Loads the saved preference; defaults to following the system theme.
    pub fn load() -> Self {
        let Some(key) = RegKey::open(Root::Hkcu, SETTINGS_KEY, KEY_QUERY_VALUE) else {
            return ThemeMode::System;
        };
        win::reg_query_string(key.raw(), THEME_VALUE)
            .map(|s| ThemeMode::parse(&s))
            .unwrap_or(ThemeMode::System)
    }

    pub fn save(self) {
        let _ = win::reg_set_string(Root::Hkcu, SETTINGS_KEY, THEME_VALUE, self.as_str());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub bg: u32,
    pub panel: u32,
    pub border: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub accent_hover: u32,
    pub on_accent: u32,
    pub select_bg: u32,
    pub row_hover: u32,
    pub danger: u32,
    pub track: u32,
    pub header_bg: u32,
    pub hover_bg: u32,
    pub check_border: u32,
    pub trigger_hover_border: u32,
    pub banner_bg: u32,
}

impl Palette {
    pub const LIGHT: Palette = Palette {
        bg: 0xf3f3f3,
        panel: 0xffffff,
        border: 0xd4d4d4,
        text: 0x1f1f1f,
        muted: 0x5f6368,
        accent: 0x1a73e8,
        accent_hover: 0x1765cc,
        on_accent: 0xffffff,
        select_bg: 0xe8f0fe,
        row_hover: 0xf1f5ff,
        danger: 0xb3261e,
        track: 0xe3e5e8,
        header_bg: 0xfafafa,
        hover_bg: 0xf0f0f0,
        check_border: 0x8c8c8c,
        trigger_hover_border: 0x9a9a9a,
        banner_bg: 0xe8f0fe,
    };

    pub const DARK: Palette = Palette {
        bg: 0x1b1c1e,
        panel: 0x25262a,
        border: 0x3a3c42,
        text: 0xf1f2f4,
        muted: 0xa8abb2,
        accent: 0x2563eb,
        accent_hover: 0x1d4ed8,
        on_accent: 0xffffff,
        select_bg: 0x2b3a55,
        row_hover: 0x2a3038,
        danger: 0xff7b72,
        track: 0x3a3c42,
        header_bg: 0x202124,
        hover_bg: 0x30333a,
        check_border: 0x6b6f78,
        trigger_hover_border: 0x7a7f89,
        banner_bg: 0x243a5e,
    };
}

/// Picks the palette for the saved theme mode and the current system appearance.
pub fn resolve_palette(mode: ThemeMode, appearance_dark: bool) -> Palette {
    match mode {
        ThemeMode::System => {
            if appearance_dark {
                Palette::DARK
            } else {
                Palette::LIGHT
            }
        }
        ThemeMode::Light => Palette::LIGHT,
        ThemeMode::Dark => Palette::DARK,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_mode_parsing_and_cycling() {
        assert_eq!(ThemeMode::parse("light"), ThemeMode::Light);
        assert_eq!(ThemeMode::parse("DARK"), ThemeMode::Dark);
        assert_eq!(ThemeMode::parse("anything"), ThemeMode::System);
        assert_eq!(ThemeMode::System.next(), ThemeMode::Light);
        assert_eq!(ThemeMode::Light.next(), ThemeMode::Dark);
        assert_eq!(ThemeMode::Dark.next(), ThemeMode::System);
        assert_eq!(ThemeMode::Dark.label_id(), sid::THEME_DARK);
    }

    #[test]
    fn palettes_have_distinct_backgrounds_and_text() {
        assert_ne!(Palette::LIGHT.bg, Palette::DARK.bg);
        assert_ne!(Palette::LIGHT.text, Palette::DARK.text);
        assert_eq!(Palette::LIGHT.on_accent, 0xffffff);
    }

    #[test]
    fn resolve_palette_follows_mode_and_system_appearance() {
        assert_eq!(resolve_palette(ThemeMode::System, false), Palette::LIGHT);
        assert_eq!(resolve_palette(ThemeMode::System, true), Palette::DARK);
        assert_eq!(resolve_palette(ThemeMode::Light, true), Palette::LIGHT);
        assert_eq!(resolve_palette(ThemeMode::Dark, false), Palette::DARK);
    }
}
