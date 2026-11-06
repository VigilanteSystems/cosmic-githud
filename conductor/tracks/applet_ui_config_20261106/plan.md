# Implementation Plan: Applet UI and Configuration (Task 3)

## Phase 1: Configuration Engine
- [x] Task: Implement `src/config.rs` with `cosmic-config` support <!-- skills: rust-master, test-driven-development -->
    - [x] Define serialization and default config values (`max_commits_hud = 8`)
    - [x] Implement load/save helpers and tests
- [x] Task: Conductor - User Manual Verification 'Phase 1: Configuration Engine' (Protocol in workflow.md)

## Phase 2: Applet Shell & Window Routing
- [x] Task: Implement basic `GitHudApp` and 3-window router in `src/ui/mod.rs` <!-- skills: rust-master, senior-frontend -->
    - [x] Implement `cosmic::Application` trait
    - [x] Route `core.main_window_id()` to panel icon
    - [x] Render dirty status indicator dot on uncommitted changes
- [x] Task: Wire `src/main.rs` to run `cosmic::applet::run::<GitHudApp>` <!-- skills: rust-master, rust-engineer -->
- [x] Task: Conductor - User Manual Verification 'Phase 2: Applet Shell & Window Routing' (Protocol in workflow.md)

## Phase 3: Interactive Popup View
- [x] Task: Implement `src/ui/popup_view.rs` <!-- skills: senior-frontend, rust-master -->
    - [x] Build repo list view with HUD toggles and repo addition UI
    - [x] Build recent commit list with author and branch badges
- [x] Task: Conductor - User Manual Verification 'Phase 3: Interactive Popup View' (Protocol in workflow.md)
