//! Single-page settings window.
//!
//! No navigation rail: one scrollable column of cards. The color picker opens
//! as a centered modal overlay.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{container, row, scrollable};
use cosmic::Element;

use crate::ui::{GitHudApp, Message};

pub mod about;
pub mod general;
pub mod picker;
pub mod repositories;

/// The settings content: about card, HUD cards, repositories, version card.
///
/// Cards use a fixed minimum width (10% wider than the old half-window width)
/// and are centered, leaving empty space on both sides.
fn settings_pane(app: &GitHudApp) -> Element<'_, Message> {
    let content = container(repositories::page(app)).width(Length::Fixed(454.0));
    let spacer = cosmic::iced::widget::space::horizontal;

    let centered = row![spacer(), content, spacer()];

    container(centered)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([16, 0, 20, 0])
        .into()
}

/// Build the full settings body.
pub fn build_settings_content(app: &GitHudApp) -> Element<'_, Message> {
    scrollable(settings_pane(app))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Render desktop application window content.
///
/// The color picker, when open, is stacked as a centered modal over the body.
pub fn view_settings_window(app: &GitHudApp) -> Element<'_, Message> {
    let base = container(build_settings_content(app))
        .width(Length::Fill)
        .height(Length::Fill);

    match picker::color_panel(app) {
        Some(panel) => {
            // Opaque dialog fill so the picker stays readable on a frosted window.
            let overlay = container(panel)
                .class(cosmic::theme::Container::Dialog(true))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(cosmic::iced::Alignment::Center)
                .align_y(cosmic::iced::Alignment::Center);

            cosmic::iced::widget::Stack::with_children(vec![base.into(), overlay.into()])
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        }
        None => base.into(),
    }
}

/// Render applet popup when triggered from panel tray (content pane only).
pub fn view_popup(app: &GitHudApp) -> Element<'_, cosmic::Action<Message>> {
    let scroll = scrollable(settings_pane(app)).height(Length::Shrink);
    Element::from(app.core.applet.popup_container(scroll)).map(cosmic::Action::App)
}
