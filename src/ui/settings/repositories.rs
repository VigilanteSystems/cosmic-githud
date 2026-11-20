//! Watched repositories list.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{button, checkbox, column, container, row, settings};
use cosmic::Element;

use crate::model::parse_hex_color;
use crate::ui::settings::{about, general};
use crate::ui::{ColorTarget, GitHudApp, Message};

/// Render the single settings page.
pub fn page(app: &GitHudApp) -> Element<'_, Message> {
    let mut content = column![].spacing(16);

    // Transparent logo above the About card: 25% narrower than the card
    // column, height follows the image aspect ratio.
    let logo_handle = cosmic::widget::image::Handle::from_bytes(
        &include_bytes!("../../../resources/GitHUD_Logo.png")[..],
    );
    let logo = cosmic::widget::image(logo_handle).width(Length::Fixed(340.0));
    content = content.push(
        container(logo)
            .width(Length::Fill)
            .align_x(cosmic::iced::Alignment::Center),
    );

    // About card first, then HUD position and display lifetime.
    content = content.push(about::about_card(app));
    content = content.push(general::page(app));

    let mut repo_section = settings::section().title("Watchlist");

    if app.config.repos.is_empty() {
        repo_section = repo_section.add(settings::item(
            "No repositories monitored yet.",
            button::suggested("+ Add Repository").on_press(Message::PickFolder),
        ));
    } else {
        // Add-folder row sits at the top of the page.
        repo_section = repo_section.add(settings::item(
            "Add another folder to watch:",
            button::suggested("+ Add Repository").on_press(Message::PickFolder),
        ));

        for (idx, repo) in app.config.repos.iter().enumerate() {
            let repo_color = repo
                .color
                .as_deref()
                .and_then(parse_hex_color)
                .unwrap_or(cosmic::iced::Color::from_rgb(0.4, 0.75, 1.0));

            let is_picker_open = app.active_color_target == Some(ColorTarget::Repo(idx));
            let color_btn = if is_picker_open {
                button::custom(cosmic::widget::text("●").size(16).class(repo_color))
                    .class(cosmic::theme::Button::Suggested)
                    .padding([0, 6])
                    .on_press(Message::CloseColorPicker)
            } else {
                button::custom(cosmic::widget::text("●").size(16).class(repo_color))
                    .class(cosmic::theme::Button::Standard)
                    .padding([0, 6])
                    .on_press(Message::OpenColorPicker(ColorTarget::Repo(idx)))
            };
            let color_control: Element<'_, Message> = color_btn.into();

            let bg_hex = repo
                .bg_color
                .as_deref()
                .or(app.config.hud_bg_color.as_deref())
                .unwrap_or("#14141e");
            let bg_color = parse_hex_color(bg_hex)
                .unwrap_or_else(|| cosmic::iced::Color::from_rgb8(0x14, 0x14, 0x1e));
            let bg_is_open = app.active_color_target == Some(ColorTarget::RepoBg(idx));
            let bg_btn = if bg_is_open {
                button::custom(cosmic::widget::text("▣").size(16).class(bg_color))
                    .class(cosmic::theme::Button::Suggested)
                    .padding([0, 6])
                    .on_press(Message::CloseColorPicker)
            } else {
                button::custom(cosmic::widget::text("▣").size(16).class(bg_color))
                    .class(cosmic::theme::Button::Standard)
                    .padding([0, 6])
                    .on_press(Message::OpenColorPicker(ColorTarget::RepoBg(idx)))
            };
            let bg_control: Element<'_, Message> = bg_btn.into();

            let hud_check = checkbox(repo.show_on_hud)
                .on_toggle(move |enabled| Message::ToggleHud(idx, enabled))
                .size(18.0);

            let remove_btn =
                button::custom(cosmic::widget::icon::from_name("window-close-symbolic"))
                    .class(cosmic::theme::Button::Destructive)
                    .padding([2, 6])
                    .on_press(Message::RemoveRepo(idx));

            let controls = row![color_control, bg_control, remove_btn, hud_check]
                .spacing(8)
                .align_y(cosmic::iced::Alignment::Center);

            let item_row = settings::item::builder(&repo.name)
                .description(repo.path.to_string_lossy().to_string())
                .control(container(controls));

            repo_section = repo_section.add(item_row);
        }
    }
    content = content.push(repo_section);

    let autostart_btn = if app.autostart_enabled {
        button::custom(cosmic::widget::text("● Enabled").size(11))
            .class(cosmic::theme::Button::Suggested)
            .on_press(Message::ToggleAutostart(false))
    } else {
        button::custom(cosmic::widget::text("Disabled").size(11))
            .class(cosmic::theme::Button::Standard)
            .on_press(Message::ToggleAutostart(true))
    };
    content = content.push(
        settings::section().title("Autostart").add(
            container(autostart_btn.padding([2, 8]))
                .width(Length::Fill)
                .align_x(cosmic::iced::Alignment::Center)
                .padding(4),
        ),
    );

    content = content.push(about::version_card());

    content.into()
}
