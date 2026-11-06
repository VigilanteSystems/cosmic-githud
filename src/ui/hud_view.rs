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

use crate::model::{parse_hex_color, HudPosition};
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
///
/// Follows standard duration units:
/// - sec: seconds
/// - min: minutes
/// - h: hours
/// - d: days
/// - m: months
/// - y: years
#[must_use]
pub fn format_recency(elapsed_secs: u64) -> String {
    if elapsed_secs < 10 {
        "just now".to_string()
    } else if elapsed_secs < 60 {
        format!("{elapsed_secs}sec ago")
    } else if elapsed_secs < 3600 {
        format!("{}min ago", elapsed_secs / 60)
    } else if elapsed_secs < 86400 {
        format!("{}h ago", elapsed_secs / 3600)
    } else if elapsed_secs < 86400 * 30 {
        format!("{}d ago", elapsed_secs / 86400)
    } else if elapsed_secs < 86400 * 365 {
        format!("{}m ago", elapsed_secs / (86400 * 30))
    } else {
        format!("{}y ago", elapsed_secs / (86400 * 365))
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

        let default_color = cosmic::iced::Color::from_rgb(0.4, 0.75, 1.0);
        let repo_color = repo
            .color
            .as_deref()
            .and_then(parse_hex_color)
            .unwrap_or(default_color);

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
                if summary_clean.len() > 36 {
                    summary_clean.truncate(33);
                    summary_clean.push_str("...");
                }

                let dot_widget = text(status_dot).size(11).class(repo_color);

                let now_unix = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);

                let recency_str = if commit.timestamp > 0 {
                    let commit_age = now_unix.saturating_sub(commit.timestamp) as u64;
                    format_recency(commit_age)
                } else {
                    format_recency(elapsed)
                };

                let bubble_content = if app.config.color_commit_text {
                    row![
                        dot_widget,
                        text(short_hash).size(10).class(repo_color),
                        text(agent_str).size(11).class(repo_color),
                        text(summary_clean).size(11).class(repo_color),
                        text(recency_str).size(10).class(repo_color),
                    ]
                    .spacing(6)
                } else {
                    row![
                        dot_widget,
                        text(short_hash).size(10),
                        text(agent_str).size(11),
                        text(summary_clean).size(11),
                        text(recency_str).size(10),
                    ]
                    .spacing(6)
                };

                let bubble_container = if app.config.hud_bubble_bg {
                    let bg_color = app
                        .config
                        .hud_bg_color
                        .as_deref()
                        .and_then(parse_hex_color)
                        .unwrap_or(cosmic::iced::Color::from_rgba(0.08, 0.08, 0.12, 0.85));

                    container(bubble_content)
                        .padding(if is_fresh { [6, 10] } else { [4, 8] })
                        .class(cosmic::theme::Container::custom(move |_| {
                            cosmic::iced::widget::container::Style {
                                background: Some(cosmic::iced::Background::Color(bg_color)),
                                border: cosmic::iced::Border {
                                    radius: 6.0.into(),
                                    ..Default::default()
                                },
                                ..Default::default()
                            }
                        }))
                } else {
                    container(bubble_content).padding(if is_fresh { 6 } else { 3 })
                };

                hud_column = hud_column.push(bubble_container);
            }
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
        assert_eq!(format_recency(42), "42sec ago");
        assert_eq!(format_recency(180), "3min ago");
        assert_eq!(format_recency(7200), "2h ago");
        assert_eq!(format_recency(86400 * 2), "2d ago");
        assert_eq!(format_recency(86400 * 25), "25d ago");
        assert_eq!(format_recency(86400 * 60), "2m ago");
        assert_eq!(format_recency(86400 * 400), "1y ago");
    }
}
