use crate::config::AppConfig;
use crate::theme::*;
use crate::widgets::*;
use freya::prelude::*;

const STEPS: [&str; 3] = ["Welcome", "Data folder", "Review"];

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
        let mut error = use_state(|| None::<String>);
        let current = *step.read();

        let mut config = self.config;
        let on_finish = self.on_finish.clone();
        let mut error_state = error;
        let mut step_for_finish = step;
        let directory_for_finish = data_directory;

        let continue_action = move |_| {
            if current + 1 < STEPS.len() {
                step_for_finish.set(current + 1);
                error_state.set(None);
                return;
            }

            let mut next = config.read().clone();
            next.data_directory = directory_for_finish.read().trim().to_owned();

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
            .background(PAGE)
            .horizontal()
            .child(
                rect()
                    .width(Size::px(250.))
                    .height(Size::fill())
                    .background(PAGE_ELEVATED)
                    .padding(Gaps::new(28., 22., 24., 22.))
                    .vertical()
                    .spacing(18.)
                    .child(
                        label()
                            .text("WELCOME TO")
                            .font_size(10.)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(SECONDARY),
                    )
                    .child(
                        label()
                            .text("LOOWPY")
                            .font_size(25.)
                            .font_weight(FontWeight::BOLD)
                            .color(TEXT),
                    )
                    .child(
                        label()
                            .text("A simpler home for Roblox Player and Studio.")
                            .font_size(12.)
                            .color(SECONDARY),
                    )
                    .child(rect().height(Size::px(18.)))
                    .children(STEPS.iter().enumerate().map(|(index, name)| {
                        let active = index == current;
                        let complete = index < current;
                        rect()
                            .height(Size::px(42.))
                            .width(Size::fill())
                            .horizontal()
                            .cross_align(Alignment::Center)
                            .spacing(11.)
                            .padding(Gaps::new_symmetric(10., 0.))
                            .background(if active {
                                Color::from_argb(42, 55, 126, 194)
                            } else {
                                Color::TRANSPARENT
                            })
                            .corner_radius(9.)
                            .child(
                                rect()
                                    .width(Size::px(23.))
                                    .height(Size::px(23.))
                                    .background(if complete || active { ACCENT } else { COMPONENT })
                                    .corner_radius(12.)
                                    .center()
                                    .child(
                                        label()
                                            .text(if complete { "✓" } else { if index == 0 { "1" } else if index == 1 { "2" } else { "3" } })
                                            .font_size(11.)
                                            .font_weight(FontWeight::SEMI_BOLD)
                                            .color(ON_ACCENT),
                                    ),
                            )
                            .child(
                                label()
                                    .text(*name)
                                    .font_size(13.)
                                    .font_weight(if active { FontWeight::SEMI_BOLD } else { FontWeight::MEDIUM })
                                    .color(if active { TEXT } else { SECONDARY }),
                            )
                    })),
            )
            .child(
                rect()
                    .width(Size::flex(1.))
                    .height(Size::fill())
                    .padding(Gaps::new(36., 44., 34., 44.))
                    .vertical()
                    .spacing(18.)
                    .child(
                        label()
                            .text(format!("STEP {} OF {}", current + 1, STEPS.len()))
                            .font_size(10.)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(ACCENT_SOFT),
                    )
                    .child(
                        label()
                            .text(match current {
                                0 => "Let's get Loowpy ready.",
                                1 => "Choose where Loowpy keeps its profile.",
                                _ => "Everything is ready to go.",
                            })
                            .font_size(30.)
                            .font_weight(FontWeight::BOLD)
                            .color(TEXT),
                    )
                    .child(
                        label()
                            .text(match current {
                                0 => "A focused launcher for Roblox Player, Studio and the tools you already use.",
                                1 => "This folder stores the new launcher profile. It does not move your Roblox installation.",
                                _ => "Review your choice before opening the launcher.",
                            })
                            .font_size(13.)
                            .color(SECONDARY),
                    )
                    .child(
                        rect()
                            .width(Size::fill())
                            .background(CARD)
                            .border(border())
                            .corner_radius(RADIUS_LARGE)
                            .padding(Gaps::new_all(22.))
                            .vertical()
                            .spacing(12.)
                            .child(match current {
                                0 => welcome_content().into_element(),
                                1 => folder_content(data_directory).into_element(),
                                _ => review_content(data_directory).into_element(),
                            }),
                    )
                    .maybe_child(error_message.map(|message| {
                        label()
                            .text(message)
                            .font_size(12.)
                            .color(Color::from_rgb(238, 125, 125))
                            .into_element()
                    }))
                    .child(rect().height(Size::flex(1.)))
                    .child(
                        rect()
                            .width(Size::fill())
                            .horizontal()
                            .cross_align(Alignment::Center)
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
                                rect().width(Size::px(164.)).into_element()
                            })
                            .child(rect().width(Size::flex(1.)))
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
            .into_element()
    }
}

fn welcome_content() -> impl IntoElement {
    rect()
        .width(Size::fill())
        .vertical()
        .spacing(9.)
        .child(
            label()
                .text("Your Roblox launcher, without the clutter.")
                .font_size(18.)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(TEXT),
        )
        .child(
            label()
                .text("Use one place to open Player or Studio, then reach the existing Loowpy tools when you need them.")
                .font_size(12.)
                .color(SECONDARY),
        )
        .child(
            label()
                .text("Your current Roblox installation and existing Loowpy settings are left in place.")
                .font_size(11.)
                .color(SECONDARY),
        )
}

fn folder_content(directory: State<String>) -> impl IntoElement {
    rect()
        .width(Size::fill())
        .vertical()
        .spacing(10.)
        .child(
            label()
                .text("Launcher profile folder")
                .font_size(14.)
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
                .text("The folder will be created when setup finishes.")
                .font_size(11.)
                .color(SECONDARY),
        )
}

fn review_content(directory: State<String>) -> impl IntoElement {
    let path = directory.read().clone();

    rect()
        .width(Size::fill())
        .vertical()
        .spacing(8.)
        .child(
            label()
                .text("Profile folder")
                .font_size(11.)
                .color(SECONDARY),
        )
        .child(label().text(path).font_size(13.).color(TEXT))
        .child(rect().height(Size::px(8.)))
        .child(
            label()
                .text("Player and Studio installations are managed separately by the existing Loowpy engine.")
                .font_size(11.)
                .color(SECONDARY),
        )
}
