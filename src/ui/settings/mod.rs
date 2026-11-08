//! Settings window in the native COSMIC Settings style.
//!
//! Left nav rail (icon + text categories, shrink-to-fit width); right
//! scrollable pane with grouped `settings::section` rows. The system color
//! picker opens in a popover anchored to its trigger row.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{button, column, container, nav_bar, row, scrollable};
use cosmic::Element;

use crate::ui::{GitHudApp, Message};

pub mod about;
pub mod general;
pub mod picker;
pub mod repositories;

/// Settings categories.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettingsPage {
    #[default]
    General,
    Repositories,
    About,
}

impl SettingsPage {
    pub const ALL: [SettingsPage; 3] = [
        SettingsPage::Repositories,
        SettingsPage::General,
        SettingsPage::About,
    ];

    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            SettingsPage::General => "Settings",
            SettingsPage::Repositories => "Repositories",
            SettingsPage::About => "About",
        }
    }

    /// Symbolic icon name shown in the navigation rail.
    #[must_use]
    pub const fn icon_name(self) -> &'static str {
        match self {
            SettingsPage::General => "applications-system-symbolic",
            SettingsPage::Repositories => "folder-symbolic",
            SettingsPage::About => "help-about-symbolic",
        }
    }
}

/// Left navigation rail. Same native styling as `nav_bar`, but shrink-to-fit
/// so it hugs the longest category label instead of stretching with the window.
/// The Stop GitHUD action sits at the bottom of this rail.
fn nav_rail(app: &GitHudApp) -> Element<'_, Message> {
    let sp = cosmic::theme::spacing();
    let nav = cosmic::widget::segmented_button::vertical(&app.nav_model)
        .on_activate(Message::NavSelected)
        .button_height(32)
        .button_padding([sp.space_s, sp.space_xxs, sp.space_s, sp.space_xxs])
        .button_spacing(sp.space_xxs)
        .spacing(sp.space_xxs)
        .style(cosmic::theme::SegmentedButton::NavBar)
        .width(Length::Shrink);

    let rail = column![
        nav,
        cosmic::iced::widget::space::vertical(),
        button::destructive("Stop GitHUD").on_press(Message::QuitApp),
    ]
    .spacing(sp.space_xxs)
    .width(Length::Shrink)
    .height(Length::Fill);

    container(rail)
        .padding(sp.space_xxs)
        .width(Length::Shrink)
        .height(Length::Fill)
        .class(cosmic::theme::Container::custom(nav_bar::nav_bar_style))
        .into()
}

/// Content for the currently selected category.
fn page_content(app: &GitHudApp, page: SettingsPage) -> Element<'_, Message> {
    match page {
        SettingsPage::General => general::page(app),
        SettingsPage::Repositories => repositories::page(app),
        SettingsPage::About => about::page(app),
    }
}

/// A centered settings block: label stacked above its control, both centered
/// horizontally within the card.
pub fn centered_block<'a>(
    label: impl Into<Element<'a, Message>>,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    container(
        column![label.into(), control.into()]
            .spacing(cosmic::theme::spacing().space_xs)
            .align_x(cosmic::iced::Alignment::Center),
    )
    .width(Length::Fill)
    .align_x(cosmic::iced::Alignment::Center)
    .into()
}

/// The right-hand pane: selected page in one scroll.
fn page_pane(app: &GitHudApp) -> Element<'_, Message> {
    let pane = column![]
        .spacing(16)
        .push(page_content(app, app.selected_page));

    container(pane)
        .width(Length::Fill)
        .padding([16, 20, 20, 20])
        .into()
}

/// Build the full settings body: nav rail + scrollable content pane.
pub fn build_settings_content(app: &GitHudApp) -> Element<'_, Message> {
    let scroll = scrollable(page_pane(app))
        .width(Length::Fill)
        .height(Length::Fill);

    row![nav_rail(app), scroll].into()
}

/// Render desktop application window content when launched standalone.
///
/// The color picker, when open, is stacked as a centered modal over the
/// settings body.
pub fn view_settings_window(app: &GitHudApp) -> Element<'_, Message> {
    let base = container(build_settings_content(app))
        .width(Length::Fill)
        .height(Length::Fill);

    match picker::color_panel(app) {
        Some(panel) => {
            let overlay = container(panel)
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
    let scroll = scrollable(page_pane(app)).height(Length::Shrink);
    Element::from(app.core.applet.popup_container(scroll)).map(cosmic::Action::App)
}
