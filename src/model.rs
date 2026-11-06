//! Shared contracts for the git backend, config, and both window surfaces.
//!
//! `has_uncommitted_changes` stays `false` inside [`crate::git_backend::layout::compute_layout`].
//! The index watcher (Task 2) sets that flag on the layout it already built.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitId(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HudPosition {
    #[default]
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
    CenterLeft,
    CenterRight,
    TopCenter,
    BottomCenter,
    Center,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHudConfig {
    pub repos: Vec<WatchedRepo>,
    /// Commits drawn on the desktop HUD. `0` is the derived default; Task 3
    /// treats that as 8 when creating a fresh config.
    pub max_commits_hud: usize,
    /// Desktop HUD anchor position on screen.
    #[serde(default)]
    pub position: HudPosition,
    /// External git client command to execute on click (e.g., "github-desktop", "gitkraken", "xdg-open").
    #[serde(default)]
    pub git_client_cmd: Option<String>,
    /// Whether to color the commit text on the HUD using the repository color.
    #[serde(default)]
    pub color_commit_text: bool,
    /// Whether to draw a backdrop background on HUD commit bubbles.
    #[serde(default)]
    pub hud_bubble_bg: bool,
    /// Custom background color for HUD commit bubbles in hex format (e.g., "#14141ed9").
    #[serde(default)]
    pub hud_bg_color: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchedRepo {
    pub name: String,
    pub path: PathBuf,
    pub show_on_hud: bool,
    /// Custom color hex code assigned to the repository (e.g., "#4ade80").
    #[serde(default)]
    pub color: Option<String>,
}

/// Curated vibrant color presets for repositories.
pub const REPO_COLOR_PRESETS: &[(&str, &str)] = &[
    ("Green", "#4ade80"),
    ("Blue", "#60a5fa"),
    ("Purple", "#c084fc"),
    ("Orange", "#fb923c"),
    ("Red", "#f87171"),
    ("Yellow", "#facc15"),
    ("Cyan", "#22d3ee"),
    ("Pink", "#f472b6"),
];

/// Curated background presets for the HUD commit bubble backdrop.
pub const HUD_BG_PRESETS: &[(&str, &str)] = &[
    ("Dark Glass", "#14141ed9"),
    ("Slate", "#1e293bd9"),
    ("Pitch Black", "#050505f0"),
    ("Midnight", "#0f172af0"),
    ("Charcoal", "#262626e6"),
];

/// Parses a 6-digit (`#RRGGBB`) or 8-digit (`#RRGGBBAA`) hex string into [`cosmic::iced::Color`].
#[must_use]
pub fn parse_hex_color(hex: &str) -> Option<cosmic::iced::Color> {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some(cosmic::iced::Color::from_rgb8(r, g, b))
    } else if s.len() == 8 {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        let a = u8::from_str_radix(&s[6..8], 16).ok()? as f32 / 255.0;
        Some(cosmic::iced::Color::from_rgba(
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            a,
        ))
    } else {
        None
    }
}

#[derive(Clone, Debug)]
pub struct RawCommit {
    pub id: CommitId,
    pub parents: Vec<CommitId>,
    pub summary: String,
    pub agent_badge: Option<String>,
    pub timestamp: i64,
    pub branches: Vec<String>,
    pub is_head: bool,
}

#[derive(Clone, Debug)]
pub struct PositionedNode {
    pub commit: RawCommit,
    pub lane: usize,
    pub row: usize,
    pub color_idx: usize,
}

#[derive(Clone, Debug)]
pub enum EdgeType {
    Straight,
    Fork,
    Merge,
}

#[derive(Clone, Debug)]
pub struct GraphEdge {
    pub from_lane: usize,
    pub from_row: usize,
    pub to_lane: usize,
    pub to_row: usize,
    pub color_idx: usize,
    pub edge_type: EdgeType,
}

#[derive(Clone, Debug, Default)]
pub struct DagLayout {
    pub nodes: Vec<PositionedNode>,
    pub edges: Vec<GraphEdge>,
    pub has_uncommitted_changes: bool,
    pub max_lanes: usize,
}
