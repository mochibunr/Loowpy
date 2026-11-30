use freya::prelude::*;

// Quiet, ocean-blue palette. Surfaces are separated by value, not gradients.
pub const PAGE: Color = Color::from_rgb(14, 20, 27);
pub const PAGE_ELEVATED: Color = Color::from_rgb(19, 28, 37);
pub const CARD: Color = Color::from_rgb(24, 35, 46);
pub const COMPONENT: Color = Color::from_rgb(31, 45, 58);
pub const TEXT: Color = Color::from_rgb(238, 243, 248);
pub const SECONDARY: Color = Color::from_rgb(148, 164, 178);
pub const ACCENT: Color = Color::from_rgb(55, 126, 194);
pub const ACCENT_SOFT: Color = Color::from_rgb(112, 166, 215);
pub const ON_ACCENT: Color = Color::from_rgb(255, 255, 255);

pub const TITLEBAR_HEIGHT: f32 = 46.;
pub const SIDEBAR_WIDTH: f32 = 216.;
pub const RADIUS: f32 = 10.;
pub const RADIUS_LARGE: f32 = 16.;

pub fn border() -> Border {
    Border::new()
        .fill(Color::from_rgb(43, 59, 73))
        .width(1.)
        .alignment(BorderAlignment::Inner)
}

pub fn accent_border() -> Border {
    Border::new()
        .fill(ACCENT)
        .width(1.5)
        .alignment(BorderAlignment::Inner)
}
