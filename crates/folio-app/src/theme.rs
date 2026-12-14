//! Folio palette and sizes. OWNED BY THE ORCHESTRATOR. Original look: warm paper + ink + one teal accent,
//! with a matching dark palette. The app follows the macOS appearance unless the user picks Light or Dark.
use gpui::{App, Hsla, Rgba, Window, WindowAppearance, rgb};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicU8, Ordering},
};

/// What the user chose on the home screen. `System` follows macOS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppearancePref {
    System,
    Light,
    Dark,
}

impl AppearancePref {
    pub const ALL: [AppearancePref; 3] = [Self::System, Self::Light, Self::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub(crate) fn parse(s: &str) -> Self {
        match s.trim() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }

    fn to_u8(self) -> u8 {
        match self {
            Self::System => 0,
            Self::Light => 1,
            Self::Dark => 2,
        }
    }

    fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Light,
            2 => Self::Dark,
            _ => Self::System,
        }
    }
}

static DARK: AtomicBool = AtomicBool::new(false);
static PREF: AtomicU8 = AtomicU8::new(0);
static PREF_LOADED: AtomicBool = AtomicBool::new(false);

pub fn is_dark() -> bool {
    DARK.load(Ordering::Relaxed)
}

fn pref_path() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("Folio")
            .join("appearance")
    })
}

pub fn pref() -> AppearancePref {
    if !PREF_LOADED.swap(true, Ordering::Relaxed) {
        let loaded = pref_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| AppearancePref::parse(&s))
            .unwrap_or(AppearancePref::System);
        PREF.store(loaded.to_u8(), Ordering::Relaxed);
    }
    AppearancePref::from_u8(PREF.load(Ordering::Relaxed))
}

/// Saves the choice and re-themes every window.
pub fn set_pref(pref: AppearancePref, window: &mut Window, cx: &mut App) {
    PREF_LOADED.store(true, Ordering::Relaxed);
    PREF.store(pref.to_u8(), Ordering::Relaxed);
    if let Some(path) = pref_path() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, pref.key());
    }
    sync(window, cx);
}

pub(crate) fn resolve_dark(pref: AppearancePref, system: WindowAppearance) -> bool {
    match pref {
        AppearancePref::Light => false,
        AppearancePref::Dark => true,
        AppearancePref::System => matches!(
            system,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ),
    }
}

/// Applies the current choice (or the window's system appearance) to Folio's palette and to
/// gpui-component's widgets. Call at startup and whenever macOS switches appearance.
pub fn sync(window: &mut Window, cx: &mut App) {
    let dark = resolve_dark(pref(), window.appearance());
    DARK.store(dark, Ordering::Relaxed);
    let mode = if dark {
        gpui_component::ThemeMode::Dark
    } else {
        gpui_component::ThemeMode::Light
    };
    gpui_component::Theme::change(mode, Some(window), cx);
    cx.refresh_windows();
}

fn pick(light: u32, dark: u32) -> Rgba {
    rgb(if is_dark() { dark } else { light })
}

pub fn bg() -> Rgba {
    pick(0xF6F4EF, 0x1B1C1F)
} // app background (paper / night)
pub fn surface() -> Rgba {
    pick(0xFFFFFF, 0x25272B)
} // cards, panels
pub fn surface_alt() -> Rgba {
    pick(0xEDEAE3, 0x2D2F34)
} // sidebars, toolbars
pub fn border() -> Rgba {
    pick(0xDDD8CE, 0x3C3F45)
}
pub fn ink() -> Rgba {
    pick(0x1F2328, 0xE9E7E2)
} // primary text
pub fn ink_muted() -> Rgba {
    pick(0x6B6F76, 0x9EA2A9)
}
pub fn accent() -> Rgba {
    pick(0x0F766E, 0x1F9E91)
} // teal
pub fn accent_soft() -> Rgba {
    pick(0xCCEDE8, 0x183D39)
}
pub fn danger() -> Rgba {
    pick(0xB42318, 0xF97066)
}
pub fn danger_soft() -> Rgba {
    pick(0xFFE9E7, 0x3D1F1C)
} // error banner background
pub fn canvas_bg() -> Rgba {
    pick(0x3A3D42, 0x141518)
} // behind pages in the editor
pub fn selection() -> Hsla {
    gpui::hsla(174. / 360., 0.77, 0.26, 0.9)
}

pub const RADIUS: f32 = 10.0;
pub const TOOLBAR_H: f32 = 48.0;
pub const SIDEBAR_W: f32 = 180.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_pref_follows_macos_appearance() {
        assert!(resolve_dark(AppearancePref::System, WindowAppearance::Dark));
        assert!(resolve_dark(AppearancePref::System, WindowAppearance::VibrantDark));
        assert!(!resolve_dark(AppearancePref::System, WindowAppearance::Light));
        assert!(!resolve_dark(AppearancePref::System, WindowAppearance::VibrantLight));
    }

    #[test]
    fn explicit_pref_overrides_macos_appearance() {
        assert!(resolve_dark(AppearancePref::Dark, WindowAppearance::Light));
        assert!(!resolve_dark(AppearancePref::Light, WindowAppearance::Dark));
    }

    #[test]
    fn pref_round_trips_and_defaults_to_system() {
        for p in AppearancePref::ALL {
            assert_eq!(AppearancePref::parse(p.key()), p);
        }
        assert_eq!(AppearancePref::parse(""), AppearancePref::System);
        assert_eq!(AppearancePref::parse("purple"), AppearancePref::System);
    }
}
