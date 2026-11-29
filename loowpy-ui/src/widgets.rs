use freya::prelude::*;
use freya::elements::image::{image, AspectRatio, ImageCover, ImageHandle};
use freya::engine::prelude::SkImage;

use crate::theme::*;

pub fn art_image(bytes: &'static [u8], height: f32, radius: f32) -> impl IntoElement {
    let handle: Option<ImageHandle> = use_hook(move || {
        let data = freya::engine::prelude::SkData::new_copy(bytes);
        let img = SkImage::from_encoded(data)?;
        Some(ImageHandle::new(img, bytes::Bytes::copy_from_slice(bytes)))
    });
    rect()
        .width(Size::fill())
        .height(Size::px(height))
        .corner_radius(radius)
        .maybe_child(handle.map(|h| {
            image(h)
                .width(Size::fill())
                .height(Size::fill())
                .aspect_ratio(AspectRatio::Max)
                .image_cover(ImageCover::Center)
                .into_element()
        }))
}

pub fn primary_button(text: &'static str, on_press: EventHandler<()>) -> impl IntoElement {
    rect()
        .height(Size::px(40.))
        .width(Size::px(120.))
        .center()
        .background(ACCENT)
        .corner_radius(10.)
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| on_press.call(()))
        .child(
            label()
                .text(text)
                .font_size(15.)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(ON_ACCENT),
        )
}

pub fn secondary_button(text: &'static str, on_press: EventHandler<()>) -> impl IntoElement {
    rect()
        .height(Size::px(40.))
        .width(Size::px(120.))
        .center()
        .background(COMPONENT)
        .border(border())
        .corner_radius(10.)
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| on_press.call(()))
        .child(
            label()
                .text(text)
                .font_size(15.)
                .font_weight(FontWeight::MEDIUM)
                .color(TEXT),
        )
}

pub fn pill(text: &'static str, active: bool, on_press: EventHandler<()>) -> impl IntoElement {
    rect()
        .height(Size::px(28.))
        .padding(Gaps::new_symmetric(10., 0.))
        .center()
        .background(if active { ACCENT } else { COMPONENT })
        .border(border())
        .corner_radius(14.)
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| on_press.call(()))
        .child(
            label()
                .text(text)
                .font_size(12.)
                .color(if active { ON_ACCENT } else { TEXT }),
        )
}

pub fn toggle(value: State<bool>) -> impl IntoElement {
    let mut value = value;
    let on = *value.read();
    rect()
        .width(Size::px(40.))
        .height(Size::px(22.))
        .padding(Gaps::new_all(3.))
        .background(if on { ACCENT } else { COMPONENT })
        .border(border())
        .corner_radius(11.)
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| value.toggle())
        .child(
            rect()
                .width(Size::px(16.))
                .height(Size::px(16.))
                .background(ON_ACCENT)
                .corner_radius(8.)
                .offset_x(if on { 18. } else { 0. }),
        )
}

pub fn search_field() -> impl IntoElement {
    let value = use_state(|| String::new());
    rect()
        .height(Size::px(38.))
        .width(Size::px(300.))
        .horizontal()
        .cross_align(Alignment::Center)
        .padding(Gaps::new(0., 14., 0., 14.))
        .background(COMPONENT)
        .border(border())
        .corner_radius(10.)
        .child(label().text("⌕").font_size(16.).color(SECONDARY))
        .child(
            Input::new(value)
                .background(COMPONENT)
                .color(TEXT)
                .placeholder_color(SECONDARY)
                .placeholder("Search for content")
                .width(Size::fill()),
        )
}
