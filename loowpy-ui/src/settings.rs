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
        let section = use_state(|| 0usize);
        let active = *section.read();
        let config = self.config;
        let mut status = self.status;
        let current = config.read().clone();

        let content = match active {
            0 => rect()
                .width(Size::fill())
                .background(CARD)
                .border(border())
                .corner_radius(RADIUS_LARGE)
                .padding(Gaps::new_all(18.))
                .vertical()
                .spacing(8.)
                .child(preference_row(
                    "Check for updates",
                    "Check for Roblox updates when you launch through Loowpy.",
                    current.auto_update,
                    0,
                    config,
                    status,
                ))
                .child(rect().height(Size::px(1.)).width(Size::fill()).background(Color::from_argb(24, 255, 255, 255)))
                .child(
                    rect()
                        .vertical()
                        .spacing(6.)
                        .padding(Gaps::new(14., 0., 4., 0.))
                        .child(label().text("Data directory").font_size(14.).font_weight(FontWeight::MEDIUM).color(TEXT))
                        .child(label().text(current.data_directory.clone()).font_size(11.).color(SECONDARY))
                        .child(label().text("This is the Rust launcher profile directory. The existing Roblox installation path is still managed by the legacy bootstrapper.").font_size(10.).color(SECONDARY)),
                )
                .into_element(),
            1 => rect()
                .width(Size::fill())
                .background(CARD)
                .border(border())
                .corner_radius(RADIUS_LARGE)
                .padding(Gaps::new_all(18.))
                .vertical()
                .spacing(8.)
                .child(preference_row(
                    "Discord Rich Presence",
                    "Show supported Roblox activity in your Discord profile.",
                    current.discord_presence,
                    1,
                    config,
                    status,
                ))
                .child(rect().height(Size::px(1.)).width(Size::fill()).background(Color::from_argb(24, 255, 255, 255)))
                .child(preference_row(
                    "Activity tracking",
                    "Allow Loowpy's activity watcher to track sessions and server details.",
                    current.activity_tracking,
                    2,
                    config,
                    status,
                ))
                .into_element(),
            2 => rect()
                .width(Size::fill())
                .background(CARD)
                .border(border())
                .corner_radius(RADIUS_LARGE)
                .padding(Gaps::new_all(18.))
                .vertical()
                .spacing(8.)
                .child(preference_row(
                    "FastFlag manager",
                    "Keep the FastFlag manager available in Loowpy.",
                    current.use_fast_flag_manager,
                    3,
                    config,
                    status,
                ))
                .into_element(),
            _ => rect()
                .width(Size::fill())
                .background(CARD)
                .border(border())
                .corner_radius(RADIUS_LARGE)
                .padding(Gaps::new_all(20.))
                .vertical()
                .spacing(12.)
                .child(label().text("Legacy settings").font_size(18.).font_weight(FontWeight::SEMI_BOLD).color(TEXT))
                .child(label().text("The original Loowpy settings window still contains advanced options that have not been migrated to the Rust interface.").font_size(12.).color(SECONDARY))
                .child(secondary_button(
                    "Open legacy settings",
                    (move |_| match legacy::launch(&["-menu"]) {
                        Ok(()) => status.set(Some("Opening the existing Loowpy settings window.".to_owned())),
                        Err(error) => status.set(Some(error)),
                    })
                    .into(),
                ))
                .into_element(),
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .padding(Gaps::new(96., 48., 32., 48.))
            .horizontal()
            .spacing(24.)
            .child(
                rect()
                    .width(Size::px(232.))
                    .height(Size::fill())
                    .background(CARD)
                    .border(border())
                    .corner_radius(RADIUS_LARGE)
                    .padding(Gaps::new(20., 14., 20., 14.))
                    .vertical()
                    .spacing(8.)
                    .child(
                        label()
                            .text("Settings")
                            .font_size(25.)
                            .font_weight(FontWeight::BOLD)
                            .color(TEXT),
                    )
                    .child(label().text("LOOWPY PREFERENCES").font_size(10.).font_weight(FontWeight::SEMI_BOLD).color(SECONDARY))
                    .child(rect().height(Size::px(8.)))
                    .children(SECTIONS.iter().enumerate().map(|(index, name)| {
                        let mut selected = section;
                        let on = active == index;
                        rect()
                            .height(Size::px(44.))
                            .width(Size::fill())
                            .padding(Gaps::new_symmetric(12., 0.))
                            .background(if on { Color::from_argb(42, 43, 75, 255) } else { Color::TRANSPARENT })
                            .border(if on { accent_border() } else { Border::new() })
                            .corner_radius(9.)
                            .cursor(CursorIcon::Pointer)
                            .on_press(move |_| selected.set(index))
                            .child(
                                label()
                                    .text(*name)
                                    .font_size(14.)
                                    .font_weight(if on { FontWeight::SEMI_BOLD } else { FontWeight::NORMAL })
                                    .color(if on { TEXT } else { SECONDARY }),
                            )
                    })),
            )
            .child(
                rect()
                    .width(Size::flex(1.))
                    .height(Size::fill())
                    .vertical()
                    .spacing(16.)
                    .child(
                        rect()
                            .width(Size::fill())
                            .vertical()
                            .spacing(5.)
                            .child(
                                label()
                                    .text(SECTIONS[active])
                                    .font_size(36.)
                                    .font_weight(FontWeight::BOLD)
                                    .color(TEXT),
                            )
                            .child(
                                label()
                                    .text(match active {
                                        0 => "Manage the launcher’s basic behavior and local data.",
                                        1 => "Choose which connected services can interact with Loowpy.",
                                        2 => "Configure performance-related launcher features.",
                                        _ => "Access advanced options that still use the original settings window.",
                                    })
                                    .font_size(13.)
                                    .color(SECONDARY),
                            ),
                    )
                    .child(content)
                    .child(rect().height(Size::flex(1.)))
                    .child(
                        label()
                            .text("Changes are saved to your local Rust launcher profile.")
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
    config: State<AppConfig>,
    status: State<Option<String>>,
) -> impl IntoElement {
    let mut config = config;
    let mut status = status;

    rect()
        .width(Size::fill())
        .height(Size::px(76.))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(16.)
        .child(
            rect()
                .width(Size::flex(1.))
                .vertical()
                .spacing(4.)
                .child(
                    label()
                        .text(title)
                        .font_size(14.)
                        .font_weight(FontWeight::SEMI_BOLD)
                        .color(TEXT),
                )
                .child(label().text(description).font_size(11.).color(SECONDARY)),
        )
        .child(toggle_switch(
            enabled,
            (move |next_value| {
                let mut next = config.read().clone();
                match key {
                    0 => next.auto_update = next_value,
                    1 => next.discord_presence = next_value,
                    2 => next.activity_tracking = next_value,
                    3 => next.use_fast_flag_manager = next_value,
                    _ => return,
                }

                match next.save() {
                    Ok(()) => {
                        config.set(next);
                        status.set(Some("Launcher preference saved.".to_owned()));
                    }
                    Err(error) => status.set(Some(error)),
                }
            })
            .into(),
        ))
}
