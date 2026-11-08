//! Settings window: Windows Server–style two-pane list.
//!
//! Left pane is a plain text list of categories (one row each). Clicking a row
//! swaps the right pane to that category's grouped settings. No collapsible
//! drawers, no nested scroll frames, no bubbly nav buttons — just a flat text
//! list of categories and rows of settings.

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

/// Settings categories, in UX order: most-used/core first, integration last.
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
    pub const ALL: [SettingsPage; 5] = [
        SettingsPage::General,
        SettingsPage::Appearance,
        SettingsPage::Repositories,
        SettingsPage::GitClient,
        SettingsPage::About,
    ];

    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            SettingsPage::General => "General",
            SettingsPage::Appearance => "HUD Appearance",
            SettingsPage::Repositories => "Repositories",
            SettingsPage::GitClient => "External Git Client",
            SettingsPage::About => "About",
        }
    }
}

/// Left navigation row for one category.
fn nav_row(page: SettingsPage, selected: SettingsPage) -> Element<'static, Message> {
    let is_selected = selected == page;
    let btn = if is_selected {
        button::text(page.title())
            .class(cosmic::theme::Button::Suggested)
            .width(Length::Fill)
            .padding([8, 12])
    } else {
        button::text(page.title())
            .class(cosmic::theme::Button::Standard)
            .width(Length::Fill)
            .padding([8, 12])
    };
    btn.on_press(Message::SelectSettingsCategory(page)).into()
}

/// Left text-list column of categories.
fn category_nav(app: &GitHudApp) -> Element<'_, Message> {
    let mut col = column![].spacing(2).width(Length::Fixed(170.0));
    for page in SettingsPage::ALL {
        col = col.push(nav_row(page, app.selected_category));
    }
    container(col)
        .padding([16, 8])
        .width(Length::Fixed(170.0))
        .into()
}

/// Right pane: grouped settings items for the selected category.
fn settings_pane(app: &GitHudApp) -> Element<'_, Message> {
    let content = match app.selected_category {
        SettingsPage::General => general::page(app),
        SettingsPage::Appearance => appearance::page(app),
        SettingsPage::Repositories => repositories::page(app),
        SettingsPage::GitClient => git_client::page(app),
        SettingsPage::About => about::page(app),
    };

    scrollable(container(content).width(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Global error banner rendered above the body.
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

/// Build the full settings body.
pub fn build_settings_content(app: &GitHudApp) -> Element<'_, Message> {
    let mut content = column![].spacing(0);

    if let Some(err_msg) = &app.client_error {
        content = content.push(error_banner(err_msg));
    }

    let body = row![category_nav(app), settings_pane(app)]
        .spacing(0)
        .height(Length::Fill);

    content = content.push(body);
    content = content.push(footer());

    content.into()
}

/// Render desktop application window content when launched standalone.
pub fn view_settings_window(app: &GitHudApp) -> Element<'_, Message> {
    scrollable(
        container(build_settings_content(app))
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .into()
}

/// Render applet popup when triggered from panel tray.
pub fn view_popup(app: &GitHudApp) -> Element<'_, cosmic::Action<Message>> {
    let content = build_settings_content(app);
    let scroll = scrollable(content).height(Length::Shrink);
    Element::from(app.core.applet.popup_container(scroll)).map(cosmic::Action::App)
}
