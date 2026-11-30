use crate::legacy;
use crate::theme::*;
use crate::widgets::*;
use freya::prelude::*;

fn art_bytes(index: usize) -> &'static [u8] {
    match index % 4 {
        0 => include_bytes!("../assets/art1.png"),
        1 => include_bytes!("../assets/art2.png"),
        2 => include_bytes!("../assets/art3.png"),
        _ => include_bytes!("../assets/art4.png"),
    }
}

#[derive(PartialEq)]
pub struct HomeView {
    pub status: State<Option<String>>,
}

impl Component for HomeView {
    fn render(&self) -> impl IntoElement {
        let mut status = self.status;
        let backend_available = legacy::find_legacy_launcher().is_some();

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background(PAGE)
            .padding(Gaps::new(30., 32., 30., 32.))
            .vertical()
            .spacing(22.)
            .child(page_header(
                "HOME",
                "Your Roblox hub",
                "Player and Studio, with your Loowpy tools close at hand.",
            ))
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::px(270.))
                    .background(Color::from_rgb(17, 35, 54))
                    .corner_radius(RADIUS_LARGE)
                    .child(
                        rect()
                            .position(Position::new_absolute().top(0.).left(0.))
                            .layer(Layer::Relative(-1))
                            .child(art_image_cover(
                                include_bytes!("../assets/hero.png"),
                                270.,
                                RADIUS_LARGE,
                            )),
                    )
                    .child(
                        rect()
                            .position(Position::new_absolute().top(0.).left(0.))
                            .width(Size::fill())
                            .height(Size::fill())
                            .background(Color::from_argb(125, 6, 13, 22))
                            .corner_radius(RADIUS_LARGE),
                    )
                    .child(
                        rect()
                            .width(Size::fill())
                            .height(Size::fill())
                            .padding(Gaps::new(28., 30., 28., 30.))
                            .vertical()
                            .main_align(Alignment::End)
                            .spacing(9.)
                            .child(
                                label()
                                    .text("PLAY. CREATE. CUSTOMIZE.")
                                    .font_size(10.)
                                    .font_weight(FontWeight::BOLD)
                                    .color(Color::from_rgb(190, 218, 244)),
                            )
                            .child(
                                label()
                                    .text("Everything starts here.")
                                    .font_size(32.)
                                    .font_weight(FontWeight::BOLD)
                                    .color(ON_ACCENT),
                            )
                            .child(
                                label()
                                    .text(if backend_available {
                                        "Loowpy's launch engine is available."
                                    } else {
                                        "The launch engine was not found beside this app."
                                    })
                                    .font_size(13.)
                                    .color(Color::from_rgb(226, 234, 242)),
                            ),
                    ),
            )
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::px(214.))
                    .spacing(18.)
                    .child(launch_card(
                        0,
                        "Roblox Player",
                        "Jump into an experience.",
                        "Launch Player",
                        &["-player"],
                        self.status,
                    ))
                    .child(launch_card(
                        1,
                        "Roblox Studio",
                        "Build and edit experiences.",
                        "Launch Studio",
                        &["-studio"],
                        self.status,
                    )),
            )
            .maybe_child((!backend_available).then(|| {
                label()
                    .text("Place Loowpy.UI.exe beside Loowpy.exe, or set LOOWPY_LEGACY_LAUNCHER.")
                    .font_size(11.)
                    .color(SECONDARY)
                    .into_element()
            }))
    }
}

fn launch_card(
    index: usize,
    title: &'static str,
    description: &'static str,
    button_text: &'static str,
    args: &'static [&'static str],
    status: State<Option<String>>,
) -> impl IntoElement {
    let mut status = status;

    rect()
        .width(Size::flex(1.))
        .height(Size::fill())
        .background(CARD)
        .border(border())
        .corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(12.))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(16.)
        .child(art_image(art_bytes(index), 152., 10.))
        .child(
            rect()
                .width(Size::flex(1.))
                .height(Size::fill())
                .vertical()
                .main_align(Alignment::Center)
                .spacing(7.)
                .child(
                    label()
                        .text(title)
                        .font_size(19.)
                        .font_weight(FontWeight::BOLD)
                        .color(TEXT),
                )
                .child(label().text(description).font_size(12.).color(SECONDARY))
                .child(rect().height(Size::px(8.)))
                .child(primary_button(
                    button_text,
                    (move |_| match legacy::launch(args) {
                        Ok(()) => status.set(Some(format!("{title} launch requested."))),
                        Err(error) => status.set(Some(error)),
                    })
                    .into(),
                )),
        )
}

#[derive(PartialEq)]
pub struct VersionsView {
    pub status: State<Option<String>>,
}

impl Component for VersionsView {
    fn render(&self) -> impl IntoElement {
        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background(PAGE)
            .padding(Gaps::new(30., 32., 30., 32.))
            .vertical()
            .spacing(22.)
            .child(page_header(
                "PLAYER & STUDIO",
                "Choose your destination",
                "Launch requests are handled by the installed Loowpy engine.",
            ))
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::px(310.))
                    .horizontal()
                    .spacing(18.)
                    .child(launch_card(
                        0,
                        "Roblox Player",
                        "Play Roblox experiences.",
                        "Launch Player",
                        &["-player"],
                        self.status,
                    ))
                    .child(launch_card(
                        1,
                        "Roblox Studio",
                        "Create and publish experiences.",
                        "Launch Studio",
                        &["-studio"],
                        self.status,
                    )),
            )
            .child(
                label()
                    .text("Version discovery and installation details are still provided by the existing backend.")
                    .font_size(11.)
                    .color(SECONDARY),
            )
    }
}

#[derive(PartialEq)]
pub struct BrowseView {
    pub status: State<Option<String>>,
}

impl Component for BrowseView {
    fn render(&self) -> impl IntoElement {
        let mut status = self.status;

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background(PAGE)
            .padding(Gaps::new(30., 32., 30., 32.))
            .vertical()
            .spacing(22.)
            .child(page_header(
                "TOOLS",
                "Loowpy tools",
                "Open tools that are already available in the installed launcher engine.",
            ))
            .child(
                rect()
                    .width(Size::fill())
                    .background(CARD)
                    .border(border())
                    .corner_radius(RADIUS_LARGE)
                    .padding(Gaps::new_all(20.))
                    .vertical()
                    .spacing(8.)
                    .child(
                        label()
                            .text("Advanced launcher settings")
                            .font_size(17.)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(TEXT),
                    )
                    .child(
                        label()
                            .text("Manage FastFlags, Roblox modifications, integrations and other engine options in the existing settings panel.")
                            .font_size(12.)
                            .color(SECONDARY),
                    )
                    .child(secondary_button(
                        "Open settings",
                        (move |_| match legacy::launch(&["-menu"]) {
                            Ok(()) => status.set(Some("Opening the installed settings panel.".to_owned())),
                            Err(error) => status.set(Some(error)),
                        })
                        .into(),
                    )),
            )
            .child(
                rect()
                    .width(Size::fill())
                    .background(CARD)
                    .border(border())
                    .corner_radius(RADIUS_LARGE)
                    .padding(Gaps::new_all(20.))
                    .vertical()
                    .spacing(8.)
                    .child(
                        label()
                            .text("Activity watcher")
                            .font_size(17.)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(TEXT),
                    )
                    .child(
                        label()
                            .text("Run Loowpy's existing watcher for session and server activity.")
                            .font_size(12.)
                            .color(SECONDARY),
                    )
                    .child(primary_button(
                        "Start watcher",
                        (move |_| match legacy::launch(&["-watcher"]) {
                            Ok(()) => status.set(Some("Activity watcher started.".to_owned())),
                            Err(error) => status.set(Some(error)),
                        })
                        .into(),
                    )),
            )
    }
}

#[derive(PartialEq)]
pub struct StatsView {
    pub status: State<Option<String>>,
}

impl Component for StatsView {
    fn render(&self) -> impl IntoElement {
        let mut status = self.status;

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background(PAGE)
            .padding(Gaps::new(30., 32., 30., 32.))
            .vertical()
            .spacing(22.)
            .child(page_header(
                "ACTIVITY",
                "Session activity",
                "The installed Loowpy watcher remains the source of activity data.",
            ))
            .child(
                rect()
                    .width(Size::fill())
                    .background(CARD)
                    .border(border())
                    .corner_radius(RADIUS_LARGE)
                    .padding(Gaps::new_all(22.))
                    .vertical()
                    .spacing(10.)
                    .child(
                        label()
                            .text("Activity dashboard")
                            .font_size(18.)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(TEXT),
                    )
                    .child(
                        label()
                            .text("Session history and live server details are not connected to this Rust screen yet. Start the existing watcher to keep using Loowpy's current activity integration.")
                            .font_size(12.)
                            .color(SECONDARY),
                    )
                    .child(primary_button(
                        "Start activity watcher",
                        (move |_| match legacy::launch(&["-watcher"]) {
                            Ok(()) => status.set(Some("Activity watcher started.".to_owned())),
                            Err(error) => status.set(Some(error)),
                        })
                        .into(),
                    )),
            )
    }
}
