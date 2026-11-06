//! Applet popup: repository management and recent commit deep-dive.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{column, container, list_column, row, settings, text, toggler};
use cosmic::Element;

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

    // Selected repo commit deep-dive
    let mut commit_list = column![].spacing(4).padding(8);
    if let Some(active_repo) = app.config.repos.get(app.active_repo_idx) {
        commit_list = commit_list.push(
            text(format!("Recent Commits: {}", active_repo.name))
                .size(13)
        );

        if let Some(layout) = app.repos_data.get(&active_repo.path) {
            for node in layout.nodes.iter().take(app.config.max_commits_hud) {
                let short_id = if node.commit.id.0.len() >= 7 {
                    &node.commit.id.0[..7]
                } else {
                    &node.commit.id.0
                };

                let mut commit_row = row![
                    text(short_id).size(12),
                    text(node.commit.summary.clone()).size(12).width(Length::Fill),
                ]
                .spacing(8);

                if let Some(ref badge) = node.commit.agent_badge {
                    commit_row = commit_row.push(
                        text(format!("[{badge}]")).size(11)
                    );
                }

                if !node.commit.branches.is_empty() {
                    let branch_str = node.commit.branches.join(", ");
                    commit_row = commit_row.push(
                        text(format!("({branch_str})")).size(11)
                    );
                }

                commit_list = commit_list.push(commit_row);
            }
        } else {
            commit_list = commit_list.push(text("Scanning git history...").size(12));
        }
    }

    let full_content = column![
        container(text("Git HUD - Watched Repositories").size(14)).padding(8),
        repo_list,
        container(commit_list).padding(4),
    ]
    .spacing(8)
    .width(Length::Fixed(360.0));

    Element::from(app.core.applet.popup_container(full_content)).map(cosmic::Action::App)
}
