//! Settings window in the native COSMIC Settings style.
//!
//! Left nav rail (icon + text categories, shrink-to-fit width); right
//! scrollable pane with grouped `settings::section` rows. The system color
//! picker opens in a popover anchored to its trigger row.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{button, column, container, nav_bar, popover, row, scrollable, slider, text};
use cosmic::Element;

use crate::model::{hsv_to_hex, parse_hex_color, SWATCH_GRID_64};
use crate::ui::{ColorTarget, GitHudApp, Message};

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

/// Left navigation rail. Same native styling as `nav_bar`, but shrink-to-fit
/// so it hugs the longest category label instead of stretching with the window.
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

    container(nav)
        .padding(sp.space_xxs)
        .width(Length::Shrink)
        .height(Length::Fill)
        .class(cosmic::theme::Container::custom(nav_bar::nav_bar_style))
        .into()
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

/// Rainbow-gradient slider class for the hue strip.
fn rainbow_slider_class() -> cosmic::theme::iced::Slider {
    use std::rc::Rc;

    fn make() -> Rc<dyn Fn(&cosmic::Theme) -> cosmic::widget::slider::Style> {
        Rc::new(|theme: &cosmic::Theme| {
            let mut style = cosmic::widget::slider::Catalog::style(
                theme,
                &cosmic::theme::iced::Slider::default(),
                cosmic::widget::slider::Status::Active,
            );

            let gradient = cosmic::iced::Background::Gradient(cosmic::iced::Gradient::Linear(
                cosmic::iced::gradient::Linear::new(cosmic::iced::Radians(90.0)).add_stops(
                    (0..=7).map(|i| {
                        let hue = i as f32 * 360.0 / 7.0;
                        let color = parse_hex_color(&hsv_to_hex(hue, 1.0, 1.0))
                            .unwrap_or(cosmic::iced::Color::WHITE);
                        cosmic::iced::gradient::ColorStop {
                            color,
                            offset: i as f32 / 7.0,
                        }
                    }),
                ),
            ));

            style.rail.backgrounds = (gradient, gradient);
            style.rail.width = 10.0;
            style
        })
    }

    cosmic::theme::iced::Slider::Custom {
        active: make(),
        hovered: make(),
        dragging: make(),
    }
}

/// The 64-swatch palette grid, highlighting the current picker color.
fn swatch_grid(app: &GitHudApp) -> Element<'_, Message> {
    let mut grid = column![].spacing(2);
    for chunk in SWATCH_GRID_64.chunks(8) {
        let mut line = row![].spacing(2);
        for &hex in chunk {
            let color = parse_hex_color(hex).unwrap_or(cosmic::iced::Color::WHITE);
            let is_active = app.picker_hex.eq_ignore_ascii_case(hex);
            let btn = if is_active {
                button::custom(text("●").size(12).class(color))
                    .class(cosmic::theme::Button::Suggested)
                    .padding([0, 2])
            } else {
                button::custom(text("●").size(12).class(color))
                    .class(cosmic::theme::Button::Standard)
                    .padding([0, 2])
            };
            line = line.push(btn.on_press(Message::SelectPickerSwatch(hex.to_string())));
        }
        grid = grid.push(line);
    }
    grid.into()
}

/// The system color picker panel, shown while a picker is open.
pub fn color_panel(app: &GitHudApp) -> Option<Element<'_, Message>> {
    if !app.color_picker.get_is_active() {
        return None;
    }

    let picker = app
        .color_picker
        .builder(Message::ColorPickerUpdate)
        .save_label("Save")
        .cancel_label("Cancel")
        .build("Recent", "Copy to clipboard", "Copied to clipboard");

    let rainbow = column![
        text("Rainbow strip").size(11),
        slider(0.0..=360.0, app.picker_hue, Message::SetPickerHue)
            .step(1.0)
            .width(Length::Fill)
            .class(rainbow_slider_class()),
    ]
    .spacing(4);

    Some(
        container(column![picker, rainbow, text("Palette").size(11), swatch_grid(app),].spacing(8))
            .padding(12)
            .class(cosmic::theme::Container::Dialog(true))
            .into(),
    )
}

/// Wrap a color trigger button in a popover that shows the system color picker
/// anchored below the trigger, like native COSMIC settings rows.
pub fn color_popover<'a>(
    app: &'a GitHudApp,
    target: ColorTarget,
    trigger: Element<'a, Message>,
) -> Element<'a, Message> {
    let pop = popover::popover(trigger)
        .position(popover::Position::Bottom)
        .on_close(Message::CloseColorPicker);

    if app.active_color_target == Some(target) {
        if let Some(panel) = color_panel(app) {
            return pop.popup(panel).into();
        }
    }
    pop.into()
}

/// Build the full settings body: nav rail + scrollable content pane.
pub fn build_settings_content(app: &GitHudApp) -> Element<'_, Message> {
    let scroll = scrollable(page_pane(app))
        .width(Length::Fill)
        .height(Length::Fill);

    row![nav_rail(app), scroll].into()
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
