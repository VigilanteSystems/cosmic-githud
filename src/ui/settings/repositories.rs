//! Watched repositories list.

#![forbid(unsafe_code)]

use cosmic::widget::{button, column, container, row, settings, toggler};
use cosmic::Element;

use crate::model::parse_hex_color;
use crate::ui::settings::color_popover;
use crate::ui::{ColorTarget, GitHudApp, Message};

/// Render the Repositories settings page.
pub fn page(app: &GitHudApp) -> Element<'_, Message> {
    let mut content = column![].spacing(16);

    let mut repo_section = settings::section().title("Watched Repositories");

    if app.config.repos.is_empty() {
        repo_section = repo_section.add(settings::item(
            "No repositories monitored yet.",
            button::suggested("+ Add Repository Folder").on_press(Message::PickFolder),
        ));
    } else {
        // Add-folder row sits at the top of the page.
        repo_section = repo_section.add(settings::item(
            "Add another folder to watch:",
            button::suggested("+ Add Repository Folder").on_press(Message::PickFolder),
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
            let color_control = color_popover(app, ColorTarget::Repo(idx), color_btn.into());

            let hud_toggle = toggler(repo.show_on_hud)
                .on_toggle(move |enabled| Message::ToggleHud(idx, enabled));

            let open_btn = button::custom(cosmic::widget::icon::from_name("folder-open-symbolic"))
                .padding([2, 6])
                .on_press(Message::LaunchExternalClient(repo.path.clone()));

            let remove_btn =
                button::custom(cosmic::widget::icon::from_name("edit-delete-symbolic"))
                    .padding([2, 6])
                    .on_press(Message::RemoveRepo(idx));

            let controls = row![color_control, hud_toggle, open_btn, remove_btn]
                .spacing(8)
                .align_y(cosmic::iced::Alignment::Center);

            let item_row = settings::item::builder(&repo.name)
                .description(repo.path.to_string_lossy().to_string())
                .control(container(controls));

            repo_section = repo_section.add(item_row);
        }
    }
    content = content.push(repo_section);

    content.into()
}
