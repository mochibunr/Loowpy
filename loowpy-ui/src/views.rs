use crate::config::AppConfig;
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
    pub config: State<AppConfig>,
    pub status: State<Option<String>>,
}

impl Component for HomeView {
    fn render(&self) -> impl IntoElement {
        let data_directory = self.config.read().data_directory.clone();
        let backend_available = legacy::find_legacy_launcher().is_some();
        let mut status = self.status;

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .vertical()
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::percent(64.))
                    .background(Color::from_rgb(14, 24, 46))
                    .child(
                        rect()
                            .position(Position::new_absolute().top(0.).left(0.))
                            .layer(Layer::Relative(-1))
                            .child(art_image_cover(
                                include_bytes!("../assets/hero.png"),
                                540.,
                                0.,
                            )),
                    )
                    .child(
                        rect()
                            .position(Position::new_absolute().top(0.).left(0.))
                            .height(Size::percent(100.))
                            .background(Color::from_argb(145, 10, 14, 26)),
                    )
                    .child(
                        rect()
                            .vertical()
                            .width(Size::fill())
                            .height(Size::fill())
                            .layer(Layer::Relative(1))
                            .padding(Gaps::new(0., 48., 34., 48.))
                            .main_align(Alignment::End)
                            .spacing(12.)
                            .child(
                                label()
                                    .text("ROBLOX PLAYER")
                                    .font_size(12.)
                                    .font_weight(FontWeight::SEMI_BOLD)
                                    .color(Color::from_argb(220, 220, 228, 255)),
                            )
                            .child(
                                label()
                                    .text("Ready when you are.")
                                    .font_size(54.)
                                    .font_weight(FontWeight::BOLD)
                                    .color(ON_ACCENT),
                            )
                            .child(
                                label()
                                    .text(if backend_available {
                                        "Your existing Loowpy bootstrapper is connected."
                                    } else {
                                        "The launch engine is not installed beside this UI yet."
                                    })
                                    .font_size(15.)
                                    .color(Color::from_argb(220, 255, 255, 255)),
                            )
                            .child(
                                rect()
                                    .horizontal()
                                    .spacing(12.)
                                    .height(Size::px(44.))
                                    .child(primary_button(
                                        "Launch Player",
                                        (move |_| match legacy::launch(&["-player"]) {
                                            Ok(()) => status.set(Some(
                                                "Roblox Player was handed to the Loowpy bootstrapper.".to_owned(),
                                            )),
                                            Err(error) => status.set(Some(error)),
                                        })
                                        .into(),
                                    ))
                                    .child(secondary_button(
                                        "Launch Studio",
                                        (move |_| match legacy::launch(&["-studio"]) {
                                            Ok(()) => status.set(Some(
                                                "Roblox Studio was handed to the Loowpy bootstrapper.".to_owned(),
                                            )),
                                            Err(error) => status.set(Some(error)),
                                        })
                                        .into(),
                                    )),
                            )
                            .child(
                                label()
                                    .text(format!("Data folder  ·  {data_directory}"))
                                    .font_size(10.)
                                    .color(Color::from_argb(190, 230, 235, 255)),
                            ),
                    ),
            )
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::percent(36.))
                    .padding(Gaps::new(18., 48., 24., 48.))
                    .spacing(16.)
                    .child(product_card(
                        0,
                        "Roblox Player",
                        "Install, update and launch",
                        true,
                        self.status,
                    ))
                    .child(product_card(
                        1,
                        "Roblox Studio",
                        "Create and edit experiences",
                        false,
                        self.status,
                    ))
                    .child(
                        rect()
                            .width(Size::px(150.))
                            .height(Size::fill())
                            .background(COMPONENT)
                            .border(border())
                            .corner_radius(RADIUS_LARGE)
                            .center()
                            .vertical()
                            .spacing(8.)
                            .child(label().text("⌘").font_size(30.).color(TEXT))
                            .child(label().text("Quick access").font_size(12.).color(SECONDARY)),
                    ),
            )
    }
}

fn product_card(
    index: usize,
    title: &'static str,
    subtitle: &'static str,
    player: bool,
    status: State<Option<String>>,
) -> impl IntoElement {
    let mut status = status;

    rect()
        .width(Size::flex(1.))
        .height(Size::fill())
        .background(CARD)
        .border(border())
        .corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(10.))
        .vertical()
        .spacing(8.)
        .child(art_image(art_bytes(index), 112., 12.))
        .child(
            label()
                .text(title)
                .font_size(19.)
                .font_weight(FontWeight::BOLD)
                .color(TEXT),
        )
        .child(label().text(subtitle).font_size(11.).color(SECONDARY))
        .child(rect().height(Size::flex(1.)))
        .child(secondary_button(
            "Open",
            (move |_| {
                let args = if player {
                    &["-player"][..]
                } else {
                    &["-studio"][..]
                };
                match legacy::launch(args) {
                    Ok(()) => status.set(Some(format!("Opening {title}..."))),
                    Err(error) => status.set(Some(error)),
                }
            })
            .into(),
        ))
}

#[derive(PartialEq)]
pub struct VersionsView {
    pub status: State<Option<String>>,
}

impl Component for VersionsView {
    fn render(&self) -> impl IntoElement {
        let selected = use_state(|| 0usize);
        let current = *selected.read();
        let mut status = self.status;

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .padding(Gaps::new(96., 48., 28., 48.))
            .vertical()
            .spacing(14.)
            .child(
                label()
                    .text("VERSIONS")
                    .font_size(12.)
                    .font_weight(FontWeight::SEMI_BOLD)
                    .color(ACCENT_SOFT),
            )
            .child(
                label()
                    .text("Your Roblox installations")
                    .font_size(38.)
                    .font_weight(FontWeight::BOLD)
                    .color(TEXT),
            )
            .child(
                label()
                    .text("Select Player or Studio. Loowpy's bootstrapper handles installation, verification and updates when you launch.")
                    .font_size(13.)
                    .color(SECONDARY),
            )
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::flex(1.))
                    .spacing(18.)
                    .child(
                        rect()
                            .width(Size::flex(1.))
                            .height(Size::fill())
                            .vertical()
                            .spacing(12.)
                            .child(selectable_product(
                                0,
                                "Roblox Player",
                                "Play Roblox experiences",
                                current == 0,
                                selected,
                            ))
                            .child(selectable_product(
                                1,
                                "Roblox Studio",
                                "Create and edit experiences",
                                current == 1,
                                selected,
                            )),
                    )
                    .child(
                        rect()
                            .width(Size::px(360.))
                            .height(Size::fill())
                            .background(CARD)
                            .border(border())
                            .corner_radius(RADIUS_LARGE)
                            .padding(Gaps::new_all(14.))
                            .vertical()
                            .spacing(10.)
                            .child(art_image(art_bytes(current), 170., 12.))
                            .child(
                                label()
                                    .text(if current == 0 {
                                        "Roblox Player"
                                    } else {
                                        "Roblox Studio"
                                    })
                                    .font_size(24.)
                                    .font_weight(FontWeight::BOLD)
                                    .color(TEXT),
                            )
                            .child(
                                label()
                                    .text("Managed by the existing Loowpy bootstrapper")
                                    .font_size(11.)
                                    .color(SECONDARY),
                            )
                            .child(
                                label()
                                    .text("The bootstrapper checks the local installation and installs or updates the required Roblox files when started.")
                                    .font_size(12.)
                                    .color(TEXT),
                            )
                            .child(rect().height(Size::flex(1.)))
                            .child(primary_button(
                                if current == 0 {
                                    "Launch Player"
                                } else {
                                    "Launch Studio"
                                },
                                (move |_| {
                                    let args = if current == 0 {
                                        &["-player"][..]
                                    } else {
                                        &["-studio"][..]
                                    };
                                    match legacy::launch(args) {
                                        Ok(()) => status.set(Some("Launch request sent to the Loowpy bootstrapper.".to_owned())),
                                        Err(error) => status.set(Some(error)),
                                    }
                                })
                                .into(),
                            ))
                            .child(secondary_button(
                                "Open advanced settings",
                                (move |_| match legacy::launch(&["-menu"]) {
                                    Ok(()) => status.set(Some("Opening the existing Loowpy settings window.".to_owned())),
                                    Err(error) => status.set(Some(error)),
                                })
                                .into(),
                            )),
                    ),
            )
    }
}

fn selectable_product(
    index: usize,
    title: &'static str,
    subtitle: &'static str,
    selected: bool,
    mut state: State<usize>,
) -> impl IntoElement {
    rect()
        .width(Size::fill())
        .height(Size::px(188.))
        .background(CARD)
        .border(if selected { accent_border() } else { border() })
        .corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(12.))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(16.)
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| state.set(index))
        .child(art_image(art_bytes(index), 150., 12.))
        .child(
            rect()
                .width(Size::flex(1.))
                .vertical()
                .spacing(6.)
                .child(
                    label()
                        .text(title)
                        .font_size(22.)
                        .font_weight(FontWeight::BOLD)
                        .color(TEXT),
                )
                .child(label().text(subtitle).font_size(12.).color(SECONDARY))
                .child(
                    label()
                        .text("Handled by the Loowpy bootstrapper")
                        .font_size(11.)
                        .color(ACCENT_SOFT),
                ),
        )
}

#[derive(PartialEq)]
pub struct BrowseView {
    pub status: State<Option<String>>,
}

impl Component for BrowseView {
    fn render(&self) -> impl IntoElement {
        let category = use_state(|| 0usize);
        let active = *category.read();

        let features = [
            ("FastFlag manager", "Configure rendering, engine and performance flags.", "Performance", 0usize),
            ("Mod presets", "Manage supported cursor, sound and avatar customizations.", "Customization", 1usize),
            ("Custom fonts", "Choose a custom font for supported Roblox UI content.", "Customization", 2usize),
            ("Discord Rich Presence", "Show supported Roblox activity in your Discord profile.", "Integrations", 3usize),
            ("Server activity", "Track sessions and inspect supported server information.", "Activity", 4usize),
            ("Custom themes", "Create and manage the appearance of the Loowpy bootstrapper.", "Customization", 5usize),
        ];

        let categories = ["All", "Customization", "Performance", "Integrations", "Activity"];
        let visible: Vec<_> = features
            .iter()
            .filter(|feature| active == 0 || feature.2 == categories[active])
            .collect();

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .color(PAGE)
            .padding(Gaps::new(96., 48., 28., 48.))
            .vertical()
            .spacing(14.)
            .child(
                label()
                    .text("BROWSE")
                    .font_size(12.)
                    .font_weight(FontWeight::SEMI_BOLD)
                    .color(ACCENT_SOFT),
            )
            .child(
                label()
                    .text("Explore Loowpy features")
                    .font_size(38.)
                    .font_weight(FontWeight::BOLD)
                    .color(TEXT),
            )
            .child(
                label()
                    .text("Browse the customization and integrations already supported by Loowpy.")
                    .font_size(13.)
                    .color(SECONDARY),
            )
            .child(
                rect()
                    .horizontal()
                    .height(Size::px(38.))
                    .spacing(8.)
                    .children(categories.iter().enumerate().map(|(index, name)| {
                        let mut state = category;
                        pill(
                            *name,
                            active == index,
                            (move |_| state.set(index)).into(),
                        )
                    })),
            )
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::flex(1.))
                    .vertical()
                    .spacing(14.)
                    .child(
                        rect()
                            .horizontal()
                            .width(Size::fill())
                            .height(Size::px(200.))
                            .spacing(14.)
                            .children(visible.iter().take(3).map(|feature| {
                                feature_card(
                                    feature.0,
                                    feature.1,
                                    feature.2,
                                    feature.3,
                                    self.status,
                                )
                            })),
                    )
                    .child(
                        rect()
                            .horizontal()
                            .width(Size::fill())
                            .height(Size::px(200.))
                            .spacing(14.)
                            .children(visible.iter().skip(3).take(3).map(|feature| {
                                feature_card(
                                    feature.0,
                                    feature.1,
                                    feature.2,
                                    feature.3,
                                    self.status,
                                )
                            })),
                    ),
            )
    }
}

fn feature_card(
    title: &'static str,
    description: &'static str,
    category: &'static str,
    image_index: usize,
    status: State<Option<String>>,
) -> impl IntoElement {
    let mut status = status;

    rect()
        .width(Size::flex(1.))
        .height(Size::fill())
        .background(CARD)
        .border(border())
        .corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(10.))
        .vertical()
        .spacing(7.)
        .child(art_image(art_bytes(image_index), 82., 10.))
        .child(
            label()
                .text(title)
                .font_size(16.)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(TEXT),
        )
        .child(label().text(description).font_size(10.).color(SECONDARY))
        .child(rect().height(Size::flex(1.)))
        .child(
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .child(label().text(category).font_size(10.).color(ACCENT_SOFT))
                .child(rect().width(Size::flex(1.)))
                .child(secondary_button(
                    "Manage",
                    (move |_| match legacy::launch(&["-menu"]) {
                        Ok(()) => status.set(Some(format!("Opening settings for {title}."))),
                        Err(error) => status.set(Some(error)),
                    })
                    .into(),
                )),
        )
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
            .color(PAGE)
            .padding(Gaps::new(96., 48., 28., 48.))
            .vertical()
            .spacing(16.)
            .child(
                label()
                    .text("STATS")
                    .font_size(12.)
                    .font_weight(FontWeight::SEMI_BOLD)
                    .color(ACCENT_SOFT),
            )
            .child(
                label()
                    .text("Your activity")
                    .font_size(38.)
                    .font_weight(FontWeight::BOLD)
                    .color(TEXT),
            )
            .child(
                label()
                    .text("Loowpy's existing activity watcher can monitor Roblox sessions and server information.")
                    .font_size(13.)
                    .color(SECONDARY),
            )
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::px(150.))
                    .spacing(14.)
                    .child(info_panel(
                        "Session activity",
                        "Session monitoring is handled by the existing Loowpy watcher.",
                        0,
                    ))
                    .child(info_panel(
                        "Server information",
                        "Server location details are queried when supported activity events arrive.",
                        1,
                    )),
            )
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::flex(1.))
                    .background(CARD)
                    .border(border())
                    .corner_radius(RADIUS_LARGE)
                    .padding(Gaps::new_all(20.))
                    .vertical()
                    .spacing(10.)
                    .child(
                        label()
                            .text("Historical analytics are not connected to the Rust interface yet.")
                            .font_size(16.)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(TEXT),
                    )
                    .child(
                        label()
                            .text("No playtime, session counts or charts are fabricated here. Start the existing watcher to use Loowpy's current activity integration.")
                            .font_size(12.)
                            .color(SECONDARY),
                    )
                    .child(rect().height(Size::flex(1.)))
                    .child(primary_button(
                        "Start activity watcher",
                        (move |_| match legacy::launch(&["-watcher"]) {
                            Ok(()) => status.set(Some("Loowpy activity watcher started.".to_owned())),
                            Err(error) => status.set(Some(error)),
                        })
                        .into(),
                    )),
            )
    }
}

fn info_panel(title: &'static str, description: &'static str, index: usize) -> impl IntoElement {
    rect()
        .width(Size::flex(1.))
        .height(Size::fill())
        .background(CARD)
        .border(border())
        .corner_radius(RADIUS_LARGE)
        .padding(Gaps::new_all(14.))
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(12.)
        .child(art_image(art_bytes(index), 92., 10.))
        .child(
            rect()
                .width(Size::flex(1.))
                .vertical()
                .spacing(6.)
                .child(
                    label()
                        .text(title)
                        .font_size(17.)
                        .font_weight(FontWeight::SEMI_BOLD)
                        .color(TEXT),
                )
                .child(label().text(description).font_size(11.).color(SECONDARY)),
        )
}
