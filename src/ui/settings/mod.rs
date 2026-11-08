//! Settings window: single scrollable page, all sections visible.
//!
//! Restores the original "see everything at once" behavior, with elements
//! grouped so related settings sit together.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{button, column, container, row, scrollable, text};
use cosmic::Element;

use crate::ui::{GitHudApp, Message};

pub mod about;
pub mod appearance;
pub mod color_picker;
pub mod general;
pub mod git_client;
pub mod repositories;

/// Global error banner rendered above the settings.
fn error_banner(err_msg: &str) -> Element<'_, Message> {
    container(
        column![
            row![
                text("Git Client Launch Error")
                    .size(14)
                    .font(cosmic::font::semibold()),
                cosmic::iced::widget::space::horizontal(),
                button::destructive("Dismiss").on_press(Message::ClearClientError),
            ]
            .align_y(cosmic::iced::Alignment::Center),
            text(err_msg).size(12),
        ]
        .spacing(6),
    )
    .padding(12)
    .into()
}

/// Persistent footer with the global quit action.
fn footer() -> Element<'static, Message> {
    row![
        cosmic::iced::widget::space::horizontal(),
        button::destructive("Stop GitHUD").on_press(Message::QuitApp),
    ]
    .into()
}

/// Build the full settings page. All sections are expanded, grouped so
/// related controls sit together:
///   1. Watched Repositories   — what is monitored
///   2. HUD Screen Position    — where it shows
///   3. HUD Appearance & Colors— how it looks (backdrop, opacity, tint)
///   4. External Git Client    — how repos are opened
pub fn build_settings_content(app: &GitHudApp) -> Element<'_, Message> {
    let mut content = column![].spacing(16);

    if let Some(err_msg) = &app.client_error {
        content = content.push(error_banner(err_msg));
    }

    content = content.push(repositories::page(app));
    content = content.push(general::page(app));
    content = content.push(appearance::page(app));

    if app.active_color_target.is_some() {
        if let Some(picker) = color_picker::build(app) {
            content = content.push(picker);
        }
    }

    content = content.push(git_client::page(app));
    content = content.push(about::page(app));
    content = content.push(footer());

    content.into()
}

/// Render desktop application window content when launched standalone.
pub fn view_settings_window(app: &GitHudApp) -> Element<'_, Message> {
    scrollable(
        container(build_settings_content(app))
            .padding(20)
            .width(Length::Fill),
    )
    .into()
}

/// Render applet popup when triggered from panel tray.
pub fn view_popup(app: &GitHudApp) -> Element<'_, cosmic::Action<Message>> {
    let content = build_settings_content(app);
    let scroll = scrollable(content).height(Length::Shrink);
    Element::from(app.core.applet.popup_container(scroll)).map(cosmic::Action::App)
}
