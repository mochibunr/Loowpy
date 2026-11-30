#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod config;
mod legacy;
mod settings;
mod theme;
mod views;
mod widgets;
mod wizard;

use config::AppConfig;
use freya::animation::*;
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

#[derive(PartialEq)]
pub struct FadeIn {
    pub key: u32,
    pub content: Element,
}

impl Component for FadeIn {
    fn render(&self) -> impl IntoElement {
        let animation = use_animation(|config| {
            config.on_creation(OnCreation::Run);
            AnimNum::new(0., 1.)
                .time(320)
                .ease(Ease::Out)
                .function(Function::Cubic)
        });

        let opacity = animation.get().value();

        rect()
            .key(self.key)
            .width(Size::fill())
            .height(Size::fill())
            .opacity(opacity)
            .child(self.content.clone())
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
                    finish_status.set(Some("Setup complete. Loowpy is ready.".to_owned()));
                    finish_screen.set(Screen::Home);
                }
                Err(error) => finish_status.set(Some(error)),
            }
        };

        let page = match current {
            Screen::Home => HomeView { config, status }.into_element(),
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
            .color(PAGE)
            .child(FadeIn {
                key: current as u32,
                content: page,
            })
            .maybe_child((current != Screen::Wizard).then(|| navbar(screen)))
            .maybe_child((current == Screen::Wizard).then(wizard_titlebar))
            .maybe_child(status_message.map(status_banner))
    }
}

fn navbar(mut screen: State<Screen>) -> impl IntoElement {
    let current = *screen.read();
    let over_art = current == Screen::Home;

    rect()
        .height(Size::px(NAVBAR_HEIGHT))
        .width(Size::fill())
        .position(Position::new_absolute().top(0.).left(0.))
        .layer(Layer::OverlayLevel(3))
        .background(if over_art {
            Color::TRANSPARENT
        } else {
            PAGE_ELEVATED
        })
        .horizontal()
        .cross_align(Alignment::Center)
        .padding(Gaps::new_symmetric(0., 40.))
        .child(
            label()
                .text("LOOWPY")
                .font_size(25.)
                .font_weight(FontWeight::BOLD)
                .color(TEXT),
        )
        .child(
            rect()
                .width(Size::flex(1.))
                .height(Size::fill())
                .background(Color::TRANSPARENT)
                .window_drag(),
        )
        .child(nav_link("Home", Screen::Home, current, screen))
        .child(nav_link("Versions", Screen::Versions, current, screen))
        .child(nav_link("Browse", Screen::Browse, current, screen))
        .child(nav_link("Stats", Screen::Stats, current, screen))
        .child(
            rect()
                .width(Size::flex(1.))
                .height(Size::fill())
                .background(Color::TRANSPARENT)
                .window_drag(),
        )
        .child(
            rect()
                .width(Size::px(38.))
                .height(Size::px(38.))
                .center()
                .corner_radius(8.)
                .cursor(CursorIcon::Pointer)
                .on_press(move |_| screen.set(Screen::Settings))
                .child(
                    label()
                        .text("⚙")
                        .font_size(19.)
                        .color(if current == Screen::Settings {
                            ACCENT
                        } else {
                            TEXT
                        }),
                ),
        )
        .child(window_controls())
}

fn nav_link(
    text: &'static str,
    target: Screen,
    current: Screen,
    mut screen: State<Screen>,
) -> impl IntoElement {
    let active = current == target;

    rect()
        .height(Size::fill())
        .width(Size::px(90.))
        .padding(Gaps::new_symmetric(10., 0.))
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| screen.set(target))
        .vertical()
        .main_align(Alignment::Center)
        .spacing(6.)
        .child(
            label()
                .text(text)
                .font_size(14.)
                .max_lines(1usize)
                .color(if active { TEXT } else { SECONDARY }),
        )
        .child(
            rect()
                .height(Size::px(2.))
                .width(Size::percent(if active { 100. } else { 0. }))
                .background(if active { ACCENT } else { Color::TRANSPARENT })
                .corner_radius(1.),
        )
}

pub(crate) fn window_controls() -> impl IntoElement {
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(7.)
        .child(control("−", move |_| {
            Platform::get().with_window(Platform::window_id(), |window| {
                window.set_minimized(true);
            });
        }))
        .child(control("□", move |_| {
            Platform::get().with_window(Platform::window_id(), |window| {
                window.set_maximized(!window.is_maximized());
            });
        }))
        .child(control("×", move |_| {
            Platform::get().close_window(Platform::window_id());
        }))
}

fn control(
    glyph: &'static str,
    on_press: impl FnMut(Event<PressEventData>) + 'static,
) -> impl IntoElement {
    rect()
        .width(Size::px(34.))
        .height(Size::px(32.))
        .center()
        .background(COMPONENT)
        .border(border())
        .corner_radius(8.)
        .cursor(CursorIcon::Pointer)
        .on_press(on_press)
        .child(label().text(glyph).font_size(17.).color(TEXT))
}

fn wizard_titlebar() -> Element {
    rect()
        .position(Position::new_absolute().top(0.).left(0.))
        .layer(Layer::OverlayLevel(4))
        .width(Size::fill())
        .height(Size::px(52.))
        .horizontal()
        .cross_align(Alignment::Center)
        .padding(Gaps::new_symmetric(0., 18.))
        .child(
            rect()
                .width(Size::flex(1.))
                .height(Size::fill())
                .background(Color::TRANSPARENT)
                .window_drag(),
        )
        .child(window_controls())
        .into_element()
}

fn status_banner(message: String) -> Element {
    rect()
        .position(Position::new_absolute().bottom(16.).left(24.))
        .layer(Layer::OverlayLevel(5))
        .max_width(Size::px(640.))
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
            .with_plugin(freya::borderless::BorderlessPlugin::new()),
    );
}
