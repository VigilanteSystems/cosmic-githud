//! External Git client configuration.

#![forbid(unsafe_code)]

use cosmic::widget::{button, container, flex_row, settings, text, text_input};
use cosmic::Element;

use crate::ui::{GitHudApp, Message};

/// Render the Git Client settings page.
pub fn page(app: &GitHudApp) -> Element<'_, Message> {
    let detected_clients = crate::launcher::detect_git_clients();
    let current_client_cmd = app.config.git_client_cmd.as_deref().unwrap_or("");

    let mut client_chips: Vec<Element<'_, Message>> = Vec::new();
    for candidate in &detected_clients {
        let is_active = if current_client_cmd.is_empty() {
            candidate.id == "gitbutler" && candidate.is_available
        } else {
            current_client_cmd == candidate.command || current_client_cmd == candidate.id
        };

        let chip: Element<'_, Message> = if candidate.is_available {
            let label = if is_active {
                format!("● {}", candidate.name)
            } else {
                candidate.name.to_string()
            };
            let btn = if is_active {
                button::custom(text(label).size(11)).class(cosmic::theme::Button::Suggested)
            } else {
                button::custom(text(label).size(11))
                    .class(cosmic::theme::Button::Standard)
                    .on_press(Message::SetGitClientCandidate(candidate.command.clone()))
            };
            btn.padding([2, 6]).into()
        } else {
            button::text(format!("{} (missing)", candidate.name))
                .padding([2, 6])
                .into()
        };
        client_chips.push(chip);
    }

    let custom_cmd_input = text_input(
        "e.g. flatpak run com.gitbutler.gitbutler, lazygit, code",
        current_client_cmd,
    )
    .on_input(Message::SetGitClientCmd);

    let mut section = settings::section()
        .title("External Git Client")
        .add(settings::flex_item(
            "Quick Select Detected Client:",
            flex_row(client_chips).spacing(4),
        ))
        .add(settings::flex_item(
            "Custom Launch Command:",
            container(custom_cmd_input).width(cosmic::iced::Length::Fixed(240.0)),
        ));

    if let Some(active_repo) = app.config.repos.get(app.active_repo_idx) {
        let test_launch_btn = button::standard("Test Launch")
            .on_press(Message::LaunchExternalClient(active_repo.path.clone()));
        section = section.add(settings::flex_item(
            format!("Target: {}", active_repo.name),
            test_launch_btn,
        ));
    }

    section.into()
}
