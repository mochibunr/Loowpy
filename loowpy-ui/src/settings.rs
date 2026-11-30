use crate::config::AppConfig;
use crate::legacy;
use crate::theme::*;
use crate::widgets::*;
use freya::prelude::*;

#[derive(PartialEq)]
pub struct SettingsView {
    pub config: State<AppConfig>,
    pub status: State<Option<String>>,
}

impl Component for SettingsView {
    fn render(&self) -> impl IntoElement {
        let directory = self.config.read().data_directory.clone();
        let mut status = self.status;

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background(PAGE)
            .padding(Gaps::new(30., 32., 30., 32.))
            .vertical()
            .spacing(22.)
            .child(page_header(
                "PREFERENCES",
                "Settings",
                "Configuration owned by the Rust interface and the installed Loowpy engine.",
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
                            .text("Launcher data directory")
                            .font_size(16.)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(TEXT),
                    )
                    .child(
                        label()
                            .text(directory)
                            .font_size(12.)
                            .color(ACCENT_SOFT),
                    )
                    .child(
                        label()
                            .text("This folder stores the Rust launcher profile. Roblox files and the existing engine data remain managed by the installed backend.")
                            .font_size(11.)
                            .color(SECONDARY),
                    ),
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
                            .text("Existing engine settings")
                            .font_size(16.)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(TEXT),
                    )
                    .child(
                        label()
                            .text("FastFlags, modifications, integrations and advanced launcher options have not been migrated into this interface. Open the current settings panel to manage them.")
                            .font_size(11.)
                            .color(SECONDARY),
                    )
                    .child(secondary_button(
                        "Open engine settings",
                        (move |_| match legacy::launch(&["-menu"]) {
                            Ok(()) => status.set(Some("Opening engine settings.".to_owned())),
                            Err(error) => status.set(Some(error)),
                        })
                        .into(),
                    )),
            )
    }
}
