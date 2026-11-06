//! Transparent wlr-layer-shell Desktop HUD.
//!
//! Provides an ambient, glanceable "Git Weather" activity bubbler:
//! shows background AI agent or developer activity, recent commit messages bubbling out,
//! and calm opacity decay preserving developer flow state.

#![forbid(unsafe_code)]

use std::time::{Duration, Instant};

use cosmic::iced::Length;
use cosmic::widget::{column, container, row, text};
use cosmic::Element;

use crate::model::HudPosition;
use crate::ui::{GitHudApp, Message};

pub const FRESH_BUBBLE_DURATION: Duration = Duration::from_secs(10);
pub const RECENT_ACTIVITY_DURATION: Duration = Duration::from_secs(5 * 60);
pub const IDLE_DIM_DURATION: Duration = Duration::from_secs(30 * 60);

/// Calculate the render opacity and bubble state for a repository based on last activity.
#[must_use]
pub fn calculate_bubble_metrics(last_active: Option<Instant>, now: Instant) -> (f32, bool, u64) {
    if let Some(timestamp) = last_active {
        let elapsed = now.saturating_duration_since(timestamp).as_secs();
        let (opacity, is_fresh) = if elapsed < 10 {
            (1.0, true)
        } else if elapsed < 60 {
            (0.85, false)
        } else if elapsed < 300 {
            (0.65, false)
        } else if elapsed < 1800 {
            (0.40, false)
        } else {
            (0.25, false)
        };
        (opacity, is_fresh, elapsed)
    } else {
        (1.0, false, 0)
    }
}

/// Backwards-compatible opacity calculation helper.
#[must_use]
pub fn calculate_repo_opacity(last_active: Option<Instant>, now: Instant) -> f32 {
    let (opacity, _, _) = calculate_bubble_metrics(last_active, now);
    if opacity <= 0.3 {
        0.3
    } else {
        1.0
    }
}

/// Format elapsed seconds into human-readable calm recency.
#[must_use]
pub fn format_recency(elapsed_secs: u64) -> String {
    if elapsed_secs < 10 {
        "just now".to_string()
    } else if elapsed_secs < 60 {
        format!("{elapsed_secs}s ago")
    } else if elapsed_secs < 3600 {
        format!("{}m ago", elapsed_secs / 60)
    } else {
        format!("{}h ago", elapsed_secs / 3600)
    }
}

/// Render the stacked desktop HUD view containing all enabled repositories.
pub fn view_hud(app: &GitHudApp) -> Element<'_, Message> {
    let now = Instant::now();
    let position = app.config.position;

    let (horiz_align, vert_align) = match position {
        HudPosition::TopLeft | HudPosition::CenterLeft | HudPosition::BottomLeft => (
            cosmic::iced::alignment::Horizontal::Left,
            match position {
                HudPosition::TopLeft => cosmic::iced::alignment::Vertical::Top,
                HudPosition::BottomLeft => cosmic::iced::alignment::Vertical::Bottom,
                _ => cosmic::iced::alignment::Vertical::Center,
            },
        ),
        HudPosition::TopRight | HudPosition::CenterRight | HudPosition::BottomRight => (
            cosmic::iced::alignment::Horizontal::Right,
            match position {
                HudPosition::TopRight => cosmic::iced::alignment::Vertical::Top,
                HudPosition::BottomRight => cosmic::iced::alignment::Vertical::Bottom,
                _ => cosmic::iced::alignment::Vertical::Center,
            },
        ),
        HudPosition::TopCenter => (
            cosmic::iced::alignment::Horizontal::Center,
            cosmic::iced::alignment::Vertical::Top,
        ),
        HudPosition::BottomCenter => (
            cosmic::iced::alignment::Horizontal::Center,
            cosmic::iced::alignment::Vertical::Bottom,
        ),
        HudPosition::Center => (
            cosmic::iced::alignment::Horizontal::Center,
            cosmic::iced::alignment::Vertical::Center,
        ),
    };

    let mut hud_column = column![].spacing(6).padding(4).align_x(horiz_align);
    let mut any_visible = false;

    for repo in &app.config.repos {
        if !repo.show_on_hud {
            continue;
        }

        any_visible = true;
        let last_active = app.last_activity.get(&repo.path).copied();
        let (_opacity, is_fresh, elapsed) = calculate_bubble_metrics(last_active, now);

        let layout = app.repos_data.get(&repo.path);
        let is_dirty = layout.is_some_and(|l| l.has_uncommitted_changes);

        // Status indicator dot (solid on fresh or dirty, hollow on quiet)
        let status_dot = if is_fresh || is_dirty { "●" } else { "○" };

        if let Some(l) = layout {
            if let Some(head_node) = l.nodes.first() {
                let commit = &head_node.commit;
                let short_hash = if commit.id.0.len() >= 7 {
                    &commit.id.0[..7]
                } else {
                    &commit.id.0
                };

                let agent_str = commit
                    .agent_badge
                    .as_ref()
                    .map(|b| format!("[{b}]"))
                    .unwrap_or_else(|| "[Dev]".to_string());

                let mut summary_clean = commit.summary.clone();
                if summary_clean.len() > 32 {
                    summary_clean.truncate(29);
                    summary_clean.push_str("...");
                }

                let bubble_content = row![
                    text(status_dot).size(11),
                    text(&repo.name).size(11).font(cosmic::font::semibold()),
                    text(short_hash).size(10),
                    text(agent_str).size(10),
                    text(summary_clean).size(11),
                    text(format_recency(elapsed)).size(10),
                ]
                .spacing(8)
                .align_y(cosmic::iced::Alignment::Center);

                let bubble_container = container(bubble_content)
                    .class(cosmic::theme::Container::Card)
                    .padding(if is_fresh { [6, 12] } else { [4, 10] });

                hud_column = hud_column.push(bubble_container);
            }
        } else {
            let bubble_content = row![
                text(status_dot).size(11),
                text(&repo.name).size(11).font(cosmic::font::semibold()),
                text("Scanning git history...").size(11),
            ]
            .spacing(8)
            .align_y(cosmic::iced::Alignment::Center);

            let bubble_container = container(bubble_content)
                .class(cosmic::theme::Container::Card)
                .padding([4, 10]);

            hud_column = hud_column.push(bubble_container);
        }
    }

    if !any_visible {
        return container(column![]).into();
    }

    container(hud_column)
        .width(Length::Fixed(420.0))
        .height(Length::Fixed(220.0))
        .align_x(horiz_align)
        .align_y(vert_align)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_opacity_when_recently_active() {
        let now = Instant::now();
        let (opacity, is_fresh, _) = calculate_bubble_metrics(Some(now), now);
        assert_eq!(opacity, 1.0);
        assert!(is_fresh);
    }

    #[test]
    fn dimmed_opacity_after_thirty_minutes() {
        let now = Instant::now();
        let past = now - Duration::from_secs(31 * 60);
        let (opacity, is_fresh, _) = calculate_bubble_metrics(Some(past), now);
        assert_eq!(opacity, 0.25);
        assert!(!is_fresh);
    }

    #[test]
    fn full_opacity_when_no_recorded_timestamp() {
        let now = Instant::now();
        let (opacity, is_fresh, _) = calculate_bubble_metrics(None, now);
        assert_eq!(opacity, 1.0);
        assert!(!is_fresh);
    }

    #[test]
    fn formats_recency_human_readably() {
        assert_eq!(format_recency(5), "just now");
        assert_eq!(format_recency(42), "42s ago");
        assert_eq!(format_recency(180), "3m ago");
        assert_eq!(format_recency(7200), "2h ago");
    }
}
