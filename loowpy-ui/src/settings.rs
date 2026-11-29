use freya::prelude::*;

use crate::theme::*;
use crate::widgets::*;

const SECTIONS: [&str; 7] = ["Appearance", "Behaviour", "Mods", "Integrations", "Fast Flags", "Shortcuts", "About"];

#[derive(PartialEq, Clone, Copy)]
pub struct SettingsView;

impl Component for SettingsView {
    fn render(&self) -> impl IntoElement {
        let mut section = use_state(|| 0usize);
        let mut options = use_state(|| [true, false, true, false]);
        let active = *section.read();

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::flex(1.))
                    .padding(Gaps::new(24., 48., 28., 48.))
                    .spacing(24.)
                    .child(
                        rect()
                            .width(Size::px(220.))
                            .height(Size::fill())
                            .background(CARD)
                            .border(border())
                            .corner_radius(RADIUS_LARGE)
                            .padding(Gaps::new(18., 14., 18., 14.))
                            .vertical()
                            .spacing(6.)
                            .child(label().text("Settings").font_size(24.).font_weight(FontWeight::BOLD).color(TEXT))
                            .child(rect().height(Size::px(14.)))
                            .children(SECTIONS.iter().enumerate().map(|(i, name)| {
                                let mut s = section;
                                let on = active == i;
                                rect().height(Size::px(42.)).width(Size::fill())
                                    .padding(Gaps::new_symmetric(12., 0.))
                                    .background(if on { ACCENT } else { Color::TRANSPARENT })
                                    .corner_radius(9.)
                                    .cursor(CursorIcon::Pointer)
                                    .on_press(move |_| s.set(i))
                                    .child(label().text(*name).font_size(14.).color(if on { ON_ACCENT } else { TEXT }))
                            })),
                    )
                    .child(
                        rect()
                            .width(Size::px(560.))
                            .height(Size::fill())
                            .vertical()
                            .spacing(14.)
                            .child(label().text(SECTIONS[active]).font_size(38.).font_weight(FontWeight::BOLD).color(TEXT))
                            .child(label().text("Fine-tune how Loowpy looks, updates and launches Roblox.").font_size(14.).color(SECONDARY))
                            .child(rect().height(Size::px(8.)))
                            .child(options_card(active, options))
                            .child(rect().height(Size::flex(1.))),
                    ),
            )
    }
}

fn navbar() -> impl IntoElement {
    rect().height(Size::px(NAVBAR_HEIGHT)).width(Size::fill())
        .background(PAGE_ELEVATED)
        .horizontal().cross_align(Alignment::Center)
        .padding(Gaps::new_symmetric(0., 40.))
        .child(label().text("LOOWPY").font_size(24.).font_weight(FontWeight::BOLD).color(TEXT))
        .child(rect().width(Size::flex(1.)))
        .child(label().text("Settings").font_size(14.).color(ACCENT_SOFT))
}

fn options_card(section: usize, options: State<[bool; 4]>) -> impl IntoElement {
    let rows = match section {
        0 => ["Dark theme", "Translucent cards", "Custom accent", "Large text"],
        1 => ["Auto-update on launch", "Close to tray", "Ask before launch", "Show notifications"],
        2 => ["Allow mod presets", "Cursor mods", "Sound mods", "Font mods"],
        3 => ["Discord presence", "Activity watcher", "Server location hints", "Rich screenshots"],
        4 => ["Enable Fast Flags", "Use preset: Performance", "Keep rendering quality", "Developer flags"],
        5 => ["Desktop shortcut", "Start menu shortcut", "File association", "Launch from browser"],
        _ => ["Send diagnostics", "Check for updates", "Beta channel", "Show release notes"],
    };
    let mut state = options;
    rect().width(Size::fill()).background(CARD).border(border()).corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(20.)).vertical().spacing(4.)
        .children((0..4).map(|i| {
            let mut value = state;
            let on = state.read()[i];
            rect().height(Size::px(56.)).width(Size::fill())
                .horizontal().cross_align(Alignment::Center).spacing(12.)
                .child(label().text(rows[i]).font_size(14.).color(TEXT))
                .child(rect().width(Size::flex(1.)))
                .child(
                    rect().cursor(CursorIcon::Pointer).on_press(move |_| {
                        let mut next = *value.read();
                        next[i] = !next[i];
                        value.set(next);
                    }).child(toggle_track(on)),
                )
        }))
}

fn toggle_track(on: bool) -> impl IntoElement {
    rect().width(Size::px(40.)).height(Size::px(22.)).padding(Gaps::new_all(3.))
        .background(if on { ACCENT } else { COMPONENT }).border(border()).corner_radius(11.)
        .child(rect().width(Size::px(16.)).height(Size::px(16.)).background(ON_ACCENT)
            .corner_radius(8.).offset_x(if on { 18. } else { 0. }))
}
