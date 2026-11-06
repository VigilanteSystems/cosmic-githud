//! Transparent wlr-layer-shell Desktop HUD.

#![forbid(unsafe_code)]

use std::time::{Duration, Instant};

use cosmic::iced::Length;
use cosmic::widget::{column, container, text};
use cosmic::Element;

use crate::ui::graph_canvas::view_graph;
use crate::ui::{GitHudApp, Message};

pub const IDLE_DIM_DURATION: Duration = Duration::from_secs(30 * 60);

/// Calculate the render opacity for a repository based on last activity.
///
/// 1.0 for active repos, 0.3 after 30 minutes of no activity.
#[must_use]
pub fn calculate_repo_opacity(last_active: Option<Instant>, now: Instant) -> f32 {
    if let Some(timestamp) = last_active {
        if now.saturating_duration_since(timestamp) >= IDLE_DIM_DURATION {
            0.3
        } else {
            1.0
        }
    } else {
        1.0
    }
}

/// Render the stacked desktop HUD view containing all enabled repositories.
pub fn view_hud(app: &GitHudApp) -> Element<'_, Message> {
    let now = Instant::now();
    let mut hud_column = column![].spacing(16).padding(16);

    let mut any_visible = false;

    for repo in &app.config.repos {
        if !repo.show_on_hud {
            continue;
        }

        any_visible = true;
        let last_active = app.last_activity.get(&repo.path).copied();
        let opacity = calculate_repo_opacity(last_active, now);

        let mut repo_block = column![].spacing(4);
        repo_block = repo_block.push(
            text(format!("● {}", repo.name))
                .size(13)
        );

        if let Some(layout) = app.repos_data.get(&repo.path) {
            let mut compact_layout = layout.clone();
            if compact_layout.nodes.len() > app.config.max_commits_hud {
                compact_layout.nodes.truncate(app.config.max_commits_hud);
            }
            repo_block = repo_block.push(view_graph(compact_layout, opacity));
        } else {
            repo_block = repo_block.push(text("Initializing git stream...").size(11));
        }

        hud_column = hud_column.push(repo_block);
    }

    if !any_visible {
        hud_column = hud_column.push(text("Git HUD: No active repos configured for HUD").size(12));
    }

    container(hud_column)
        .width(Length::Fixed(440.0))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_opacity_when_recently_active() {
        let now = Instant::now();
        let last_active = Some(now - Duration::from_secs(60));
        assert_eq!(calculate_repo_opacity(last_active, now), 1.0);
    }

    #[test]
    fn dimmed_opacity_after_thirty_minutes() {
        let now = Instant::now();
        let last_active = Some(now - Duration::from_secs(31 * 60));
        assert_eq!(calculate_repo_opacity(last_active, now), 0.3);
    }

    #[test]
    fn full_opacity_when_no_recorded_timestamp() {
        let now = Instant::now();
        assert_eq!(calculate_repo_opacity(None, now), 1.0);
    }
}
