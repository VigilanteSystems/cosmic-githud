//! About page: product subtitle and identity.

#![forbid(unsafe_code)]

use cosmic::widget::{container, settings, text};
use cosmic::Element;

use crate::ui::{GitHudApp, Message};

/// Render the About settings page.
pub fn page(_app: &GitHudApp) -> Element<'_, Message> {
    settings::section()
        .title("About GitHUD")
        .add(settings::item(
            "Calm peripheral Git activity monitor for COSMIC Desktop.",
            container(text("cosmic-applet-git-hud").size(13)),
        ))
        .into()
}
