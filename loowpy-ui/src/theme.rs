use freya::prelude::*;

// PolyGlass Dark palette, matching OneLauncher's built-in dark theme.
pub const PAGE: Color = Color::from_rgb(17, 23, 28);
pub const PAGE_ELEVATED: Color = Color::from_rgb(21, 28, 34);
pub const CARD: Color = Color::from_rgb(26, 34, 41);
pub const COMPONENT: Color = Color::from_rgb(26, 34, 41);
pub const TEXT: Color = Color::from_rgb(213, 219, 255);
pub const SECONDARY: Color = Color::from_rgb(117, 120, 131);
pub const ACCENT: Color = Color::from_rgb(43, 75, 255);
pub const ACCENT_SOFT: Color = Color::from_rgb(75, 88, 255);
pub const ON_ACCENT: Color = Color::from_rgb(255, 255, 255);
pub const DANGER: Color = Color::from_rgb(255, 68, 68);
pub const NAVBAR_HEIGHT: f32 = 80.;
pub const RADIUS: f32 = 12.;
pub const RADIUS_LARGE: f32 = 18.;

pub fn border() -> Border {
    Border::new()
        .fill(Color::from_argb(26, 255, 255, 255))
        .width(1.)
        .alignment(BorderAlignment::Inner)
}

pub fn border_hover() -> Border {
    Border::new()
        .fill(Color::from_argb(42, 255, 255, 255))
        .width(1.)
        .alignment(BorderAlignment::Inner)
}

pub fn accent_border() -> Border {
    Border::new()
        .fill(ACCENT)
        .width(2.)
        .alignment(BorderAlignment::Inner)
}

/// Blend `base` toward `toward` by `amount` (0.0 - 1.0).
pub fn mix(base: Color, toward: Color, amount: f32) -> Color {
    let blend = |from: u8, to: u8| {
        (f32::from(from) + (f32::from(to) - f32::from(from)) * amount).round() as u8
    };
    Color::from_argb(
        base.a(),
        blend(base.r(), toward.r()),
        blend(base.g(), toward.g()),
        blend(base.b(), toward.b()),
    )
}

// Interaction-state colours, mixed the same way OneLauncher derives them.
pub fn accent_hover() -> Color {
    mix(ACCENT, Color::BLACK, 0.13)
}

pub fn accent_pressed() -> Color {
    mix(ACCENT, Color::WHITE, 0.06)
}

pub fn component_hover() -> Color {
    mix(COMPONENT, Color::WHITE, 0.05)
}

pub fn component_pressed() -> Color {
    mix(COMPONENT, Color::WHITE, 0.09)
}

pub fn text_hover() -> Color {
    mix(TEXT, Color::WHITE, 0.12)
}

pub fn ghost_overlay_hover() -> Color {
    Color::from_argb(28, 255, 255, 255)
}
