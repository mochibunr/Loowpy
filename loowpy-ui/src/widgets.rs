use freya::elements::image::{image, AspectRatio, ImageCover, ImageHandle};
use freya::engine::prelude::SkImage;
use freya::prelude::*;

use crate::theme::*;

#[derive(PartialEq)]
pub struct ArtImage {
    pub bytes: &'static [u8],
    pub height: f32,
    pub radius: f32,
    pub cover: bool,
}

impl Component for ArtImage {
    fn render(&self) -> impl IntoElement {
        // Image decoding is component-scoped. Calling use_hook from an ordinary
        // helper function (especially from a list) violates Freya's hook rules.
        let bytes = self.bytes;
        let handle: Option<ImageHandle> = use_hook(move || {
            let data = freya::engine::prelude::SkData::new_copy(bytes);
            let image = SkImage::from_encoded(data)?;
            Some(ImageHandle::new(
                image,
                bytes::Bytes::copy_from_slice(bytes),
            ))
        });

        rect()
            .width(Size::fill())
            .height(Size::px(self.height))
            .corner_radius(self.radius)
            .maybe_child(handle.map(|handle| {
                image(handle)
                    .width(Size::fill())
                    .height(Size::fill())
                    .aspect_ratio(if self.cover { AspectRatio::Max } else { AspectRatio::Min })
                    .image_cover(ImageCover::Center)
                    .into_element()
            }))
    }
}

pub fn art_image(bytes: &'static [u8], height: f32, radius: f32) -> Element {
    ArtImage {
        bytes,
        height,
        radius,
        cover: false,
    }
    .into_element()
}

pub fn art_image_cover(bytes: &'static [u8], height: f32, radius: f32) -> Element {
    ArtImage {
        bytes,
        height,
        radius,
        cover: true,
    }
    .into_element()
}

pub struct ToggleSwitch {
    pub checked: bool,
    pub on_toggle: EventHandler<bool>,
}

impl PartialEq for ToggleSwitch {
    fn eq(&self, other: &Self) -> bool {
        self.checked == other.checked
    }
}

impl Component for ToggleSwitch {
    fn render(&self) -> impl IntoElement {
        let checked = self.checked;
        let on_toggle = self.on_toggle.clone();

        rect()
            .width(Size::px(44.))
            .height(Size::px(26.))
            .padding(Gaps::new_all(3.))
            .background(if checked { ACCENT } else { COMPONENT })
            .border(border())
            .corner_radius(13.)
            .cursor(CursorIcon::Pointer)
            .on_press(move |_| on_toggle.call(!checked))
            .child(
                rect()
                    .width(Size::px(18.))
                    .height(Size::px(18.))
                    .background(ON_ACCENT)
                    .corner_radius(9.)
                    .offset_x(if checked { 18. } else { 0. }),
            )
    }
}

pub fn toggle_switch(checked: bool, on_toggle: EventHandler<bool>) -> Element {
    ToggleSwitch { checked, on_toggle }.into_element()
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

#[derive(PartialEq)]
pub struct SearchField;

impl Component for SearchField {
    fn render(&self) -> impl IntoElement {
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
}

pub fn search_field() -> Element {
    SearchField.into_element()
}
