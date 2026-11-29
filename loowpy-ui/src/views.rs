use freya::prelude::*;

use crate::theme::*;
use crate::widgets::*;

fn gradient_block(index: usize, height: f32, radius: f32) -> Rect {
    let (top, bottom) = hero_palette(index);
    rect()
        .height(Size::px(height))
        .width(Size::fill())
        .background(LinearGradient::new().angle(180.).stop((top, 0.)).stop((bottom, 100.)))
        .corner_radius(radius)
}

fn art_bytes(index: usize) -> &'static [u8] {
    match index % 4 {
        0 => include_bytes!("../assets/art1.png"),
        1 => include_bytes!("../assets/art2.png"),
        2 => include_bytes!("../assets/art3.png"),
        _ => include_bytes!("../assets/art4.png"),
    }
}

fn art_tile(index: usize) -> impl IntoElement {
    let (top, bottom) = hero_palette(index);
    rect()
        .width(Size::fill())
        .height(Size::px(60.))
        .background(LinearGradient::new().angle(140.).stop((top, 0.)).stop((bottom, 100.)))
        .corner_radius(10.)
}

#[derive(PartialEq, Clone, Copy)]
pub struct HomeView;

impl Component for HomeView {
    fn render(&self) -> impl IntoElement {
        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::percent(64.))
                    .background(LinearGradient::new().angle(160.)
                        .stop((Color::from_rgb(14, 24, 46), 0.))
                        .stop((Color::from_rgb(26, 30, 62), 45.))
                        .stop((Color::from_rgb(64, 30, 76), 100.)))
                    .child(
                        rect()
                            .vertical()
                            .width(Size::fill())
                            .height(Size::fill())
                            .padding(Gaps::new(0., 48., 0., 48.))
                            .main_align(Alignment::End)
                            .spacing(14.)
                            .child(label().text("2.12.0").font_size(60.).font_weight(FontWeight::BOLD).color(ON_ACCENT))
                            .child(label().text("Roblox Player · Windows").font_size(18.).color(Color::from_argb(220, 255, 255, 255)))
                            .child(
                                rect().horizontal().spacing(12.).height(Size::px(44.)).child(
                                    primary_button("Launch", (move |_| {}).into()),
                                ).child(
                                    secondary_button("Configure", (move |_| {}).into()),
                                ),
                            ),
                    ),
            )
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::percent(36.))
                    .padding(Gaps::new(20., 48., 28., 48.))
                    .spacing(18.)
                    .child(version_card(0, "2.12.0", "Windows Player", true))
                    .child(version_card(1, "2.11.4", "Windows Player", false))
                    .child(version_card(2, "2.10.1", "Windows Player", false))
                    .child(
                        rect()
                            .width(Size::px(120.))
                            .height(Size::fill())
                            .background(COMPONENT)
                            .border(border())
                            .corner_radius(14.)
                            .center()
                            .child(label().text("⋮").font_size(34.).color(TEXT)),
                    ),
            )
    }
}

fn version_card(index: usize, version: &'static str, kind: &'static str, selected: bool) -> impl IntoElement {
    rect()
        .width(Size::px(190.))
        .height(Size::fill())
        .background(CARD)
        .border(if selected { accent_border() } else { border() })
        .corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(10.))
        .vertical()
        .spacing(8.)
        .child(
            rect().width(Size::fill()).height(Size::px(90.)).corner_radius(12.)
                .background(LinearGradient::new().angle(140.)
                    .stop((hero_palette(index).0, 0.)).stop((hero_palette(index).1, 100.))),
        )
        .child(label().text(version).font_size(22.).font_weight(FontWeight::BOLD).color(TEXT))
        .child(label().text(kind).font_size(12.).color(SECONDARY))
}

#[derive(PartialEq, Clone, Copy)]
pub struct VersionsView;

impl Component for VersionsView {
    fn render(&self) -> impl IntoElement {
        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .padding(Gaps::new(24., 48., 32., 48.))
            .vertical()
            .spacing(16.)
            .child(label().text("← Back to Home").font_size(13.).color(SECONDARY))
            .child(label().text("Versions").font_size(42.).font_weight(FontWeight::BOLD).color(TEXT))
            .child(label().text("Pick the Roblox build and bootstrapper preferences you want Loowpy to use.").font_size(14.).color(SECONDARY))
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::flex(1.))
                    .spacing(18.)
                    .child(
                        rect()
                            .width(Size::px(430.))
                            .height(Size::fill())
                            .vertical()
                            .spacing(10.)
                            .child(
                                rect().horizontal().width(Size::fill()).height(Size::px(120.)).spacing(10.)
                                    .child(grid_tile(0, "Version 2.12.0", "Stable"))
                                    .child(grid_tile(1, "Version 2.11.4", "Stable")),
                            )
                            .child(
                                rect().horizontal().width(Size::fill()).height(Size::px(120.)).spacing(10.)
                                    .child(grid_tile(2, "Version 1.21.11", "Legacy"))
                                    .child(grid_tile(3, "Studio 2.12.0", "Beta")),
                            ),
                    )
                    .child(detail_panel()),
            )
    }
}

fn grid_tile(index: usize, text: &'static str, tag: &'static str) -> impl IntoElement {
    let (top, bottom) = hero_palette(index);
    rect()
        .width(Size::px(210.))
        .height(Size::fill())
        .background(CARD)
        .border(border())
        .corner_radius(RADIUS)
        .padding(Gaps::new_all(8.))
        .vertical()
        .spacing(6.)
        .child(
            rect().width(Size::fill()).height(Size::px(60.)).corner_radius(8.)
                .background(LinearGradient::new().angle(140.).stop((top, 0.)).stop((bottom, 100.)))
                .child(
                    rect().width(Size::px(62.)).height(Size::px(20.)).corner_radius(10.)
                        .background(Color::from_argb(180, 90, 110, 240)).center()
                        .child(label().text(tag).font_size(9.).color(ON_ACCENT)),
                ),
        )
        .child(label().text(text).font_size(13.).font_weight(FontWeight::SEMI_BOLD).color(TEXT))
}

fn version_tile(index: usize, text: &'static str, tag: &'static str) -> impl IntoElement {
    rect()
        .width(Size::fill())
        .height(Size::px(80.))
        .background(CARD)
        .border(border())
        .corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(8.))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(12.)
        .child(
            rect()
                .width(Size::px(90.))
                .height(Size::px(56.))
                .background(LinearGradient::new().angle(140.)
                    .stop((hero_palette(index).0, 0.))
                    .stop((hero_palette(index).1, 100.)))
                .corner_radius(10.)
                .child(
                    rect()
                        .height(Size::px(22.))
                        .width(Size::px(70.))
                        .background(Color::from_argb(180, 90, 110, 240))
                        .corner_radius(11.)
                        .position(Position::new_absolute().top(10.).left(10.))
                        .center()
                        .child(label().text(tag).font_size(11.).color(ON_ACCENT)),
                ),
        )
        .child(label().text(text).font_size(20.).font_weight(FontWeight::BOLD).color(TEXT))
}

fn detail_panel() -> impl IntoElement {
    rect()
        .width(Size::px(360.))
        .height(Size::fill())
        .background(CARD)
        .border(border())
        .corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(12.))
        .vertical()
        .spacing(8.)
        .child(gradient_block(2, 100., 12.))
        .child(label().text("Mounts of Mayhem").font_size(24.).font_weight(FontWeight::BOLD).color(TEXT))
        .child(
            rect().horizontal().spacing(8.)
                .child(pill("Player", true, (move |_| {}).into()))
                .child(pill("Studio", false, (move |_| {}).into()))
                .child(pill("Legacy", false, (move |_| {}).into())),
        )
        .child(label().text("Fast flags, mod presets and presence in one place.").font_size(11.).color(SECONDARY))
        .child(
            rect().horizontal().width(Size::fill()).height(Size::px(36.))
                .child(label().text("Version").font_size(13.).color(TEXT))
                .child(rect().width(Size::flex(1.)))
                .child(rect().height(Size::px(32.)).width(Size::px(110.)).background(COMPONENT).border(border()).corner_radius(8.).center()
                    .child(label().text("2.12.0  ▾").font_size(12.).color(TEXT))),
        )
        .child(rect().height(Size::flex(1.)))
        .child(
            rect().horizontal().spacing(10.).height(Size::px(42.))
                .child(primary_button("Launch", (move |_| {}).into()))
                .child(secondary_button("View", (move |_| {}).into())),
        )
}

#[derive(PartialEq, Clone, Copy)]
pub struct BrowseView;

impl Component for BrowseView {
    fn render(&self) -> impl IntoElement {
        let mut provider = use_state(|| 0usize);
        let categories = ["Avatar", "Audio", "Gameplay", "UI", "Utility", "Optimization", "Social", "Storage", "Technology"];
        let mods = [
            ("Fast Flags", "loowpy", "218.6M"),
            ("Mod Presets", "loowpy", "195.7M"),
            ("Discord Presence", "loowpy", "152.6M"),
            ("Cursor Pack", "loowpy", "88.4M"),
            ("Retro Sounds", "loowpy", "61.2M"),
            ("Custom Themes", "loowpy", "40.1M"),
        ];
        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .padding(Gaps::new(24., 48., 28., 48.))
            .vertical()
            .spacing(14.)
            .child(label().text("← Back to Versions").font_size(13.).color(SECONDARY))
            .child(label().text("Browse Mods").font_size(42.).font_weight(FontWeight::BOLD).color(TEXT))
            .child(rect().horizontal().spacing(10.).height(Size::px(30.))
                .child(label().text("for").font_size(14.).color(TEXT))
                .child(pill("2.12.0 · Windows Player", true, (move |_| {}).into())))
            .child(
                rect().horizontal().width(Size::fill()).height(Size::px(42.)).spacing(10.)
                    .child(pill("⊞", true, (move |_| {}).into()))
                    .child(pill("☰", false, (move |_| {}).into()))
                    .child(pill("Modrinth", true, (move |_| {}).into()))
                    .child(pill("CurseForge", false, (move |_| {}).into()))
                    .child(search_field()),
            )
            .child(
                rect().horizontal().width(Size::fill()).height(Size::flex(1.)).spacing(20.)
                    .child(
                        rect().width(Size::px(180.)).height(Size::fill()).vertical().spacing(10.)
                            .child(label().text("CATEGORIES").font_size(11.).color(SECONDARY))
                            .children(categories.iter().enumerate().map(|(i, name)| {
                                let mut p = provider;
                                let active = *provider.read() == i;
                                rect().height(Size::px(26.)).cursor(CursorIcon::Pointer)
                                    .on_press(move |_| p.set(i))
                                    .child(label().text(*name).font_size(13.).color(if active { TEXT } else { SECONDARY }))
                            })),
                    )
                    .child(
                        rect().width(Size::px(630.)).height(Size::fill()).vertical().spacing(12.)
                            .child(
                                rect().horizontal().width(Size::fill()).height(Size::px(150.)).spacing(14.)
                                    .children(mods.iter().enumerate().take(3).map(|(i, m)| mod_card(i, m.0, m.1, m.2))),
                            )
                            .child(
                                rect().horizontal().width(Size::fill()).height(Size::px(150.)).spacing(14.)
                                    .children(mods.iter().enumerate().skip(3).map(|(i, m)| mod_card(i + 3, m.0, m.1, m.2))),
                            )
                            .child(
                                rect().horizontal().width(Size::fill()).height(Size::px(38.)).center().spacing(8.)
                                    .child(pill("«", false, (move |_| {}).into()))
                                    .child(pill("1", true, (move |_| {}).into()))
                                    .child(pill("2", false, (move |_| {}).into()))
                                    .child(pill("3", false, (move |_| {}).into()))
                                    .child(pill("»", false, (move |_| {}).into())),
                            ),
                    ),
            )
    }
}

fn mod_card(index: usize, name: &'static str, author: &'static str, downloads: &'static str) -> impl IntoElement {
    rect()
        .width(Size::px(196.))
        .height(Size::px(150.))
        .background(CARD)
        .border(border())
        .corner_radius(RADIUS)
        .vertical()
        .child(art_tile(index))
        .child(
            rect().vertical().padding(Gaps::new(8., 12., 8., 12.)).spacing(3.)
                .child(label().text(name).font_size(14.).font_weight(FontWeight::SEMI_BOLD).color(TEXT))
                .child(label().text(format!("by {}", author)).font_size(11.).color(ACCENT_SOFT))
                .child(label().text(downloads).font_size(10.).color(SECONDARY))
                .child(
                    rect().width(Size::px(66.)).height(Size::px(20.)).center()
                        .background(ACCENT).corner_radius(10.)
                        .child(label().text("Bundled").font_size(9.).color(ON_ACCENT)),
                ),
        )
}

#[derive(PartialEq, Clone, Copy)]
pub struct StatsView;

impl Component for StatsView {
    fn render(&self) -> impl IntoElement {
        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .padding(Gaps::new(24., 48., 28., 48.))
            .vertical()
            .spacing(16.)
            .child(label().text("← Back to Home").font_size(13.).color(SECONDARY))
            .child(label().text("Stats").font_size(42.).font_weight(FontWeight::BOLD).color(TEXT))
            .child(
                rect().horizontal().width(Size::fill()).height(Size::px(92.)).spacing(14.)
                    .child(stat_card("Total playtime", "27m"))
                    .child(stat_card("Sessions", "2"))
                    .child(stat_card("Avg / session", "13m"))
                    .child(stat_card("Active days", "2"))
                    .child(stat_card("Server joins", "2")),
            )
            .child(
                rect().horizontal().width(Size::fill()).height(Size::flex(1.)).spacing(14.)
                    .child(chart_panel("When you play", "Most active on Thu"))
                    .child(chart_panel("Daily playtime", "27m · Jul 22 – Jul 30")),
            )
    }
}

fn stat_card(title: &'static str, value: &'static str) -> impl IntoElement {
    rect().width(Size::px(154.)).height(Size::fill()).background(CARD).border(border()).corner_radius(RADIUS)
        .padding(Gaps::new_all(10.)).vertical().spacing(4.)
        .child(label().text(title).font_size(11.).color(SECONDARY))
        .child(label().text(value).font_size(24.).font_weight(FontWeight::BOLD).color(TEXT))
}

fn chart_panel(title: &'static str, subtitle: &'static str) -> impl IntoElement {
    rect().width(Size::px(410.)).height(Size::fill()).background(CARD).border(border()).corner_radius(RADIUS)
        .padding(Gaps::new_all(14.)).vertical().spacing(8.)
        .child(label().text(title).font_size(16.).font_weight(FontWeight::SEMI_BOLD).color(TEXT))
        .child(label().text(subtitle).font_size(11.).color(SECONDARY))
        .child(
            rect().horizontal().width(Size::fill()).height(Size::px(18.)).spacing(8.)
                .child(label().text("Mon").font_size(9.).color(SECONDARY))
                .child(label().text("Tue").font_size(9.).color(SECONDARY))
                .child(label().text("Wed").font_size(9.).color(SECONDARY))
                .child(label().text("Thu").font_size(9.).color(SECONDARY))
                .child(label().text("Fri").font_size(9.).color(SECONDARY))
                .child(label().text("Sat").font_size(9.).color(SECONDARY)),
        )
        .child(bar(25.)).child(bar(62.)).child(bar(95.)).child(bar(40.)).child(bar(18.)).child(bar(70.))
}

fn bar(width: f32) -> impl IntoElement {
    rect().height(Size::px(16.)).width(Size::percent(width)).background(ACCENT).corner_radius(6.)
}
