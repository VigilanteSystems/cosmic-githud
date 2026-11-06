# SYSTEM PROMPT & ARCHITECTURE SPECIFICATION: cosmic-applet-git-hud

Status: Task 1 is implemented. Do not start Task 2 until it has been reviewed.

## 1. Context & Role

You are an expert Rust system programmer and GUI developer specializing in Pop!_OS, Wayland, and `libcosmic` (which wraps `iced`).
Your task is to build `cosmic-applet-git-hud` – a single-binary, event-driven Git DAG visualizer that operates as both a COSMIC panel applet and a transparent desktop HUD.

**Strict Constraints:**

- Use **pure Rust** and `libcosmic`. Do NOT use Tauri, GTK directly, or WebViews.
- **NO POLLING:** Do not poll `git log`. Use `notify` to watch `.git/refs/`, `.git/HEAD`, `.git/index`, and `.git/worktrees/`.
- **Zero Idle CPU:** Use `cosmic::iced::widget::canvas::Cache` for the graph rendering. Only clear the cache when a `notify` event signals an actual git change.

---

## 2. Project Structure & Setup

### `Cargo.toml`

The published feature list below is corrected against current `libcosmic` master.
That crate has no `wlr-layer-shell` feature and no `cosmic-config` feature.
`applet` + `wayland` pull winit, tokio, and `cosmic-client-toolkit` (layer shell).
`cosmic-config` is already a non-optional dependency of `libcosmic`.

```toml
[package]
name = "cosmic-applet-git-hud"
version = "0.1.0"
edition = "2021"

[dependencies]
libcosmic = { git = "https://github.com/pop-os/libcosmic.git", default-features = false, features = ["applet", "tokio", "wayland"] }
gix = { version = "0.66", default-features = false, features = ["max-performance-safe", "revision"] }
notify = "6.1"
tokio = { version = "1", features = ["sync", "time", "rt-multi-thread"] }
serde = { version = "1.0", features = ["derive"] }
```

### Folder Structure

```text
src/
├── lib.rs                  # Crate root (modules live here so tests can reach them)
├── main.rs                 # Entry: cosmic::applet::run::<GitHudApp>() in Task 3
├── model.rs                # Core data contracts
├── config.rs               # cosmic-config definitions
├── git_backend/
│   ├── mod.rs
│   ├── watcher.rs          # notify integration yielding GitChanged events
│   ├── parser.rs           # gix commit walker & agent detection
│   └── layout.rs           # Deterministic DAG Swimlane algorithm
└── ui/
    ├── mod.rs              # App state & 3-way window router
    ├── graph_canvas.rs     # iced canvas rendering (nodes, bezier edges)
    ├── hud_view.rs         # Transparent wlr-layer-shell Desktop HUD
    └── popup_view.rs       # Applet popup (Toggles & Deep-Dive list)
```

---

## 3. Core Data Contracts

See `src/model.rs`. The layout engine does not invent uncommitted state.
Callers set `DagLayout.has_uncommitted_changes` after a dirty index check.

```rust
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitId(pub String);

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GitHudConfig {
    pub repos: Vec<WatchedRepo>,
    pub max_commits_hud: usize, // e.g., 8
}

#[derive(Clone, Debug, Serialize, Deserialize)]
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
    pub agent_badge: Option<String>, // Parsed from "Co-authored-by:" or branch name
    pub timestamp: i64,
    pub branches: Vec<String>,       // Branch names pointing here
    pub is_head: bool,
}

#[derive(Clone, Debug)]
pub struct PositionedNode {
    pub commit: RawCommit,
    pub lane: usize, // X-axis (0, 1, 2...)
    pub row: usize,  // Y-axis (0, 1, 2...)
    pub color_idx: usize,
}

#[derive(Clone, Debug)]
pub enum EdgeType { Straight, Fork, Merge }

#[derive(Clone, Debug)]
pub struct GraphEdge {
    pub from_lane: usize, pub from_row: usize,
    pub to_lane: usize, pub to_row: usize,
    pub color_idx: usize,
    pub edge_type: EdgeType,
}

#[derive(Clone, Debug, Default)]
pub struct DagLayout {
    pub nodes: Vec<PositionedNode>,
    pub edges: Vec<GraphEdge>,
    pub has_uncommitted_changes: bool, // Drives the ghost node
    pub max_lanes: usize,
}
```

---

## 4. The Swimlane Algorithm (`src/git_backend/layout.rs`)

`pub fn compute_layout(commits: Vec<RawCommit>) -> DagLayout`

1. Sort `commits` chronologically descending (newest is `row = 0`). Equal timestamps break ties by commit id ascending.
2. Maintain an `active_lanes: Vec<Option<CommitId>>`.
3. Iterate commits `C` from `y = 0 .. N`:
   - Find `C.id` in `active_lanes`. If found at index `x`, `C` gets `lane = x`.
   - If not found (new branch tip), find the first `None` in `active_lanes` (or push). This is `lane = x`.
   - Resolve `C`'s parents:
     - Parent 1 (`P1`): If `P1` is already in a different lane `x2`, create a `Merge` edge from `(x, y)` to `(x2, y_target)` and set `active_lanes[x] = None`. Otherwise, set `active_lanes[x] = Some(P1)` and create a `Straight` edge.
     - Parent 2+ (`P2`): If already in `x2`, create a `Merge` edge. If not, find a free lane `x_new`, set `active_lanes[x_new] = Some(P2)`, and create a `Fork` edge. A free slot that is the current lane (it was just cleared) is a `Straight` edge, because both ends share a column.
4. A parent missing from the input does not reserve a lane. A parent already placed on an earlier row is connected to that node and does not reserve a lane again.
5. `color_idx` on a node is its lane. A fork edge takes the new lane's color. Straight and merge edges take the source lane's color.
6. `has_uncommitted_changes` stays `false`. The ghost node at `row = -1` is a Task 4 concern.

---

## 5. UI & Wayland Specifics (`libcosmic`)

**The 3-Window Router (`src/ui/mod.rs`):**

`cosmic::Application::view` routes on `window::Id`:

1. `id == self.core.main_window_id()` -> Applet icon. Colored dot when `has_uncommitted_changes` is true.
2. `Some(id) == self.popup_id` -> Interactive detailed view.
3. `Some(id) == self.hud_surface_id` -> HUD canvas.

**Wayland Layer-Shell HUD (`src/ui/hud_view.rs`):**

- Request the surface with `Layer::Bottom`, `KeyboardInteractivity::None`, and `Anchor::TOP | Anchor::RIGHT`.
- **Click-through:** once the window exists, set an empty input region so mouse clicks pass through to the desktop.
- Render repos stacked vertically. Opacity `0.3` when a repo has had no commits and no file changes for 30 minutes.

**Graph Rendering (`src/ui/graph_canvas.rs`):**

- Draw nodes as circles.
- If `has_uncommitted_changes == true`, draw a dashed, pulsating ghost node at `row = -1` above the current HEAD.
- Draw edges as cubic Bézier curves (never sharp 90-degree lines).
- Wrap rendering in `canvas::Cache`. Call `.clear()` only when the git backend reports an update.

---

## 6. Execution Plan (Agent Tasks)

Proceed sequentially. Do not start Task N+1 until Task N is fully implemented and passes `cargo check`.

- [x] **Task 1: Project Scaffolding & Core Layout Logic.** Create `Cargo.toml`, set up the folder structure, and implement `layout.rs` with the structs and swimlane algorithm. Unit-test a branch/merge layout.
- [x] **Task 2: Git Watcher & Parser.** Implement `src/git_backend/watcher.rs` (`notify`) and `parser.rs` (`gix`). Extract `Agent:` / `Co-authored-by:` trailers and detect uncommitted changes via `.git/index`. Connect them with `tokio::sync::mpsc`.
- [x] **Task 3: Basic Applet UI & Config.** Implement `main.rs` and `config.rs`. Build the `libcosmic` applet icon and popup (no graph yet). `cosmic_config` saves and loads the repo list.
- [x] **Task 4: Canvas Graph Renderer.** Implement `graph_canvas.rs`. Draw `DagLayout` on an `iced` canvas. Use `canvas::Cache`.
- [x] **Task 5: Wayland HUD Surface.** Implement `hud_view.rs`. Request `Layer::Bottom`, apply the empty input region, and render the compact graphs. Git backend updates clear the UI caches.
