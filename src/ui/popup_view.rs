//! Applet popup: repository management and recent commit deep-dive.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{column, container, list_column, row, settings, text, toggler};
use cosmic::Element;

use crate::ui::graph_canvas::view_graph;
use crate::ui::{GitHudApp, Message};

pub fn view_popup(app: &GitHudApp) -> Element<'_, cosmic::Action<Message>> {
    let mut repo_list = list_column();

    if app.config.repos.is_empty() {
        repo_list = repo_list.add(
            container(text("No repositories watched yet. Add one to start tracking."))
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

            let right_control = row![
                status_badge,
                hud_toggle
            ]
            .spacing(8);

            let item = settings::item(
                repo.name.clone(),
                container(right_control),
            );

            repo_list = repo_list.add(item);
        }
    }

    // Selected repo graph canvas deep-dive
    let mut commit_view = column![].spacing(6).padding(8);
    if let Some(active_repo) = app.config.repos.get(app.active_repo_idx) {
        commit_view = commit_view.push(
            text(format!("Git DAG: {}", active_repo.name))
                .size(13)
        );

        if let Some(layout) = app.repos_data.get(&active_repo.path) {
            commit_view = commit_view.push(view_graph(layout.clone(), 1.0));
        } else {
            commit_view = commit_view.push(text("Scanning git history...").size(12));
        }
    }

    let full_content = column![
        container(text("Git HUD - Watched Repositories").size(14)).padding(8),
        repo_list,
        container(commit_view).padding(4),
    ]
    .spacing(8)
    .width(Length::Fixed(400.0));

    Element::from(app.core.applet.popup_container(full_content)).map(cosmic::Action::App)
}
