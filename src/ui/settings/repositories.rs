//! Watched repositories list and the active repo activity graph.

#![forbid(unsafe_code)]

use cosmic::widget::{button, column, container, row, settings, text, toggler};
use cosmic::Element;

use crate::model::parse_hex_color;
use crate::ui::graph_canvas::view_graph;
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
        for (idx, repo) in app.config.repos.iter().enumerate() {
            let repo_layout = app.repos_data.get(&repo.path);
            let has_uncommitted = repo_layout.is_some_and(|l| l.has_uncommitted_changes);

            let status_badge = if has_uncommitted {
                text("● dirty").size(11)
            } else {
                text("○ clean").size(11)
            };

            let repo_color = repo
                .color
                .as_deref()
                .and_then(parse_hex_color)
                .unwrap_or(cosmic::iced::Color::from_rgb(0.4, 0.75, 1.0));

            let is_picker_open = app.active_color_target == Some(ColorTarget::Repo(idx));
            let color_btn = if is_picker_open {
                button::custom(text("●").size(16).class(repo_color))
                    .class(cosmic::theme::Button::Suggested)
                    .padding([0, 6])
                    .on_press(Message::CloseColorPicker)
            } else {
                button::custom(text("●").size(16).class(repo_color))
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

            let controls = row![
                color_control,
                status_badge,
                hud_toggle,
                open_btn,
                remove_btn,
            ]
            .spacing(8)
            .align_y(cosmic::iced::Alignment::Center);

            let item_row = settings::item::builder(&repo.name)
                .description(repo.path.to_string_lossy().to_string())
                .control(container(controls));

            repo_section = repo_section.add(item_row);
        }

        repo_section = repo_section.add(settings::item(
            "Add another folder to watch:",
            button::suggested("+ Add Repository Folder").on_press(Message::PickFolder),
        ));
    }
    content = content.push(repo_section);

    if let Some(active_repo) = app.config.repos.get(app.active_repo_idx) {
        let mut graph_section =
            settings::section().title(format!("Activity Graph: {}", active_repo.name));

        if let Some(layout) = app.repos_data.get(&active_repo.path) {
            graph_section =
                graph_section.add(container(view_graph(layout.clone(), 1.0)).padding(8));
        } else {
            graph_section = graph_section.add(
                container(text("Scanning git repository commit history...").size(12)).padding(8),
            );
        }
        content = content.push(graph_section);
    }

    content.into()
}
