use freya::prelude::*;

// PolyGlass-inspired palette, adapted from OneLauncher's dark theme.
pub const PAGE: Color = Color::from_rgb(17, 23, 28);
pub const PAGE_ELEVATED: Color = Color::from_rgb(21, 28, 34);
pub const CARD: Color = Color::from_rgb(26, 34, 41);
pub const COMPONENT: Color = Color::from_rgb(26, 34, 41);
pub const TEXT: Color = Color::from_rgb(213, 219, 255);
pub const SECONDARY: Color = Color::from_rgb(117, 120, 131);
pub const ACCENT: Color = Color::from_rgb(43, 75, 255);
pub const ACCENT_SOFT: Color = Color::from_rgb(75, 88, 255);
pub const ON_ACCENT: Color = Color::from_rgb(255, 255, 255);
pub const NAVBAR_HEIGHT: f32 = 80.;
pub const RADIUS: f32 = 12.;
pub const RADIUS_LARGE: f32 = 18.;

pub fn border() -> Border {
    Border::new()
        .fill(Color::from_argb(26, 255, 255, 255))
        .width(1.)
        .alignment(BorderAlignment::Inner)
}

pub fn accent_border() -> Border {
    Border::new().fill(ACCENT).width(2.).alignment(BorderAlignment::Inner)
}

pub fn heading(size: f32) -> TextStyleData {
    let mut style = TextStyleData::default();
    style.font_size = Some(size.into());
    style.font_weight = Some(FontWeight::BOLD);
    style.color = Some(TEXT.into());
    style
}

pub fn subtitle(size: f32) -> TextStyleData {
    let mut style = TextStyleData::default();
    style.font_size = Some(size.into());
    style.color = Some(SECONDARY.into());
    style
}

/// A soft, game-like gradient used behind the home view in place of artwork.
pub fn hero_palette(index: usize) -> (Color, Color) {
    match index % 5 {
        0 => (
            Color::from_rgb(24, 52, 92),
            Color::from_rgb(78, 42, 110),
        ),
        1 => (
            Color::from_rgb(20, 66, 62),
            Color::from_rgb(38, 38, 92),
        ),
        2 => (
            Color::from_rgb(72, 30, 54),
            Color::from_rgb(22, 44, 84),
        ),
        3 => (
            Color::from_rgb(62, 54, 24),
            Color::from_rgb(28, 48, 62),
        ),
        _ => (
            Color::from_rgb(28, 40, 78),
            Color::from_rgb(66, 28, 74),
        ),
    }
}
