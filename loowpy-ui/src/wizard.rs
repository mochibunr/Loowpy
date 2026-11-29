use freya::prelude::*;

use crate::theme::*;
use crate::FadeIn;
use crate::widgets::*;

const STEPS: [&str; 6] = ["Welcome", "Language", "Location", "Preferences", "Account", "Summary"];

fn progress_bar(index: usize, current: usize, mut step: State<usize>) -> impl IntoElement {
    rect().height(Size::px(4.)).width(Size::flex(1.))
        .background(if index <= current { ACCENT } else { COMPONENT })
        .corner_radius(2.)
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| step.set(index))
}

#[derive(PartialEq, Clone, Copy)]
pub struct SetupWizard {
    pub initial_step: usize,
}

impl Component for SetupWizard {
    fn render(&self) -> impl IntoElement {
        let mut step = use_state(|| self.initial_step.min(STEPS.len() - 1));
        let mut toggles = use_state(|| [true, true, false]);
        let current = *step.read();

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            // The form column fills the window; its left padding leaves room for the art panel.
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::fill())
                    .padding(Gaps::new(0., 56., 0., 500.))
                    .vertical()
                    .spacing(18.)
                    .child(
                        rect().horizontal().height(Size::px(30.)).cross_align(Alignment::Center).spacing(8.)
                            .child(progress_bar(0, current, step))
                            .child(progress_bar(1, current, step))
                            .child(progress_bar(2, current, step))
                            .child(progress_bar(3, current, step))
                            .child(progress_bar(4, current, step))
                            .child(progress_bar(5, current, step)),
                    )
                    .child(FadeIn { key: current as u32, content: step_content(current, toggles).into_element() })
                    .child(rect().height(Size::px(12.)))
                    .child(
                        rect().horizontal().height(Size::px(46.)).spacing(12.)
                            .child(if current > 0 {
                                secondary_button("Back", (move |_| step.set(current - 1)).into()).into_element()
                            } else {
                                rect().width(Size::px(120.)).into_element()
                            })
                            .child(primary_button(
                                if current + 1 == STEPS.len() { "Finish" } else { "Continue" },
                                (move |_| {
                                    if current + 1 < STEPS.len() { step.set(current + 1) }
                                }).into(),
                            )),
                    ),
            )
            // Art panel overlays the left side.
            .child(
                rect()
                    .width(Size::px(420.))
                    .height(Size::fill())
                    .position(Position::new_absolute().top(0.).left(0.))
                    .background(Color::from_rgb(16, 30, 58))
                    .child(
                        rect().position(Position::new_absolute().top(0.).left(0.))
                            .layer(Layer::Relative(-1))
                            .child(art_image(include_bytes!("../assets/hero.png"), 540., 0.)),
                    )
                    .child(rect().position(Position::new_absolute().top(0.).left(0.))
                        .background(Color::from_argb(170, 12, 18, 30)))
                    .child(
                        rect().width(Size::px(110.)).height(Size::px(110.))
                            .background(Color::from_argb(70, 90, 140, 255)).corner_radius(14.)
                            .position(Position::new_absolute().top(120.).left(60.)),
                    )
                    .child(
                        rect().width(Size::px(70.)).height(Size::px(70.))
                            .background(Color::from_argb(80, 210, 130, 180)).corner_radius(10.)
                            .position(Position::new_absolute().top(280.).left(190.)),
                    )
                    .child(
                        label().text("LOOWPY").font_size(34.).font_weight(FontWeight::BOLD).color(ON_ACCENT)
                            .position(Position::new_absolute().bottom(70.).left(44.)),
                    )
                    .child(
                        label().text("A better way to launch Roblox.").font_size(15.).color(Color::from_argb(220, 255, 255, 255))
                            .position(Position::new_absolute().bottom(38.).left(44.)),
                    ),
            )
    }
}

fn step_content(step: usize, toggles: State<[bool; 3]>) -> impl IntoElement {
    let (title, subtitle) = match step {
        0 => ("Welcome to Loowpy", "A few quick choices and you're ready to go."),
        1 => ("Choose your language", "Loowpy is available in more than 40 languages."),
        2 => ("Installation location", "Pick where Loowpy and its Roblox builds will live."),
        3 => ("Preferences", "Tailor the launcher to the way you play."),
        4 => ("Link your account", "Optional — used for Discord presence and statistics."),
        _ => ("All set", "Review your choices and finish the setup."),
    };

    rect()
        .vertical()
        .spacing(14.)
        .child(label().text(format!("Step {} of {}", step + 1, STEPS.len())).font_size(13.).color(SECONDARY))
        .child(label().text(title).font_size(38.).font_weight(FontWeight::BOLD).color(TEXT))
        .child(label().text(subtitle).font_size(15.).color(SECONDARY))
        .child(rect().height(Size::px(10.)))
        .child(match step {
            0 => info_card("Fast, portable and open source", "Roblox builds, fast flags and mod presets in one place.").into_element(),
            1 => choice_card("English (US)", "Other languages can be changed later in Settings.").into_element(),
            2 => info_card("%LOCALAPPDATA%\\Loowpy", "Default install directory · 2.4 GB free").into_element(),
            3 => preferences(toggles).into_element(),
            4 => info_card("Discord Rich Presence", "Show friends what you are playing. No account data is stored.").into_element(),
            _ => summary_card().into_element(),
        })
}

fn info_card(title: &'static str, body: &'static str) -> impl IntoElement {
    rect().width(Size::fill()).height(Size::px(110.)).background(CARD).border(border()).corner_radius(RADIUS)
        .padding(Gaps::new_all(18.)).vertical().spacing(8.)
        .child(label().text(title).font_size(19.).font_weight(FontWeight::SEMI_BOLD).color(TEXT))
        .child(label().text(body).font_size(12.).color(SECONDARY))
}

fn choice_card(title: &'static str, body: &'static str) -> impl IntoElement {
    rect().width(Size::fill()).height(Size::px(90.)).background(COMPONENT).border(accent_border()).corner_radius(RADIUS)
        .padding(Gaps::new_all(18.)).vertical().spacing(6.)
        .child(label().text(title).font_size(18.).font_weight(FontWeight::SEMI_BOLD).color(TEXT))
        .child(label().text(body).font_size(12.).color(SECONDARY))
}

fn preferences(toggles: State<[bool; 3]>) -> impl IntoElement {
    let labels = ["Auto-update Roblox builds", "Enable Discord presence", "Allow mod presets"];
    let mut t = toggles;
    rect().width(Size::fill()).vertical().spacing(10.)
        .children((0..3).map(|i| {
            let mut value = t;
            let on = t.read()[i];
            rect().height(Size::px(52.)).width(Size::fill()).background(CARD).border(border()).corner_radius(10.)
                .padding(Gaps::new_symmetric(16., 0.)).horizontal().cross_align(Alignment::Center)
                .child(label().text(labels[i]).font_size(13.).color(TEXT))
                .child(rect().width(Size::flex(1.)))
                .child(
                    rect().cursor(CursorIcon::Pointer).on_press(move |_| {
                        let mut next = *value.read();
                        next[i] = !next[i];
                        value.set(next);
                    }).child(toggle_value(on)),
                )
        }))
}

fn toggle_value(on: bool) -> impl IntoElement {
    rect().width(Size::px(40.)).height(Size::px(22.)).padding(Gaps::new_all(3.))
        .background(if on { ACCENT } else { COMPONENT }).border(border()).corner_radius(11.)
        .child(rect().width(Size::px(16.)).height(Size::px(16.)).background(ON_ACCENT)
            .corner_radius(8.).offset_x(if on { 18. } else { 0. }))
}

fn summary_card() -> impl IntoElement {
    rect().width(Size::fill()).vertical().spacing(10.)
        .child(info_card("Language", "English (US)"))
        .child(info_card("Install location", "%LOCALAPPDATA%\\Loowpy"))
        .child(info_card("Preferences", "Auto-update on · Discord presence on"))
}
