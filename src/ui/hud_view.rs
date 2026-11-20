//! Transparent wlr-layer-shell Desktop HUD.
//!
//! Provides an ambient, glanceable "Git Weather" activity bubbler:
//! shows background AI agent or developer activity, recent commit messages bubbling out,
//! and calm opacity decay preserving developer flow state.

#![forbid(unsafe_code)]

use std::time::Duration;

use cosmic::iced::Length;
use cosmic::widget::{column, container, row, text};
use cosmic::Element;

use crate::model::{parse_hex_color, unix_now, GitHudConfig, HudPosition};
use crate::ui::{GitHudApp, Message};

pub const FRESH_BUBBLE_DURATION: Duration = Duration::from_secs(10);
pub const RECENT_ACTIVITY_DURATION: Duration = Duration::from_secs(5 * 60);
pub const IDLE_DIM_DURATION: Duration = Duration::from_secs(30 * 60);

/// Opacity floor for a bubble that has finished fading.
pub const AGE_FLOOR: f32 = 0.32;
/// Size floor for a bubble that has finished fading while shrink is enabled.
pub const AGE_SHRINK_FLOOR: f32 = 0.8;
/// Seconds a bubble stays at full strength after activity.
pub const AGE_FRESH_SECS: u64 = 10;
/// Fade length when no repository TTL is set.
pub const AGE_DEFAULT_HORIZON: u64 = 30 * 60;
/// Base layer-shell surface size in logical pixels.
pub const HUD_BASE_SURFACE_WIDTH: f32 = 420.0;
pub const HUD_BASE_SURFACE_HEIGHT: f32 = 220.0;

/// Fade horizon for a repository TTL, clamped to 60 seconds through 30 minutes.
fn age_horizon(ttl: Option<u64>) -> u64 {
    ttl.unwrap_or(AGE_DEFAULT_HORIZON)
        .clamp(60, AGE_DEFAULT_HORIZON)
}

/// Strength of a bubble from its age.
///
/// When no repository TTL is set (`None`, timer Off), bubbles stay at full
/// opacity (`1.0`). When a TTL is set, bubbles stay full for the first 10
/// seconds, then smoothstep down to [`AGE_FLOOR`] over the horizon clamped to
/// 60 seconds through 30 minutes.
#[must_use]
pub fn bubble_age_opacity(elapsed_secs: u64, ttl: Option<u64>) -> f32 {
    if ttl.is_none() {
        return 1.0;
    }
    let horizon = age_horizon(ttl);
    if elapsed_secs <= AGE_FRESH_SECS {
        return 1.0;
    }
    if elapsed_secs >= horizon {
        return AGE_FLOOR;
    }
    let t = (elapsed_secs - AGE_FRESH_SECS) as f32 / (horizon - AGE_FRESH_SECS) as f32;
    let s = t * t * (3.0 - 2.0 * t);
    1.0 + (AGE_FLOOR - 1.0) * s
}

/// Size factor for a bubble from its age.
///
/// Full size for the first 10 seconds, then a smoothstep down to
/// [`AGE_SHRINK_FLOOR`] on the same horizon as [`bubble_age_opacity`].
#[must_use]
pub fn bubble_age_scale(elapsed_secs: u64, ttl: Option<u64>) -> f32 {
    let horizon = age_horizon(ttl);
    if elapsed_secs <= AGE_FRESH_SECS {
        return 1.0;
    }
    if elapsed_secs >= horizon {
        return AGE_SHRINK_FLOOR;
    }
    let t = (elapsed_secs - AGE_FRESH_SECS) as f32 / (horizon - AGE_FRESH_SECS) as f32;
    let s = t * t * (3.0 - 2.0 * t);
    1.0 + (AGE_SHRINK_FLOOR - 1.0) * s
}

/// Layer-shell surface size for a bubble-size multiplier.
#[must_use]
pub fn hud_surface_size(scale: f32) -> (u32, u32) {
    (
        (HUD_BASE_SURFACE_WIDTH * scale).round() as u32,
        (HUD_BASE_SURFACE_HEIGHT * scale).round() as u32,
    )
}

/// Scale a geometry value, keeping it at least `1.0`.
fn scaled(base: f32, scale: f32) -> f32 {
    (base * scale).max(1.0)
}

/// Scale a text point size, clamped to a sane range.
fn scaled_text_size(base: f32, scale: f32) -> u16 {
    (base * scale).round().clamp(1.0, 48.0) as u16
}

/// Calculate the render opacity and bubble state for a repository based on last activity.
///
/// `ttl` is the repository display lifetime. `None` fades across 30 minutes.
#[must_use]
pub fn calculate_bubble_metrics(
    last_active_unix: Option<i64>,
    now_unix: i64,
    ttl: Option<u64>,
) -> (f32, bool, u64) {
    if let Some(timestamp) = last_active_unix {
        let elapsed = now_unix.saturating_sub(timestamp) as u64;
        let opacity = bubble_age_opacity(elapsed, ttl);
        (opacity, elapsed < AGE_FRESH_SECS, elapsed)
    } else {
        (1.0, false, 0)
    }
}

/// Backwards-compatible opacity calculation helper.
#[must_use]
pub fn calculate_repo_opacity(last_active_unix: Option<i64>, now_unix: i64) -> f32 {
    let (opacity, _, _) = calculate_bubble_metrics(last_active_unix, now_unix, None);
    if opacity <= 0.3 {
        0.3
    } else {
        1.0
    }
}

/// Whether a repo row should still render on the HUD, given its last activity.
///
/// `None` ttl means "always show"; `None` activity means "never seen, show".
/// Otherwise the row is visible only while `elapsed < ttl`.
#[must_use]
pub fn should_show_repo(last_active_unix: Option<i64>, now_unix: i64, ttl: Option<u64>) -> bool {
    match (last_active_unix, ttl) {
        (None, _) => true,
        (Some(_), None) => true,
        (Some(ts), Some(ttl)) => (now_unix.saturating_sub(ts) as u64) < ttl,
    }
}

/// Resolve a backdrop into `(rgb_tint, alpha)` from an optional tint and opacity.
///
/// Precedence: tint hex (default `#14141e`); alpha from `opacity`, else a
/// legacy 8-digit hex alpha, else `0.85`.
#[must_use]
pub fn resolve_background(tint: Option<&str>, opacity: Option<f32>) -> (cosmic::iced::Color, f32) {
    let base = tint
        .and_then(parse_hex_color)
        .unwrap_or_else(|| cosmic::iced::Color::from_rgb8(0x14, 0x14, 0x1e));

    let alpha = match opacity {
        Some(a) => a,
        None => {
            let has_legacy_alpha = tint
                .map(|s| s.trim().trim_start_matches('#').len() == 8)
                .unwrap_or(false);
            if has_legacy_alpha {
                base.a
            } else {
                0.85
            }
        }
    };

    (base, alpha.clamp(0.0, 1.0))
}

/// Resolve the global HUD backdrop into `(rgb_tint, alpha)`.
#[must_use]
pub fn resolve_hud_background(cfg: &GitHudConfig) -> (cosmic::iced::Color, f32) {
    resolve_background(cfg.hud_bg_color.as_deref(), cfg.hud_bg_opacity)
}

/// Resolve a repository's backdrop.
///
/// A repo that defines its own tint defaults to a visible `0.85` alpha (unless
/// it also sets `bg_opacity`). Repos without a tint inherit the global tint and
/// global opacity.
#[must_use]
pub fn resolve_repo_background(
    cfg: &GitHudConfig,
    repo: &crate::model::WatchedRepo,
) -> (cosmic::iced::Color, f32) {
    match repo.bg_color.as_deref() {
        Some(tint) => {
            // A repo-specific tint is fully opaque unless the repo sets its
            // own opacity in the picker.
            let (color, alpha) = resolve_background(Some(tint), repo.bg_opacity);
            (
                color,
                if repo.bg_opacity.is_some() {
                    alpha
                } else {
                    1.0
                },
            )
        }
        None => resolve_background(
            cfg.hud_bg_color.as_deref(),
            repo.bg_opacity.or(cfg.hud_bg_opacity),
        ),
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
    let now_unix = unix_now();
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

    let user_scale = app.config.bubble_size.scale();
    let (surface_width, surface_height) = hud_surface_size(user_scale);
    let mut hud_column = column![]
        .spacing(scaled(6.0, user_scale))
        .padding(scaled(4.0, user_scale))
        .align_x(horiz_align);
    let mut any_visible = false;
    let ttl = app.config.hud_repo_ttl_secs;

    for repo in &app.config.repos {
        if !repo.show_on_hud {
            continue;
        }

        let last_active = app.last_activity.get(&repo.path).copied();
        if !should_show_repo(last_active, now_unix, ttl) {
            continue;
        }

        any_visible = true;
        let (age, is_fresh, elapsed) = calculate_bubble_metrics(last_active, now_unix, ttl);
        let age_scale = if app.config.bubble_age_shrink {
            bubble_age_scale(elapsed, ttl)
        } else {
            1.0
        };
        let scale = user_scale * age_scale;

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

                let bubble_text = if app.config.hud_show_repo_name {
                    let mut name = repo.name.clone();
                    if name.len() > 36 {
                        name.truncate(33);
                        name.push_str("...");
                    }
                    name
                } else {
                    let mut summary_clean = commit.summary.clone();
                    if summary_clean.len() > 36 {
                        summary_clean.truncate(33);
                        summary_clean.push_str("...");
                    }
                    summary_clean
                };

                let mut ink = if app.config.color_commit_text {
                    repo_color
                } else {
                    let theme_ink: cosmic::iced::Color =
                        cosmic::theme::active().cosmic().on_bg_color().into();
                    theme_ink
                };
                ink.a *= age;
                let dot_ink = {
                    let mut c = repo_color;
                    c.a *= age;
                    c
                };
                let dot_widget = text(status_dot)
                    .size(scaled_text_size(11.0, scale))
                    .class(dot_ink);

                let recency_str = if commit.timestamp > 0 {
                    let commit_age = now_unix.saturating_sub(commit.timestamp) as u64;
                    format_recency(commit_age)
                } else {
                    format_recency(elapsed)
                };

                let bubble_content = row![
                    dot_widget,
                    text(short_hash)
                        .size(scaled_text_size(10.0, scale))
                        .class(ink),
                    text(agent_str)
                        .size(scaled_text_size(11.0, scale))
                        .class(ink),
                    text(bubble_text)
                        .size(scaled_text_size(11.0, scale))
                        .class(ink),
                    text(recency_str)
                        .size(scaled_text_size(10.0, scale))
                        .class(ink),
                ]
                .spacing(scaled(6.0, scale));

                // Per-repo tint and opacity, then scaled by age so the
                // bubble backdrop itself fades. The layer-shell surface
                // behind these bubbles stays clear.
                let bubble_container = {
                    let (bg_rgb, bg_alpha) = resolve_repo_background(&app.config, repo);
                    let bg_color = cosmic::iced::Color::from_rgba(
                        bg_rgb.r,
                        bg_rgb.g,
                        bg_rgb.b,
                        bg_alpha * age,
                    );
                    let border_color = cosmic::iced::Color::from_rgba(1.0, 1.0, 1.0, 0.08 * age);

                    container(bubble_content)
                        .padding(if is_fresh {
                            [scaled(6.0, scale), scaled(10.0, scale)]
                        } else {
                            [scaled(4.0, scale), scaled(8.0, scale)]
                        })
                        .class(cosmic::theme::Container::custom(move |_| {
                            cosmic::iced::widget::container::Style {
                                background: Some(cosmic::iced::Background::Color(bg_color)),
                                border: cosmic::iced::Border {
                                    radius: scaled(8.0, scale).into(),
                                    color: border_color,
                                    width: scaled(1.0, scale),
                                },
                                ..Default::default()
                            }
                        }))
                };

                hud_column = hud_column.push(bubble_container);
            }
        }
    }

    if !any_visible {
        return container(column![]).into();
    }

    container(hud_column)
        .class(cosmic::theme::Container::Transparent)
        .width(Length::Fixed(surface_width as f32))
        .height(Length::Fixed(surface_height as f32))
        .align_x(horiz_align)
        .align_y(vert_align)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_opacity_when_recently_active() {
        let now = 1_700_000_000i64;
        let (opacity, is_fresh, _) = calculate_bubble_metrics(Some(now), now, None);
        assert_eq!(opacity, 1.0);
        assert!(is_fresh);
    }

    #[test]
    fn full_opacity_when_ttl_is_off() {
        let now = 1_700_000_000i64;
        let past = now - 31 * 60;
        let (opacity, is_fresh, _) = calculate_bubble_metrics(Some(past), now, None);
        assert_eq!(opacity, 1.0);
        assert!(!is_fresh);
    }

    #[test]
    fn dimmed_opacity_after_thirty_minutes() {
        let now = 1_700_000_000i64;
        let past = now - 31 * 60;
        let (opacity, is_fresh, _) =
            calculate_bubble_metrics(Some(past), now, Some(AGE_DEFAULT_HORIZON));
        assert!((opacity - AGE_FLOOR).abs() < 0.001);
        assert!(!is_fresh);
    }

    #[test]
    fn midpoint_fade_is_between_full_and_floor() {
        let elapsed = AGE_FRESH_SECS + (AGE_DEFAULT_HORIZON - AGE_FRESH_SECS) / 2;
        let opacity = bubble_age_opacity(elapsed, Some(AGE_DEFAULT_HORIZON));
        assert!(opacity < 1.0);
        assert!(opacity > AGE_FLOOR);
        // smoothstep(0.5) = 0.5, so the midpoint is halfway to the floor.
        let expected = 1.0 + (AGE_FLOOR - 1.0) * 0.5;
        assert!((opacity - expected).abs() < 0.02);
    }

    #[test]
    fn age_shrink_tracks_the_opacity_curve_shape() {
        assert_eq!(bubble_age_scale(5, None), 1.0);
        let elapsed = AGE_FRESH_SECS + (AGE_DEFAULT_HORIZON - AGE_FRESH_SECS) / 2;
        let scale = bubble_age_scale(elapsed, None);
        assert!(scale < 1.0);
        assert!(scale > AGE_SHRINK_FLOOR);
        let expected = 1.0 + (AGE_SHRINK_FLOOR - 1.0) * 0.5;
        assert!((scale - expected).abs() < 0.01);
        assert!((bubble_age_scale(AGE_DEFAULT_HORIZON, None) - AGE_SHRINK_FLOOR).abs() < 0.001);
    }

    #[test]
    fn age_shrink_honors_ttl_clamp() {
        assert_eq!(bubble_age_scale(10, Some(120)), 1.0);
        assert!((bubble_age_scale(120, Some(120)) - AGE_SHRINK_FLOOR).abs() < 0.001);
    }

    #[test]
    fn hud_surface_size_follows_preset_scale() {
        assert_eq!(hud_surface_size(1.0), (420, 220));
        assert_eq!(hud_surface_size(1.25), (525, 275));
        assert_eq!(hud_surface_size(1.45), (609, 319));
    }

    #[test]
    fn scaled_geometry_stays_visible_and_sane() {
        assert_eq!(scaled(0.0, 1.0), 1.0);
        assert!((scaled(8.0, 0.8) - 6.4).abs() < 0.001);
        assert_eq!(scaled_text_size(11.0, 0.5), 6);
        assert_eq!(scaled_text_size(11.0, 10.0), 48);
    }

    #[test]
    fn short_ttl_reaches_floor_at_the_clamped_horizon() {
        let opacity = bubble_age_opacity(120, Some(120));
        assert!((opacity - AGE_FLOOR).abs() < 0.001);
        let still_fresh = bubble_age_opacity(10, Some(120));
        assert!((still_fresh - 1.0).abs() < 0.001);
    }

    #[test]
    fn full_opacity_when_no_recorded_timestamp() {
        let now = 1_700_000_000i64;
        let (opacity, is_fresh, _) = calculate_bubble_metrics(None, now, Some(60));
        assert_eq!(opacity, 1.0);
        assert!(!is_fresh);
    }

    #[test]
    fn shows_repo_when_ttl_unset_or_activity_unknown() {
        let now = 1_700_000_000i64;
        assert!(should_show_repo(Some(now - 999_999), now, None));
        assert!(should_show_repo(None, now, Some(86_400)));
    }

    #[test]
    fn hides_repo_once_elapsed_reaches_ttl() {
        let now = 1_700_000_000i64;
        let ttl = Some(86_400u64);
        // 23h59m elapsed -> still shown
        assert!(should_show_repo(Some(now - 86_399), now, ttl));
        // exactly ttl elapsed -> hidden (elapsed >= ttl)
        assert!(!should_show_repo(Some(now - 86_400), now, ttl));
        // well past ttl -> hidden
        assert!(!should_show_repo(Some(now - 1_000_000), now, ttl));
    }

    #[test]
    fn resolves_default_background_tint_and_opacity() {
        let cfg = GitHudConfig::default();
        let (color, alpha) = resolve_hud_background(&cfg);
        assert_eq!(color, cosmic::iced::Color::from_rgb8(0x14, 0x14, 0x1e));
        assert!((alpha - 0.85).abs() < 0.001);
    }

    #[test]
    fn opacity_field_overrides_hex_alpha() {
        let cfg = GitHudConfig {
            hud_bg_color: Some("#14141ed9".to_string()),
            hud_bg_opacity: Some(0.5),
            ..Default::default()
        };
        let (_, alpha) = resolve_hud_background(&cfg);
        assert!((alpha - 0.5).abs() < 0.001);
    }

    #[test]
    fn legacy_8_digit_hex_alpha_used_when_no_opacity() {
        let cfg = GitHudConfig {
            hud_bg_color: Some("#14141ed9".to_string()),
            hud_bg_opacity: None,
            ..Default::default()
        };
        let (_, alpha) = resolve_hud_background(&cfg);
        // d9 = 217/255 ~= 0.851
        assert!((alpha - 217.0 / 255.0).abs() < 0.01);
    }

    #[test]
    fn six_digit_hex_defaults_to_0_85_when_no_opacity() {
        let cfg = GitHudConfig {
            hud_bg_color: Some("#1e293b".to_string()),
            hud_bg_opacity: None,
            ..Default::default()
        };
        let (_, alpha) = resolve_hud_background(&cfg);
        assert!((alpha - 0.85).abs() < 0.001);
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

    fn repo_with(bg_color: Option<&str>, bg_opacity: Option<f32>) -> crate::model::WatchedRepo {
        crate::model::WatchedRepo {
            name: "r".to_string(),
            path: std::path::PathBuf::from("/tmp/r"),
            show_on_hud: true,
            color: None,
            bg_color: bg_color.map(str::to_string),
            bg_opacity,
        }
    }

    #[test]
    fn repo_tint_overrides_global_and_defaults_opaque() {
        let cfg = GitHudConfig {
            hud_bg_color: Some("#14141e".to_string()),
            hud_bg_opacity: Some(0.18),
            ..Default::default()
        };
        let repo = repo_with(Some("#be185d"), None);
        let (color, alpha) = resolve_repo_background(&cfg, &repo);
        assert_eq!(crate::model::color_to_hex(color), "#be185d");
        assert!((alpha - 1.0).abs() < 0.001);
    }

    #[test]
    fn repo_without_tint_inherits_global_tint_and_alpha() {
        let cfg = GitHudConfig {
            hud_bg_color: Some("#1e293b".to_string()),
            hud_bg_opacity: Some(0.4),
            ..Default::default()
        };
        let repo = repo_with(None, None);
        let (color, alpha) = resolve_repo_background(&cfg, &repo);
        assert_eq!(crate::model::color_to_hex(color), "#1e293b");
        assert!((alpha - 0.4).abs() < 0.001);
    }

    #[test]
    fn repo_opacity_overrides_global_tint() {
        let cfg = GitHudConfig {
            hud_bg_color: Some("#14141e".to_string()),
            hud_bg_opacity: Some(0.2),
            ..Default::default()
        };
        let repo = repo_with(None, Some(0.7));
        let (color, alpha) = resolve_repo_background(&cfg, &repo);
        assert_eq!(crate::model::color_to_hex(color), "#14141e");
        assert!((alpha - 0.7).abs() < 0.001);
    }
}
