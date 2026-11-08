//! Settings window in the native COSMIC Settings style.
//!
//! Left `nav_bar` rail with icon + text categories; right scrollable pane
//! with grouped `settings::section` rows for the selected category.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{button, column, container, nav_bar, row, scrollable, text};
use cosmic::Element;

use crate::ui::{GitHudApp, Message};

pub mod about;
pub mod appearance;
pub mod general;
pub mod git_client;
pub mod repositories;

/// Settings categories, in UX order: core HUD behavior first.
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
            SettingsPage::Appearance => "Appearance",
            SettingsPage::Repositories => "Repositories",
            SettingsPage::GitClient => "Git Client",
            SettingsPage::About => "About",
        }
    }

    /// Symbolic icon name shown in the navigation rail.
    #[must_use]
    pub const fn icon_name(self) -> &'static str {
        match self {
            SettingsPage::General => "applications-system-symbolic",
            SettingsPage::Appearance => "applications-graphics-symbolic",
            SettingsPage::Repositories => "folder-symbolic",
            SettingsPage::GitClient => "applications-utilities-symbolic",
            SettingsPage::About => "help-about-symbolic",
        }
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

/// Content for the currently selected category.
fn page_content(app: &GitHudApp, page: SettingsPage) -> Element<'_, Message> {
    match page {
        SettingsPage::General => general::page(app),
        SettingsPage::Appearance => appearance::page(app),
        SettingsPage::Repositories => repositories::page(app),
        SettingsPage::GitClient => git_client::page(app),
        SettingsPage::About => about::page(app),
    }
}

/// The right-hand pane: banner, selected page, footer — all in one scroll.
fn page_pane(app: &GitHudApp) -> Element<'_, Message> {
    let mut pane = column![].spacing(16);

    if let Some(err_msg) = &app.client_error {
        pane = pane.push(error_banner(err_msg));
    }

    pane = pane.push(page_content(app, app.selected_page));
    pane = pane.push(footer());

    container(pane)
        .width(Length::Fill)
        .padding([16, 20, 20, 20])
        .into()
}

/// The system color picker panel, shown while a picker is open.
pub fn color_panel(app: &GitHudApp) -> Option<Element<'_, Message>> {
    if !app.color_picker.get_is_active() {
        return None;
    }
    Some(
        app.color_picker
            .builder(Message::ColorPickerUpdate)
            .save_label("Save")
            .cancel_label("Cancel")
            .build("Recent", "Copy to clipboard", "Copied to clipboard")
            .into(),
    )
}

/// Build the full settings body: nav rail + scrollable content pane.
pub fn build_settings_content(app: &GitHudApp) -> Element<'_, Message> {
    let nav = nav_bar::nav_bar(&app.nav_model, Message::NavSelected);
    let scroll = scrollable(page_pane(app))
        .width(Length::Fill)
        .height(Length::Fill);

    row![nav, scroll].into()
}

/// Render desktop application window content when launched standalone.
pub fn view_settings_window(app: &GitHudApp) -> Element<'_, Message> {
    container(build_settings_content(app))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Render applet popup when triggered from panel tray (content pane only).
pub fn view_popup(app: &GitHudApp) -> Element<'_, cosmic::Action<Message>> {
    let scroll = scrollable(page_pane(app)).height(Length::Shrink);
    Element::from(app.core.applet.popup_container(scroll)).map(cosmic::Action::App)
}
