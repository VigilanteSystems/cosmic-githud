//! Transparent wlr-layer-shell Desktop HUD.

#![forbid(unsafe_code)]

use cosmic::Element;
use crate::ui::{GitHudApp, Message};

pub fn view_hud(_app: &GitHudApp) -> Element<'_, Message> {
    cosmic::widget::text("HUD surface").into()
}
