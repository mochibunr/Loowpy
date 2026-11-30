use freya::animation::*;
use freya::elements::image::{image, AspectRatio, ImageCover, ImageHandle};
use freya::engine::prelude::SkImage;
use freya::prelude::*;

use crate::icons::icon;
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
        .maybe_child(handle.map(|handle| {
            image(handle)
                .width(Size::fill())
                .height(Size::fill())
                .aspect_ratio(AspectRatio::Max)
                .image_cover(ImageCover::Center)
                .into_element()
        }))
}

pub fn square_image(bytes: &'static [u8], size: f32, radius: f32) -> impl IntoElement {
    let handle: Option<ImageHandle> = use_hook(move || {
        let data = freya::engine::prelude::SkData::new_copy(bytes);
        let img = SkImage::from_encoded(data)?;
        Some(ImageHandle::new(img, bytes::Bytes::copy_from_slice(bytes)))
    });
    rect()
        .width(Size::px(size))
        .height(Size::px(size))
        .corner_radius(radius)
        .overflow(Overflow::Clip)
        .maybe_child(handle.map(|handle| {
            image(handle)
                .width(Size::fill())
                .height(Size::fill())
                .aspect_ratio(AspectRatio::Max)
                .image_cover(ImageCover::Center)
                .into_element()
        }))
}

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
}

/// A button with hover and pressed colour states, following the
/// OneLauncher interaction palette.
pub struct ActionButton {
    pub label: &'static str,
    pub variant: ButtonVariant,
    pub icon: Option<&'static str>,
    pub small: bool,
    pub on_press: EventHandler<()>,
}

impl ActionButton {
    pub fn primary(label: &'static str, on_press: EventHandler<()>) -> Self {
        Self {
            label,
            variant: ButtonVariant::Primary,
            icon: None,
            small: false,
            on_press,
        }
    }

    pub fn secondary(label: &'static str, on_press: EventHandler<()>) -> Self {
        Self {
            label,
            variant: ButtonVariant::Secondary,
            icon: None,
            small: false,
            on_press,
        }
    }

    pub fn ghost(label: &'static str, on_press: EventHandler<()>) -> Self {
        Self {
            label,
            variant: ButtonVariant::Ghost,
            icon: None,
            small: false,
            on_press,
        }
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
}

impl PartialEq for ActionButton {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
            && self.variant == other.variant
            && self.small == other.small
            && self.icon == other.icon
    }
}

impl Component for ActionButton {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);
        let mut pressing = use_state(|| false);

        let height = if self.small { 32. } else { 42. };
        let font_size = if self.small { 12. } else { 15. };
        let icon_size = if self.small { 13. } else { 16. };
        let radius = if self.small { 8. } else { 10. };
        let font_weight = match self.variant {
            ButtonVariant::Primary => FontWeight::SEMI_BOLD,
            _ => FontWeight::MEDIUM,
        };

        let background = match self.variant {
            ButtonVariant::Primary => {
                if *pressing.read() {
                    accent_pressed()
                } else if *hovering.read() {
                    accent_hover()
                } else {
                    ACCENT
                }
            }
            _ => {
                if *pressing.read() {
                    component_pressed()
                } else if *hovering.read() {
                    component_hover()
                } else if self.variant == ButtonVariant::Ghost {
                    Color::TRANSPARENT
                } else {
                    COMPONENT
                }
            }
        };

        let foreground = match self.variant {
            ButtonVariant::Primary => ON_ACCENT,
            _ => {
                if *hovering.read() {
                    text_hover()
                } else {
                    TEXT
                }
            }
        };

        let outline = match self.variant {
            ButtonVariant::Secondary => {
                Some(if *hovering.read() { border_hover() } else { border() })
            }
            _ => None,
        };

        let on_press = self.on_press.clone();

        rect()
            .height(Size::px(height))
            .padding(Gaps::new_symmetric(0., 22.))
            .background(background)
            .map(outline, |element, border| element.border(border))
            .corner_radius(radius)
            .cursor(CursorIcon::Pointer)
            .horizontal()
            .center()
            .spacing(8.)
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| {
                hovering.set(false);
                pressing.set(false);
            })
            .on_pointer_down(move |_| pressing.set(true))
            .on_global_pointer_up(move |_| pressing.set(false))
            .on_press(move |_| on_press.call(()))
            .maybe_child(
                self.icon
                    .map(|name| icon(name, icon_size, foreground).into_element()),
            )
            .child(
                label()
                    .text(self.label)
                    .font_size(font_size)
                    .font_weight(font_weight)
                    .color(foreground),
            )
    }
}

/// A square icon button used in the navbar, window controls and tiles.
pub struct IconButton {
    pub icon: &'static str,
    pub size: f32,
    pub color: Color,
    pub on_press: Option<EventHandler<()>>,
}

impl IconButton {
    pub fn new(icon: &'static str, size: f32, color: Color) -> Self {
        Self {
            icon,
            size,
            color,
            on_press: None,
        }
    }

    pub fn on_action(mut self, on_press: EventHandler<()>) -> Self {
        self.on_press = Some(on_press);
        self
    }
}

impl PartialEq for IconButton {
    fn eq(&self, other: &Self) -> bool {
        self.icon == other.icon && self.size == other.size && self.color == other.color
    }
}

impl Component for IconButton {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);

        let background = if *hovering.read() {
            ghost_overlay_hover()
        } else {
            Color::TRANSPARENT
        };

        let color = if *hovering.read() {
            text_hover()
        } else {
            self.color
        };

        let on_press = self.on_press.clone();
        let cursor = if self.on_press.is_some() {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        };

        rect()
            .width(Size::px(self.size + 18.))
            .height(Size::px(self.size + 18.))
            .background(background)
            .corner_radius(8.)
            .cursor(cursor)
            .center()
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| hovering.set(false))
            .map(on_press, |element, handler| {
                element.on_press(move |_| handler.call(()))
            })
            .child(icon(self.icon, self.size, color))
    }
}

/// An animated toggle switch.
pub struct Toggle {
    pub value: bool,
    pub on_change: EventHandler<bool>,
}

impl PartialEq for Toggle {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Component for Toggle {
    fn render(&self) -> impl IntoElement {
        let animation = use_animation(|config| {
            config.on_creation(OnCreation::Run);
            AnimNum::new(0., 18.)
                .time(160)
                .ease(Ease::Out)
                .function(Function::Cubic)
        });

        let progress = animation.get().value();
        let offset = if self.value { progress } else { 18. - progress };

        let on_change = self.on_change.clone();
        let value = self.value;

        rect()
            .key(value as u32)
            .width(Size::px(44.))
            .height(Size::px(24.))
            .padding(Gaps::new_all(3.))
            .background(if value { ACCENT } else { COMPONENT })
            .border(border())
            .corner_radius(12.)
            .cursor(CursorIcon::Pointer)
            .on_press(move |_| on_change.call(!value))
            .child(
                rect()
                    .width(Size::px(18.))
                    .height(Size::px(18.))
                    .background(ON_ACCENT)
                    .corner_radius(9.)
                    .offset_x(offset),
            )
    }
}

/// A preference row with a title, description and animated toggle.
pub struct ToggleRow {
    pub title: &'static str,
    pub description: &'static str,
    pub value: bool,
    pub on_change: EventHandler<bool>,
}

impl PartialEq for ToggleRow {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title
            && self.description == other.description
            && self.value == other.value
    }
}

impl Component for ToggleRow {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);

        let background = if *hovering.read() {
            component_hover()
        } else {
            CARD
        };

        let on_change = self.on_change.clone();

        rect()
            .height(Size::px(58.))
            .width(Size::fill())
            .background(background)
            .border(border())
            .corner_radius(10.)
            .padding(Gaps::new_symmetric(0., 15.))
            .horizontal()
            .cross_align(Alignment::Center)
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| hovering.set(false))
            .child(
                rect()
                    .width(Size::flex(1.))
                    .vertical()
                    .spacing(3.)
                    .child(label().text(self.title).font_size(13.).color(TEXT))
                    .child(label().text(self.description).font_size(10.).color(SECONDARY)),
            )
            .child(Toggle {
                value: self.value,
                on_change,
            })
    }
}

/// A rounded filter pill used for category and source selection.
pub struct FilterPill {
    pub label: &'static str,
    pub active: bool,
    pub on_press: EventHandler<()>,
}

impl PartialEq for FilterPill {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label && self.active == other.active
    }
}

impl Component for FilterPill {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);

        let background = if self.active {
            ACCENT
        } else if *hovering.read() {
            component_hover()
        } else {
            COMPONENT
        };

        let foreground = if self.active {
            ON_ACCENT
        } else if *hovering.read() {
            text_hover()
        } else {
            TEXT
        };

        let outline = (!self.active).then(|| {
            if *hovering.read() {
                border_hover()
            } else {
                border()
            }
        });

        let on_press = self.on_press.clone();

        rect()
            .height(Size::px(30.))
            .padding(Gaps::new_symmetric(0., 14.))
            .background(background)
            .map(outline, |element, border| element.border(border))
            .corner_radius(15.)
            .cursor(CursorIcon::Pointer)
            .center()
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| hovering.set(false))
            .on_press(move |_| on_press.call(()))
            .child(label().text(self.label).font_size(12.).color(foreground))
    }
}

/// A sidebar navigation entry with an icon and an active state.
pub struct SideNavItem {
    pub label: &'static str,
    pub icon: &'static str,
    pub active: bool,
    pub on_press: EventHandler<()>,
}

impl PartialEq for SideNavItem {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label && self.icon == other.icon && self.active == other.active
    }
}

impl Component for SideNavItem {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);

        let background = if self.active {
            ACCENT
        } else if *hovering.read() {
            component_hover()
        } else {
            Color::TRANSPARENT
        };

        let foreground = if self.active { ON_ACCENT } else { TEXT };
        let icon_color = if self.active {
            ON_ACCENT
        } else if *hovering.read() {
            text_hover()
        } else {
            SECONDARY
        };

        let on_press = self.on_press.clone();

        rect()
            .height(Size::px(40.))
            .width(Size::fill())
            .background(background)
            .corner_radius(9.)
            .padding(Gaps::new_symmetric(0., 12.))
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(10.)
            .cursor(CursorIcon::Pointer)
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| hovering.set(false))
            .on_press(move |_| on_press.call(()))
            .child(icon(self.icon, 16., icon_color))
            .child(label().text(self.label).font_size(14.).color(foreground))
    }
}

/// A "back to ..." link with an arrow icon.
pub struct BackLink {
    pub label: &'static str,
    pub on_press: EventHandler<()>,
}

impl PartialEq for BackLink {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
    }
}

impl Component for BackLink {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);

        let color = if *hovering.read() { TEXT } else { SECONDARY };
        let background = if *hovering.read() {
            ghost_overlay_hover()
        } else {
            Color::TRANSPARENT
        };

        let on_press = self.on_press.clone();

        rect()
            .height(Size::px(30.))
            .padding(Gaps::new_symmetric(0., 10.))
            .background(background)
            .corner_radius(8.)
            .cursor(CursorIcon::Pointer)
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(6.)
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| hovering.set(false))
            .on_press(move |_| on_press.call(()))
            .child(icon("arrow-left", 14., color))
            .child(label().text(self.label).font_size(13.).color(color))
    }
}

/// A search field with a leading search icon.
pub struct SearchField {
    pub query: State<String>,
}

impl PartialEq for SearchField {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Component for SearchField {
    fn render(&self) -> impl IntoElement {
        rect()
            .height(Size::px(38.))
            .width(Size::fill())
            .background(COMPONENT)
            .border(border())
            .corner_radius(10.)
            .horizontal()
            .cross_align(Alignment::Center)
            .padding(Gaps::new_symmetric(0., 12.))
            .spacing(10.)
            .child(icon("search", 15., SECONDARY))
            .child(
                Input::new(self.query.clone())
                    .background(Color::TRANSPARENT)
                    .color(TEXT)
                    .placeholder_color(SECONDARY)
                    .placeholder("Search features")
                    .width(Size::fill()),
            )
    }
}

/// A square tile that navigates to another screen, like OneClient's
/// all-versions grid button.
pub struct NavTile {
    pub label: &'static str,
    pub icon: &'static str,
    pub on_press: EventHandler<()>,
}

impl PartialEq for NavTile {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label && self.icon == other.icon
    }
}

impl Component for NavTile {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);

        let background = if *hovering.read() {
            component_hover()
        } else {
            CARD
        };

        let color = if *hovering.read() { text_hover() } else { TEXT };
        let on_press = self.on_press.clone();

        rect()
            .width(Size::px(150.))
            .height(Size::fill())
            .background(background)
            .border(if *hovering.read() {
                border_hover()
            } else {
                border()
            })
            .corner_radius(RADIUS_LARGE)
            .cursor(CursorIcon::Pointer)
            .vertical()
            .center()
            .spacing(8.)
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| hovering.set(false))
            .on_press(move |_| on_press.call(()))
            .child(icon(self.icon, 26., color))
            .child(label().text(self.label).font_size(12.).color(SECONDARY))
    }
}
