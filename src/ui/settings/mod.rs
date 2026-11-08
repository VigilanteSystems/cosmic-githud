//! Settings as a single scrollable text tree.
//!
//! All sections are rendered in one scrollable column (the pre-redesign
//! behavior). A plain-text tree header (▾/▸) lets users collapse sections,
//! without big COSMIC buttons or nested scroll frames.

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

/// The top-level settings tree nodes.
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
    /// Stable tree order.
    pub const ALL: [SettingsPage; 5] = [
        SettingsPage::General,
        SettingsPage::Appearance,
        SettingsPage::Repositories,
        SettingsPage::GitClient,
        SettingsPage::About,
    ];

    /// Human-readable node title.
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

    /// Index into [`GitHudApp::expanded_sections`].
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            SettingsPage::General => 0,
            SettingsPage::Appearance => 1,
            SettingsPage::Repositories => 2,
            SettingsPage::GitClient => 3,
            SettingsPage::About => 4,
        }
    }
}

/// Global error banner rendered above the tree.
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

/// Render the content for a single tree node.
fn page_content(app: &GitHudApp, page: SettingsPage) -> Element<'_, Message> {
    match page {
        SettingsPage::General => general::page(app),
        SettingsPage::Appearance => appearance::page(app),
        SettingsPage::Repositories => repositories::page(app),
        SettingsPage::GitClient => git_client::page(app),
        SettingsPage::About => about::page(app),
    }
}

/// Build the full settings tree.
///
/// Every node is expanded by default, restoring the old "all settings visible"
/// behavior. Clicking a text header collapses or expands its subtree.
pub fn build_settings_content(app: &GitHudApp) -> Element<'_, Message> {
    let mut content = column![].spacing(12);

    if let Some(err_msg) = &app.client_error {
        content = content.push(error_banner(err_msg));
    }

    content = content.push(
        text("GitHUD Settings")
            .size(16)
            .font(cosmic::font::semibold()),
    );

    for page in SettingsPage::ALL {
        let idx = page.index();
        let expanded = app.expanded_sections.get(idx).copied().unwrap_or(true);
        let arrow = if expanded { "▾" } else { "▸" };

        content = content.push(
            button::text(format!("{arrow} {}", page.title()))
                .on_press(Message::ToggleSettingsSection(idx)),
        );

        if expanded {
            content = content.push(container(page_content(app, page)).padding([0, 0, 0, 16]));
        }
    }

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
