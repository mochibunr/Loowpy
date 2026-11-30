use std::borrow::Cow;

use freya::prelude::*;

/// Renders an embedded outline icon, recoloured to `color`.
///
/// The icons come from the Lucide set (ISC licence) and use
/// `stroke="currentColor"`, so the SvgViewer tint follows the theme.
pub fn icon(name: &'static str, size: f32, color: Color) -> impl IntoElement {
    let path: Cow<'static, str> = format!("icons/{name}.svg").into();
    SvgViewer::new((path, icon_bytes(name)))
        .show_loader(false)
        .width(Size::px(size))
        .height(Size::px(size))
        .color(color)
}

fn icon_bytes(name: &str) -> bytes::Bytes {
    bytes::Bytes::copy_from_slice(match name {
        "activity" => include_bytes!("../assets/icons/activity.svg"),
        "arrow-left" => include_bytes!("../assets/icons/arrow-left.svg"),
        "bell" => include_bytes!("../assets/icons/bell.svg"),
        "check" => include_bytes!("../assets/icons/check.svg"),
        "chevron-left" => include_bytes!("../assets/icons/chevron-left.svg"),
        "chevron-right" => include_bytes!("../assets/icons/chevron-right.svg"),
        "clock" => include_bytes!("../assets/icons/clock.svg"),
        "flag" => include_bytes!("../assets/icons/flag.svg"),
        "folder" => include_bytes!("../assets/icons/folder.svg"),
        "globe" => include_bytes!("../assets/icons/globe.svg"),
        "grid-3x3" => include_bytes!("../assets/icons/grid-3x3.svg"),
        "info" => include_bytes!("../assets/icons/info.svg"),
        "message-circle" => include_bytes!("../assets/icons/message-circle.svg"),
        "minus" => include_bytes!("../assets/icons/minus.svg"),
        "palette" => include_bytes!("../assets/icons/palette.svg"),
        "play" => include_bytes!("../assets/icons/play.svg"),
        "search" => include_bytes!("../assets/icons/search.svg"),
        "settings" => include_bytes!("../assets/icons/settings.svg"),
        "sliders-horizontal" => include_bytes!("../assets/icons/sliders-horizontal.svg"),
        "square" => include_bytes!("../assets/icons/square.svg"),
        "type" => include_bytes!("../assets/icons/type.svg"),
        "user" => include_bytes!("../assets/icons/user.svg"),
        "wrench" => include_bytes!("../assets/icons/wrench.svg"),
        "x" => include_bytes!("../assets/icons/x.svg"),
        _ => include_bytes!("../assets/icons/info.svg"),
    })
}
