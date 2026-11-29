mod settings;
mod theme;
mod views;
mod widgets;
mod wizard;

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
    fn parse() -> (Self, usize) {
        let mut screen = Screen::Home;
        let mut step = 0;
        for arg in std::env::args().skip(1) {
            if let Some(value) = arg.strip_prefix("--screen=") {
                screen = match value {
                    "versions" => Screen::Versions,
                    "browse" => Screen::Browse,
                    "stats" => Screen::Stats,
                    "wizard" => Screen::Wizard,
                    "settings" => Screen::Settings,
                    _ => Screen::Home,
                };
            }
            if let Some(value) = arg.strip_prefix("--wizard-step=") {
                step = value.parse().unwrap_or(0);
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
        let anim = use_animation(|conf| {
            conf.on_creation(OnCreation::Run);
            AnimNum::new(0., 1.).time(320).ease(Ease::Out).function(Function::Cubic)
        });
        let progress = anim.get().value();
        rect()
            .key(self.key)
            .width(Size::fill())
            .height(Size::fill())
            .opacity(progress)
            .child(self.content.clone())
    }
}

struct LoowpyApp {
    initial: Screen,
    wizard_step: usize,
}

impl App for LoowpyApp {
    fn render(&self) -> impl IntoElement {
        let mut screen = use_state(|| self.initial);
        let current = *screen.read();

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .maybe(current != Screen::Wizard, |el| {
                el.child(navbar(screen))
            })
            .child(FadeIn {
                key: current as u32 + self.wizard_step as u32 * 16,
                content: match current {
                    Screen::Home => HomeView.into_element(),
                    Screen::Versions => VersionsView.into_element(),
                    Screen::Browse => BrowseView.into_element(),
                    Screen::Stats => StatsView.into_element(),
                    Screen::Wizard => SetupWizard { initial_step: self.wizard_step }.into_element(),
                    Screen::Settings => SettingsView.into_element(),
                },
            })
    }
}

fn navbar(mut screen: State<Screen>) -> impl IntoElement {
    let current = *screen.read();
    rect()
        .height(Size::px(NAVBAR_HEIGHT))
        .width(Size::fill())
        .background(PAGE_ELEVATED)
        .horizontal()
        .cross_align(Alignment::Center)
        .padding(Gaps::new_symmetric(0., 40.))
        .window_drag()
        .child(label().text("LOOWPY").font_size(24.).font_weight(FontWeight::BOLD).color(TEXT))
        .child(rect().width(Size::px(50.)))
        .child(nav_link("Home", Screen::Home, current, screen))
        .child(nav_link("Versions", Screen::Versions, current, screen))
        .child(nav_link("Browse", Screen::Browse, current, screen))
        .child(nav_link("Stats", Screen::Stats, current, screen))
        .child(rect().width(Size::flex(1.)))
        .child(
            rect().width(Size::px(240.)).height(Size::fill()).horizontal()
                .position(Position::new_absolute().top(0.).right(40.))
                .main_align(Alignment::End).cross_align(Alignment::Center).spacing(10.)
                .child(rect().width(Size::px(24.)).height(Size::px(24.)).center()
                    .child(label().text("🔔").font_size(16.).color(TEXT)))
                .child(
                    rect().width(Size::px(30.)).height(Size::px(30.)).center()
                        .cursor(CursorIcon::Pointer).on_press(move |_| screen.set(Screen::Settings))
                        .child(label().text("⚙").font_size(18.).color(if current == Screen::Settings { ACCENT } else { TEXT })),
                )
                .child(rect().width(Size::px(24.)).height(Size::px(24.)).center()
                    .child(label().text("◉").font_size(18.).color(ACCENT_SOFT)))
                .child(window_controls()),
        )
        .child(
            rect().window_drag()
                .width(Size::window_percent(100.))
                .height(Size::px(NAVBAR_HEIGHT))
                .position(Position::new_absolute().top(0.).left(0.).right(0.)),
        )
}

fn nav_link(text: &'static str, target: Screen, current: Screen, mut screen: State<Screen>) -> impl IntoElement {
    let on = current == target;
    let anim = use_animation(|conf| {
        conf.on_creation(OnCreation::Run);
        AnimNum::new(0., 100.).time(260).ease(Ease::Out).function(Function::Cubic)
    });
    let underline = if on { anim.get().value() } else { 0. };
    rect()
        .height(Size::fill())
        .width(Size::px(90.))
        .padding(Gaps::new_symmetric(10., 0.))
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| screen.set(target))
        .vertical()
        .main_align(Alignment::Center)
        .spacing(6.)
        .child(label().text(text).font_size(14.).max_lines(1usize).color(if on { TEXT } else { SECONDARY }))
        .child(
            rect().height(Size::px(2.)).width(Size::percent(underline))
                .background(if on { ACCENT } else { Color::TRANSPARENT })
                .corner_radius(1.),
        )
}

fn window_controls() -> impl IntoElement {
    rect().horizontal().spacing(6.)
        .child(control("─", move |_| {
            Platform::get().with_window(Platform::window_id(), |win| win.set_minimized(true));
        }))
        .child(control("□", move |_| {
            Platform::get().with_window(Platform::window_id(), |win| {
                win.set_maximized(!win.is_maximized());
            });
        }))
        .child(control("✕", move |_| std::process::exit(0)))
}

fn control(glyph: &'static str, on_press: impl FnMut(Event<PressEventData>) + 'static) -> impl IntoElement {
    rect()
        .width(Size::px(30.))
        .height(Size::px(30.))
        .center()
        .corner_radius(6.)
        .cursor(CursorIcon::Pointer)
        .on_press(on_press)
        .child(label().text(glyph).font_size(14.).color(TEXT))
}

fn main() {
    let (initial, wizard_step) = Screen::parse();
    let window = WindowConfig::new_app(LoowpyApp { initial, wizard_step })
        .with_title("Loowpy")
        .with_size(940., 540.)
        .with_min_size(820., 500.)
        .with_decorations(false)
        .with_background(PAGE);
    launch(
        LaunchConfig::new()
            .with_window(window)
            .with_plugin(freya::borderless::BorderlessPlugin::new()),
    );
}
