use crate::config::AppConfig;
use crate::legacy;
use crate::theme::*;
use crate::widgets::*;
use freya::prelude::*;

const SECTIONS: [&str; 4] = ["General", "Integrations", "Performance", "Advanced"];

#[derive(PartialEq)]
pub struct SettingsView {
    pub config: State<AppConfig>,
    pub status: State<Option<String>>,
}

impl Component for SettingsView {
    fn render(&self) -> impl IntoElement {
        let mut section = use_state(|| 0usize);
        let active = *section.read();
        let config = self.config;
        let status = self.status;

        let current = config.read().clone();
        let rows: Vec<(&str, &str, bool, usize)> = match active {
            0 => vec![
                ("Check for updates", "Remember the update preference for the Rust launcher.", current.auto_update, 0),
            ],
            1 => vec![
                ("Discord Rich Presence", "Remember the presence preference for the Rust launcher.", current.discord_presence, 1),
                ("Activity tracking", "Remember the activity tracking preference for the Rust launcher.", current.activity_tracking, 2),
            ],
            2 => vec![
                ("FastFlag manager", "Remember whether the FastFlag manager should be enabled.", current.use_fast_flag_manager, 3),
            ],
            _ => Vec::new(),
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .padding(Gaps::new(96., 48., 28., 48.))
            .horizontal()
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
                    .child(
                        label()
                            .text("Settings")
                            .font_size(24.)
                            .font_weight(FontWeight::BOLD)
                            .color(TEXT),
                    )
                    .child(rect().height(Size::px(14.)))
                    .children(SECTIONS.iter().enumerate().map(|(index, name)| {
                        let mut selected = section;
                        let on = active == index;

                        rect()
                            .height(Size::px(42.))
                            .width(Size::fill())
                            .padding(Gaps::new_symmetric(12., 0.))
                            .background(if on { ACCENT } else { Color::TRANSPARENT })
                            .corner_radius(9.)
                            .cursor(CursorIcon::Pointer)
                            .on_press(move |_| selected.set(index))
                            .child(
                                label()
                                    .text(*name)
                                    .font_size(14.)
                                    .color(if on { ON_ACCENT } else { TEXT }),
                            )
                    })),
            )
            .child(
                rect()
                    .width(Size::flex(1.))
                    .height(Size::fill())
                    .vertical()
                    .spacing(14.)
                    .child(
                        label()
                            .text(SECTIONS[active])
                            .font_size(38.)
                            .font_weight(FontWeight::BOLD)
                            .color(TEXT),
                    )
                    .child(
                        label()
                            .text("Fine-tune the preferences stored by the Rust launcher interface.")
                            .font_size(13.)
                            .color(SECONDARY),
                    )
                    .maybe_child((active != 3).then(|| {
                        rect()
                            .width(Size::fill())
                            .background(CARD)
                            .border(border())
                            .corner_radius(RADIUS_LARGE)
                            .padding(Gaps::new_all(18.))
                            .vertical()
                            .spacing(5.)
                            .children(rows.iter().map(|(title, description, enabled, key)| {
                                preference_row(
                                    title,
                                    description,
                                    *enabled,
                                    *key,
                                    config,
                                    status,
                                )
                            }))
                    }))
                    .maybe_child((active == 3).then(|| {
                        rect()
                            .width(Size::fill())
                            .background(CARD)
                            .border(border())
                            .corner_radius(RADIUS_LARGE)
                            .padding(Gaps::new_all(18.))
                            .vertical()
                            .spacing(10.)
                            .child(
                                label()
                                    .text("Advanced settings are still provided by the existing Windows bootstrapper.")
                                    .font_size(13.)
                                    .color(SECONDARY),
                            )
                            .child(secondary_button(
                                "Open legacy settings",
                                (move |_| match legacy::launch(&["-menu"]) {
                                    Ok(()) => status.set(Some("Opening the existing Loowpy settings window.".to_owned())),
                                    Err(error) => status.set(Some(error)),
                                })
                                .into(),
                            ))
                    }))
                    .child(rect().height(Size::flex(1.)))
                    .child(
                        label()
                            .text("The Rust UI profile is stored separately from the legacy Settings.json. These preferences are not synchronized to the legacy backend yet.")
                            .font_size(11.)
                            .color(SECONDARY),
                    ),
            )
    }
}

fn preference_row(
    title: &'static str,
    description: &'static str,
    enabled: bool,
    key: usize,
    mut config: State<AppConfig>,
    mut status: State<Option<String>>,
) -> impl IntoElement {
    rect()
        .width(Size::fill())
        .height(Size::px(64.))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(12.)
        .child(
            rect()
                .width(Size::flex(1.))
                .vertical()
                .spacing(3.)
                .child(
                    label()
                        .text(title)
                        .font_size(14.)
                        .font_weight(FontWeight::MEDIUM)
                        .color(TEXT),
                )
                .child(label().text(description).font_size(10.).color(SECONDARY)),
        )
        .child(
            rect()
                .cursor(CursorIcon::Pointer)
                .on_press(move |_| {
                    let mut next = config.read().clone();
                    match key {
                        0 => next.auto_update = !next.auto_update,
                        1 => next.discord_presence = !next.discord_presence,
                        2 => next.activity_tracking = !next.activity_tracking,
                        3 => next.use_fast_flag_manager = !next.use_fast_flag_manager,
                        _ => {}
                    }

                    match next.save() {
                        Ok(()) => {
                            config.set(next);
                            status.set(Some("Launcher preference saved.".to_owned()));
                        }
                        Err(error) => status.set(Some(error)),
                    }
                })
                .child(toggle_track(enabled)),
        )
}

fn toggle_track(enabled: bool) -> impl IntoElement {
    rect()
        .width(Size::px(40.))
        .height(Size::px(22.))
        .padding(Gaps::new_all(3.))
        .background(if enabled { ACCENT } else { COMPONENT })
        .border(border())
        .corner_radius(11.)
        .child(
            rect()
                .width(Size::px(16.))
                .height(Size::px(16.))
                .background(ON_ACCENT)
                .corner_radius(8.)
                .offset_x(if enabled { 18. } else { 0. }),
        )
}
