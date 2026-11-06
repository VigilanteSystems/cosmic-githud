# Specification: Applet UI and Configuration (Task 3)

## Overview
Implement the COSMIC applet entry point, config persistence via `cosmic-config`, top panel icon with dirty status dot, and the interactive applet popup window.

## Functional Requirements
1. **Config Management (`src/config.rs`)**:
   - Integrate `cosmic-config` handler for `GitHudConfig`.
   - Persist list of `WatchedRepo` structs (`name`, `path`, `show_on_hud`).
   - Default `max_commits_hud` to 8 on new configuration.
2. **Applet Entry & Lifecycle (`src/main.rs`)**:
   - Initialize tokio runtime and invoke `cosmic::applet::run::<GitHudApp>()`.
   - Setup subscription to receive background git events.
3. **Applet View & Window Router (`src/ui/mod.rs`)**:
   - Manage application state (`GitHudApp`).
   - Route `core.main_window_id()` to the panel applet icon.
   - Display colored badge/dot on the icon when uncommitted changes exist.
4. **Popup View (`src/ui/popup_view.rs`)**:
   - Toggle popup upon clicking applet icon.
   - Display list of watched repositories with enable/disable HUD toggles.
   - Provide "Add Repository" path picker or text field.
   - Display recent commit summary list for the active repository.

## Acceptance Criteria
- `cosmic-config` correctly writes and reloads configuration.
- Panel icon responds to click events to toggle popup.
- Colored dot appears when `has_uncommitted_changes` is true.
- `cargo check` passes without warnings.

## Out of Scope
- Canvas DAG rendering (handled in Track 4).
- Layer-shell desktop HUD surface (handled in Track 5).
