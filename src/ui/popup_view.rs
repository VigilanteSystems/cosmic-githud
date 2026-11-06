//! Applet popup & desktop application settings interface.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{
    button, column, container, list_column, row, settings, text, text_input, toggler,
};
use cosmic::Element;

use crate::model::HudPosition;
use crate::ui::graph_canvas::view_graph;
use crate::ui::{GitHudApp, Message};

pub fn build_settings_content(app: &GitHudApp) -> Element<'_, Message> {
    let mut repo_list = list_column();

    if app.config.repos.is_empty() {
        repo_list = repo_list.add(
            container(text(
                "No repositories watched yet. Click '+ Add Repository' to select a folder.",
            ))
            .padding(12),
        );
    } else {
        for (idx, repo) in app.config.repos.iter().enumerate() {
            let repo_layout = app.repos_data.get(&repo.path);
            let has_uncommitted = repo_layout.is_some_and(|l| l.has_uncommitted_changes);
            let status_badge = if has_uncommitted {
                text("[dirty]").size(11)
            } else {
                text("[clean]").size(11)
            };

            let hud_toggle = toggler(repo.show_on_hud)
                .on_toggle(move |enabled| Message::ToggleHud(idx, enabled));

            let launch_btn =
                button::text("Open").on_press(Message::LaunchExternalClient(repo.path.clone()));

            let remove_btn = button::text("✕").on_press(Message::RemoveRepo(idx));

            let right_control = row![status_badge, hud_toggle, launch_btn, remove_btn].spacing(6);

            let item = settings::item(repo.name.clone(), container(right_control));

            repo_list = repo_list.add(item);
        }
    }

    let add_repo_btn = button::text("+ Add Repository Folder").on_press(Message::PickFolder);

    // Selected repo graph canvas deep-dive
    let mut commit_view = column![].spacing(6).padding(8);
    if let Some(active_repo) = app.config.repos.get(app.active_repo_idx) {
        let launch_active = button::text("Open in External Git Client")
            .on_press(Message::LaunchExternalClient(active_repo.path.clone()));

        commit_view = commit_view.push(
            row![
                text(format!("Git DAG: {}", active_repo.name)).size(13),
                launch_active,
            ]
            .spacing(8)
            .align_y(cosmic::iced::Alignment::Center),
        );

        if let Some(layout) = app.repos_data.get(&active_repo.path) {
            commit_view = commit_view.push(view_graph(layout.clone(), 1.0));
        } else {
            commit_view = commit_view.push(text("Scanning git history...").size(12));
        }
    }

    // HUD Positioning selector
    let current_pos = app.config.position;
    let pos_row_top = row![
        button::text(if current_pos == HudPosition::TopLeft {
            "[Top-L]"
        } else {
            "Top-L"
        })
        .on_press(Message::SetHudPosition(HudPosition::TopLeft)),
        button::text(if current_pos == HudPosition::TopCenter {
            "[Top-C]"
        } else {
            "Top-C"
        })
        .on_press(Message::SetHudPosition(HudPosition::TopCenter)),
        button::text(if current_pos == HudPosition::TopRight {
            "[Top-R]"
        } else {
            "Top-R"
        })
        .on_press(Message::SetHudPosition(HudPosition::TopRight)),
    ]
    .spacing(6);

    let pos_row_mid = row![
        button::text(if current_pos == HudPosition::CenterLeft {
            "[Mid-L]"
        } else {
            "Mid-L"
        })
        .on_press(Message::SetHudPosition(HudPosition::CenterLeft)),
        button::text(if current_pos == HudPosition::Center {
            "[Center]"
        } else {
            "Center"
        })
        .on_press(Message::SetHudPosition(HudPosition::Center)),
        button::text(if current_pos == HudPosition::CenterRight {
            "[Mid-R]"
        } else {
            "Mid-R"
        })
        .on_press(Message::SetHudPosition(HudPosition::CenterRight)),
    ]
    .spacing(6);

    let pos_row_btm = row![
        button::text(if current_pos == HudPosition::BottomLeft {
            "[Btm-L]"
        } else {
            "Btm-L"
        })
        .on_press(Message::SetHudPosition(HudPosition::BottomLeft)),
        button::text(if current_pos == HudPosition::BottomCenter {
            "[Btm-C]"
        } else {
            "Btm-C"
        })
        .on_press(Message::SetHudPosition(HudPosition::BottomCenter)),
        button::text(if current_pos == HudPosition::BottomRight {
            "[Btm-R]"
        } else {
            "Btm-R"
        })
        .on_press(Message::SetHudPosition(HudPosition::BottomRight)),
    ]
    .spacing(6);

    let position_section = column![
        text("HUD Screen Position:").size(12),
        pos_row_top,
        pos_row_mid,
        pos_row_btm,
    ]
    .spacing(4);

    // External Git client command section
    let client_val = app.config.git_client_cmd.as_deref().unwrap_or("");
    let client_input = text_input("e.g. github-desktop, gitkraken, xdg-open", client_val)
        .on_input(Message::SetGitClientCmd);
    let client_section =
        column![text("External Git Client Command:").size(12), client_input,].spacing(4);

    let full_content = column![
        container(text("Watched Repositories").size(14)).padding(4),
        add_repo_btn,
        repo_list,
        container(commit_view).padding(4),
        position_section,
        client_section,
    ]
    .spacing(8)
    .width(Length::Fixed(420.0));

    full_content.into()
}

/// Render full desktop application window content when launched standalone.
pub fn view_settings_window(app: &GitHudApp) -> Element<'_, Message> {
    let content = build_settings_content(app);
    container(content).padding(16).into()
}

/// Render applet popup when triggered from panel tray.
pub fn view_popup(app: &GitHudApp) -> Element<'_, cosmic::Action<Message>> {
    let content = build_settings_content(app);
    Element::from(app.core.applet.popup_container(content)).map(cosmic::Action::App)
}
