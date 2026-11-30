#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod config;
mod legacy;
mod settings;
mod theme;
mod views;
mod widgets;
mod wizard;

use config::AppConfig;
use freya::components::{TitlebarAction, TitlebarButton};
use freya::prelude::*;

use settings::SettingsView;
use theme::*;
use views::{BrowseView, HomeView, StatsView, VersionsView};
use wizard::SetupWizard;

#[derive(PartialEq, Clone, Copy)]
enum Screen {
    Home,
    Versions,
    Browse,
    Stats,
    Wizard,
    Settings,
}

impl Screen {
    fn parse() -> (Option<Self>, usize) {
        let mut screen = None;
        let mut step = 0;

        for argument in std::env::args().skip(1) {
            if let Some(value) = argument.strip_prefix("--screen=") {
                screen = Some(match value {
                    "versions" => Self::Versions,
                    "browse" => Self::Browse,
                    "stats" => Self::Stats,
                    "wizard" => Self::Wizard,
                    "settings" => Self::Settings,
                    _ => Self::Home,
                });
            }

            if let Some(value) = argument.strip_prefix("--wizard-step=") {
                step = value.parse().unwrap_or(0);
                screen = Some(Self::Wizard);
            }
        }

        (screen, step)
    }
}

struct LoowpyApp {
    screen_override: Option<Screen>,
    wizard_step: usize,
    config: AppConfig,
}

impl App for LoowpyApp {
    fn render(&self) -> impl IntoElement {
        let initial_screen = self.screen_override.unwrap_or_else(|| {
            if self.config.setup_complete {
                Screen::Home
            } else {
                Screen::Wizard
            }
        });

        let screen = use_state(|| initial_screen);
        let config = use_state(|| self.config.clone());
        let status = use_state(|| None::<String>);
        let current = *screen.read();

        let mut finish_screen = screen;
        let mut finish_config = config;
        let mut finish_status = status;
        let finish_setup = move |_| {
            let mut next = finish_config.read().clone();
            next.setup_complete = true;

            match next.save() {
                Ok(()) => {
                    finish_config.set(next);
                    finish_status.set(Some("Setup complete.".to_owned()));
                    finish_screen.set(Screen::Home);
                }
                Err(error) => finish_status.set(Some(error)),
            }
        };

        let page = match current {
            Screen::Home => HomeView { status }.into_element(),
            Screen::Versions => VersionsView { status }.into_element(),
            Screen::Browse => BrowseView { status }.into_element(),
            Screen::Stats => StatsView { status }.into_element(),
            Screen::Wizard => SetupWizard {
                initial_step: self.wizard_step,
                config,
                on_finish: finish_setup.into(),
            }
            .into_element(),
            Screen::Settings => SettingsView { config, status }.into_element(),
        };

        let status_message = status.read().clone();

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background(PAGE)
            .vertical()
            .child(titlebar())
            .child(if current == Screen::Wizard {
                page
            } else {
                rect()
                    .width(Size::fill())
                    .height(Size::fill())
                    .horizontal()
                    .child(sidebar(screen))
                    .child(
                        rect()
                            .width(Size::flex(1.))
                            .height(Size::fill())
                            .background(PAGE)
                            .child(page),
                    )
                    .into_element()
            })
            .maybe_child(status_message.map(status_banner))
    }
}

fn titlebar() -> Element {
    rect()
        .width(Size::fill())
        .height(Size::px(TITLEBAR_HEIGHT))
        .background(PAGE_ELEVATED)
        .horizontal()
        .cross_align(Alignment::Center)
        .padding(Gaps::new_symmetric(0., 16.))
        .child(
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .spacing(8.)
                .child(
                    rect()
                        .width(Size::px(24.))
                        .height(Size::px(24.))
                        .background(ACCENT)
                        .corner_radius(7.)
                        .center()
                        .child(
                            label()
                                .text("L")
                                .font_size(15.)
                                .font_weight(FontWeight::BOLD)
                                .color(ON_ACCENT),
                        ),
                )
                .child(
                    label()
                        .text("LOOWPY")
                        .font_size(15.)
                        .font_weight(FontWeight::BOLD)
                        .color(TEXT),
                ),
        )
        .child(
            rect()
                .width(Size::flex(1.))
                .height(Size::fill())
                .background(Color::TRANSPARENT)
                .window_drag(),
        )
        .child(titlebar_button(TitlebarAction::Minimize))
        .child(titlebar_button(TitlebarAction::Maximize))
        .child(
            TitlebarButton::new(TitlebarAction::Close)
                .width(Size::px(46.))
                .height(Size::px(TITLEBAR_HEIGHT))
                .background(PAGE_ELEVATED)
                .hover_background(Color::from_rgb(170, 45, 52)),
        )
        .into_element()
}

fn titlebar_button(action: TitlebarAction) -> TitlebarButton {
    TitlebarButton::new(action)
        .width(Size::px(46.))
        .height(Size::px(TITLEBAR_HEIGHT))
        .background(PAGE_ELEVATED)
        .hover_background(COMPONENT)
}

fn sidebar(mut screen: State<Screen>) -> Element {
    let current = *screen.read();

    rect()
        .width(Size::px(SIDEBAR_WIDTH))
        .height(Size::fill())
        .background(PAGE_ELEVATED)
        .padding(Gaps::new(20., 14., 18., 14.))
        .vertical()
        .spacing(7.)
        .child(
            label()
                .text("WORKSPACE")
                .font_size(10.)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(SECONDARY),
        )
        .child(sidebar_item("Home", "⌂", Screen::Home, current, screen))
        .child(sidebar_item("Player & Studio", "▤", Screen::Versions, current, screen))
        .child(sidebar_item("Tools", "✣", Screen::Browse, current, screen))
        .child(sidebar_item("Activity", "◷", Screen::Stats, current, screen))
        .child(rect().height(Size::flex(1.)))
        .child(
            rect()
                .width(Size::fill())
                .height(Size::px(1.))
                .background(Color::from_rgb(43, 59, 73)),
        )
        .child(sidebar_item("Settings", "⚙", Screen::Settings, current, screen))
        .child(
            label()
                .text("ROBLOX LAUNCHER")
                .font_size(9.)
                .color(SECONDARY),
        )
        .into_element()
}

fn sidebar_item(
    title: &'static str,
    glyph: &'static str,
    target: Screen,
    current: Screen,
    mut screen: State<Screen>,
) -> impl IntoElement {
    let active = current == target;

    rect()
        .width(Size::fill())
        .height(Size::px(44.))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(11.)
        .padding(Gaps::new_symmetric(12., 0.))
        .background(if active {
            Color::from_argb(42, 55, 126, 194)
        } else {
            Color::TRANSPARENT
        })
        .border(if active { accent_border() } else { Border::new() })
        .corner_radius(9.)
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| screen.set(target))
        .child(
            rect()
                .width(Size::px(24.))
                .height(Size::px(24.))
                .center()
                .child(
                    label()
                        .text(glyph)
                        .font_size(16.)
                        .color(if active { ACCENT_SOFT } else { SECONDARY }),
                ),
        )
        .child(
            label()
                .text(title)
                .font_size(13.)
                .font_weight(if active {
                    FontWeight::SEMI_BOLD
                } else {
                    FontWeight::MEDIUM
                })
                .color(if active { TEXT } else { SECONDARY }),
        )
}

fn status_banner(message: String) -> Element {
    rect()
        .position(Position::new_absolute().bottom(18.).left(236.))
        .layer(Layer::OverlayLevel(5))
        .max_width(Size::px(560.))
        .background(CARD)
        .border(border())
        .corner_radius(10.)
        .padding(Gaps::new_all(12.))
        .child(label().text(message).font_size(12.).color(TEXT))
        .into_element()
}

fn main() {
    let (screen_override, wizard_step) = Screen::parse();
    let config = AppConfig::load();

    let window = WindowConfig::new_app(LoowpyApp {
        screen_override,
        wizard_step,
        config,
    })
    .with_title("Loowpy")
    .with_size(1280., 820.)
    .with_min_size(1020., 680.)
    .with_decorations(false)
    .with_background(PAGE);

    launch(
        LaunchConfig::new()
            .with_window(window)
            .with_plugin(freya::borderless::BorderlessPlugin::new().with_corner_radius(10.)),
    );
}
