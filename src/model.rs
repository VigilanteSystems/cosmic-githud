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
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchedRepo {
    pub name: String,
    pub path: PathBuf,
    pub show_on_hud: bool,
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
