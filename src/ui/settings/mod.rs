//! Modular settings pages with sidebar (window) / stacked (popup) navigation.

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

/// The top-level settings navigation pages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettingsPage {
    #[default]
    General,
    Appearance,
    Repositories,
    GitClient,
    About,
}

impl SettingsPage {
    /// Stable navigation order.
    pub const ALL: [SettingsPage; 5] = [
        SettingsPage::General,
        SettingsPage::Appearance,
        SettingsPage::Repositories,
        SettingsPage::GitClient,
        SettingsPage::About,
    ];

    /// Human-readable page title.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            SettingsPage::General => "General",
            SettingsPage::Appearance => "Appearance",
            SettingsPage::Repositories => "Repositories",
            SettingsPage::GitClient => "Git Client",
            SettingsPage::About => "About",
        }
    }
}

/// A single navigation entry, highlighted when active.
fn nav_button(page: SettingsPage, active: SettingsPage) -> Element<'static, Message> {
    if page == active {
        button::suggested(page.title())
            .on_press(Message::SelectSettingsPage(page))
            .into()
    } else {
        button::standard(page.title())
            .on_press(Message::SelectSettingsPage(page))
            .into()
    }
}

/// Global error banner rendered above the page content.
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

/// Render the content for a single page.
fn page_content(app: &GitHudApp, page: SettingsPage) -> Element<'_, Message> {
    match page {
        SettingsPage::General => general::page(app),
        SettingsPage::Appearance => appearance::page(app),
        SettingsPage::Repositories => repositories::page(app),
        SettingsPage::GitClient => git_client::page(app),
        SettingsPage::About => about::page(app),
    }
}

/// Build the full settings interface content.
///
/// Window mode renders a left navigation rail with a scrollable page area.
/// Popup mode stacks all pages into a single scrollable column.
pub fn build_settings_content(app: &GitHudApp, is_window: bool) -> Element<'_, Message> {
    let mut content = column![].spacing(16);

    if let Some(err_msg) = &app.client_error {
        content = content.push(error_banner(err_msg));
    }

    if is_window {
        let sidebar = column![
            nav_button(SettingsPage::General, app.settings_page),
            nav_button(SettingsPage::Appearance, app.settings_page),
            nav_button(SettingsPage::Repositories, app.settings_page),
            nav_button(SettingsPage::GitClient, app.settings_page),
            nav_button(SettingsPage::About, app.settings_page),
        ]
        .spacing(4)
        .width(Length::Fixed(150.0));

        let scroll = scrollable(page_content(app, app.settings_page))
            .width(Length::Fill)
            .height(Length::Fill);

        let body = row![sidebar, scroll].spacing(16).height(Length::Fill);
        content = content.push(body);
    } else {
        let all_pages = column![
            general::page(app),
            appearance::page(app),
            repositories::page(app),
            git_client::page(app),
            about::page(app),
        ]
        .spacing(16);

        content = content.push(scrollable(all_pages));
    }

    content = content.push(footer());
    content.into()
}

/// Render desktop application window content when launched standalone.
pub fn view_settings_window(app: &GitHudApp) -> Element<'_, Message> {
    container(build_settings_content(app, true))
        .padding(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Render applet popup when triggered from panel tray.
pub fn view_popup(app: &GitHudApp) -> Element<'_, cosmic::Action<Message>> {
    let content = build_settings_content(app, false);
    let scroll = scrollable(content).height(Length::Shrink);
    Element::from(app.core.applet.popup_container(scroll)).map(cosmic::Action::App)
}
