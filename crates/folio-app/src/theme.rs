//! Folio palette and sizes. OWNED BY THE ORCHESTRATOR. Original look: warm paper + ink + one teal accent.
use gpui::{Hsla, Rgba, rgb};

pub fn bg() -> Rgba {
    rgb(0xF6F4EF)
} // app background (paper)
pub fn surface() -> Rgba {
    rgb(0xFFFFFF)
} // cards, panels
pub fn surface_alt() -> Rgba {
    rgb(0xEDEAE3)
} // sidebars, toolbars
pub fn border() -> Rgba {
    rgb(0xDDD8CE)
}
pub fn ink() -> Rgba {
    rgb(0x1F2328)
} // primary text
pub fn ink_muted() -> Rgba {
    rgb(0x6B6F76)
}
pub fn accent() -> Rgba {
    rgb(0x0F766E)
} // teal
pub fn accent_soft() -> Rgba {
    rgb(0xCCEDE8)
}
pub fn danger() -> Rgba {
    rgb(0xB42318)
}
pub fn canvas_bg() -> Rgba {
    rgb(0x3A3D42)
} // behind pages in the editor
pub fn selection() -> Hsla {
    gpui::hsla(174. / 360., 0.77, 0.26, 0.9)
}

pub const RADIUS: f32 = 10.0;
pub const TOOLBAR_H: f32 = 48.0;
pub const SIDEBAR_W: f32 = 180.0;
