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
        let bytes = self.bytes;
        let cover = self.cover;
        let handle: Option<ImageHandle> = use_hook(move || {
            let data = freya::engine::prelude::SkData::new_copy(bytes);
            let decoded = SkImage::from_encoded(data)?;
            Some(ImageHandle::new(
                decoded,
                bytes::Bytes::copy_from_slice(bytes),
            ))
        });

        let rendered_image = handle.map(|handle| {
            if cover {
                image(handle)
                    .width(Size::fill())
                    .height(Size::fill())
                    .aspect_ratio(AspectRatio::Max)
                    .image_cover(ImageCover::Center)
                    .into_element()
            } else {
                // Do not apply ImageCover here: it crops the source to fill the box.
                // Min keeps the complete source visible without distorting its ratio.
                image(handle)
                    .width(Size::fill())
                    .height(Size::fill())
                    .aspect_ratio(AspectRatio::Min)
                    .into_element()
            }
        });

        rect()
            .width(Size::fill())
            .height(Size::px(self.height))
            .background(COMPONENT)
            .corner_radius(self.radius)
            .center()
            .maybe_child(rendered_image)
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

pub fn primary_button(text: &'static str, on_press: EventHandler<()>) -> impl IntoElement {
    rect()
        .height(Size::px(42.))
        .width(Size::px(164.))
        .center()
        .background(ACCENT)
        .corner_radius(9.)
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| on_press.call(()))
        .child(
            label()
                .text(text)
                .font_size(13.)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(ON_ACCENT),
        )
}

pub fn secondary_button(text: &'static str, on_press: EventHandler<()>) -> impl IntoElement {
    rect()
        .height(Size::px(42.))
        .width(Size::px(164.))
        .center()
        .background(COMPONENT)
        .border(border())
        .corner_radius(9.)
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| on_press.call(()))
        .child(
            label()
                .text(text)
                .font_size(13.)
                .font_weight(FontWeight::MEDIUM)
                .color(TEXT),
        )
}

pub fn pill(text: &'static str, active: bool, on_press: EventHandler<()>) -> impl IntoElement {
    rect()
        .height(Size::px(30.))
        .padding(Gaps::new_symmetric(12., 0.))
        .center()
        .background(if active { ACCENT } else { COMPONENT })
        .border(border())
        .corner_radius(15.)
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| on_press.call(()))
        .child(
            label()
                .text(text)
                .font_size(12.)
                .color(if active { ON_ACCENT } else { TEXT }),
        )
}

pub fn page_header(
    eyebrow: &'static str,
    title: &'static str,
    subtitle: &'static str,
) -> impl IntoElement {
    rect()
        .width(Size::fill())
        .vertical()
        .spacing(6.)
        .child(
            label()
                .text(eyebrow)
                .font_size(10.)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(ACCENT_SOFT),
        )
        .child(
            label()
                .text(title)
                .font_size(30.)
                .font_weight(FontWeight::BOLD)
                .color(TEXT),
        )
        .child(label().text(subtitle).font_size(13.).color(SECONDARY))
}
