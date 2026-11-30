use crate::config::AppConfig;
use crate::theme::*;
use crate::widgets::*;
use crate::FadeIn;
use freya::prelude::*;

const STEPS: [&str; 4] = ["Welcome", "Data folder", "Preferences", "Review"];

pub struct SetupWizard {
    pub initial_step: usize,
    pub config: State<AppConfig>,
    pub on_finish: EventHandler<()>,
}

impl PartialEq for SetupWizard {
    fn eq(&self, other: &Self) -> bool {
        self.initial_step == other.initial_step
    }
}

impl Component for SetupWizard {
    fn render(&self) -> impl IntoElement {
        let mut step = use_state(|| self.initial_step.min(STEPS.len() - 1));
        let data_directory = use_state(|| self.config.read().data_directory.clone());
        let preferences = use_state(|| {
            let config = self.config.read();
            [
                config.auto_update,
                config.discord_presence,
                config.activity_tracking,
            ]
        });
        let mut error = use_state(|| None::<String>);
        let current = *step.read();

        let mut config = self.config;
        let on_finish = self.on_finish.clone();
        let mut error_state = error;
        let mut step_for_finish = step;
        let directory_for_finish = data_directory;
        let preferences_for_finish = preferences;

        let continue_action = move |_| {
            if current + 1 < STEPS.len() {
                step_for_finish.set(current + 1);
                error_state.set(None);
                return;
            }

            let mut next = config.read().clone();
            next.data_directory = directory_for_finish.read().trim().to_owned();
            let selected = *preferences_for_finish.read();
            next.auto_update = selected[0];
            next.discord_presence = selected[1];
            next.activity_tracking = selected[2];

            if let Err(message) = next.prepare_data_directory() {
                error_state.set(Some(message));
                return;
            }

            config.set(next);
            on_finish.call(());
        };

        let error_message = error.read().clone();

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::fill())
                    .padding(Gaps::new(34., 56., 36., 500.))
                    .vertical()
                    .spacing(18.)
                    .child(
                        rect()
                            .horizontal()
                            .height(Size::px(5.))
                            .spacing(8.)
                            .children((0..STEPS.len()).map(|index| {
                                rect()
                                    .height(Size::px(5.))
                                    .width(Size::flex(1.))
                                    .background(if index <= current {
                                        ACCENT
                                    } else {
                                        COMPONENT
                                    })
                                    .corner_radius(3.)
                            })),
                    )
                    .child(FadeIn {
                        key: current as u32,
                        content: step_content(current, data_directory, preferences)
                            .into_element(),
                    })
                    .maybe_child(error_message.map(|message| {
                        label()
                            .text(message)
                            .font_size(12.)
                            .color(Color::from_rgb(255, 130, 130))
                            .into_element()
                    }))
                    .child(rect().height(Size::flex(1.)))
                    .child(
                        rect()
                            .horizontal()
                            .height(Size::px(46.))
                            .spacing(12.)
                            .child(if current > 0 {
                                secondary_button(
                                    "Back",
                                    (move |_| {
                                        step.set(current - 1);
                                        error.set(None);
                                    })
                                    .into(),
                                )
                                .into_element()
                            } else {
                                rect().width(Size::px(120.)).into_element()
                            })
                            .child(primary_button(
                                if current + 1 == STEPS.len() {
                                    "Finish setup"
                                } else {
                                    "Continue"
                                },
                                continue_action.into(),
                            )),
                    ),
            )
            .child(
                rect()
                    .width(Size::px(420.))
                    .height(Size::fill())
                    .position(Position::new_absolute().top(0.).left(0.))
                    .background(Color::from_rgb(16, 30, 58))
                    .child(
                        rect()
                            .position(Position::new_absolute().top(0.).left(0.))
                            .layer(Layer::Relative(-1))
                            .child(art_image(
                                include_bytes!("../assets/hero.png"),
                                820.,
                                0.,
                            )),
                    )
                    .child(
                        rect()
                            .position(Position::new_absolute().top(0.).left(0.))
                            .height(Size::percent(100.))
                            .background(Color::from_argb(170, 12, 18, 30)),
                    )
                    .child(
                        rect()
                            .width(Size::px(110.))
                            .height(Size::px(110.))
                            .background(Color::from_argb(55, 90, 140, 255))
                            .corner_radius(14.)
                            .position(Position::new_absolute().top(120.).left(60.)),
                    )
                    .child(
                        rect()
                            .width(Size::px(70.))
                            .height(Size::px(70.))
                            .background(Color::from_argb(70, 210, 130, 180))
                            .corner_radius(10.)
                            .position(Position::new_absolute().top(280.).left(190.)),
                    )
                    .child(
                        label()
                            .text("LOOWPY")
                            .font_size(34.)
                            .font_weight(FontWeight::BOLD)
                            .color(ON_ACCENT)
                            .position(Position::new_absolute().bottom(76.).left(44.)),
                    )
                    .child(
                        label()
                            .text("Your Roblox setup, in one place.")
                            .font_size(15.)
                            .color(Color::from_argb(220, 255, 255, 255))
                            .position(Position::new_absolute().bottom(42.).left(44.)),
                    ),
            )
    }
}

fn step_content(
    step: usize,
    data_directory: State<String>,
    preferences: State<[bool; 3]>,
) -> impl IntoElement {
    let (title, subtitle) = match step {
        0 => (
            "Welcome to Loowpy",
            "A focused launcher for Roblox Player, Studio, mods and useful integrations.",
        ),
        1 => (
            "Choose a data folder",
            "This is the preferred location for Loowpy data, downloads and managed files.",
        ),
        2 => (
            "Set your preferences",
            "You can change these choices later. They are saved in your Rust launcher profile.",
        ),
        _ => (
            "Everything is ready",
            "Review your choices before opening the launcher.",
        ),
    };

    rect()
        .width(Size::fill())
        .vertical()
        .spacing(14.)
        .child(
            label()
                .text(format!("STEP {} OF {}", step + 1, STEPS.len()))
                .font_size(12.)
                .color(SECONDARY),
        )
        .child(
            label()
                .text(title)
                .font_size(36.)
                .font_weight(FontWeight::BOLD)
                .color(TEXT),
        )
        .child(label().text(subtitle).font_size(14.).color(SECONDARY))
        .child(rect().height(Size::px(12.)))
        .child(match step {
            0 => welcome_card().into_element(),
            1 => data_folder_card(data_directory).into_element(),
            2 => preferences_card(preferences).into_element(),
            _ => review_card(data_directory, preferences).into_element(),
        })
}

fn welcome_card() -> impl IntoElement {
    rect()
        .width(Size::fill())
        .background(CARD)
        .border(border())
        .corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(20.))
        .vertical()
        .spacing(10.)
        .child(
            label()
                .text("A cleaner way to launch Roblox")
                .font_size(20.)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(TEXT),
        )
        .child(
            label()
                .text("Loowpy brings Player, Studio, customization and activity tools together in one desktop experience.")
                .font_size(13.)
                .color(SECONDARY),
        )
        .child(
            label()
                .text("This setup takes a few steps. Existing Roblox installations and legacy Loowpy settings are not changed.")
                .font_size(12.)
                .color(SECONDARY),
        )
}

fn data_folder_card(directory: State<String>) -> impl IntoElement {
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
                .text("Preferred data directory")
                .font_size(16.)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(TEXT),
        )
        .child(
            Input::new(directory)
                .width(Size::fill())
                .background(COMPONENT)
                .color(TEXT)
                .placeholder_color(SECONDARY)
                .placeholder("C:\\Users\\You\\AppData\\Local\\Loowpy"),
        )
        .child(
            label()
                .text("The folder will be created when you finish. The existing Windows bootstrapper keeps its current installation path until its backend is migrated.")
                .font_size(11.)
                .color(SECONDARY),
        )
}

fn preferences_card(preferences: State<[bool; 3]>) -> impl IntoElement {
    let items = [
        "Check for Roblox updates when launching",
        "Enable Discord Rich Presence",
        "Track game activity and server details",
    ];

    rect()
        .width(Size::fill())
        .vertical()
        .spacing(10.)
        .children((0..items.len()).map(|index| {
            let mut state = preferences;
            let enabled = state.read()[index];

            rect()
                .height(Size::px(58.))
                .width(Size::fill())
                .background(CARD)
                .border(border())
                .corner_radius(10.)
                .padding(Gaps::new_symmetric(15., 0.))
                .horizontal()
                .cross_align(Alignment::Center)
                .child(label().text(items[index]).font_size(13.).color(TEXT))
                .child(rect().width(Size::flex(1.)))
                .child(
                    rect()
                        .cursor(CursorIcon::Pointer)
                        .on_press(move |_| {
                            let mut next = *state.read();
                            next[index] = !next[index];
                            state.set(next);
                        })
                        .child(toggle_track(enabled)),
                )
        }))
        .child(
            label()
                .text("These preferences are stored locally. The Rust UI is being connected to the migrated launcher services incrementally.")
                .font_size(11.)
                .color(SECONDARY),
        )
}

fn review_card(
    data_directory: State<String>,
    preferences: State<[bool; 3]>,
) -> impl IntoElement {
    let selected = *preferences.read();
    let directory = data_directory.read().clone();

    rect()
        .width(Size::fill())
        .background(CARD)
        .border(border())
        .corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(18.))
        .vertical()
        .spacing(12.)
        .child(label().text("Data directory").font_size(12.).color(SECONDARY))
        .child(label().text(directory).font_size(13.).color(TEXT))
        .child(label().text("Preferences").font_size(12.).color(SECONDARY))
        .child(
            label()
                .text(format!("Auto-update: {}", enabled_text(selected[0])))
                .font_size(13.)
                .color(TEXT),
        )
        .child(
            label()
                .text(format!(
                    "Discord Rich Presence: {}",
                    enabled_text(selected[1])
                ))
                .font_size(13.)
                .color(TEXT),
        )
        .child(
            label()
                .text(format!(
                    "Activity tracking: {}",
                    enabled_text(selected[2])
                ))
                .font_size(13.)
                .color(TEXT),
        )
}

fn enabled_text(enabled: bool) -> &'static str {
    if enabled { "On" } else { "Off" }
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
