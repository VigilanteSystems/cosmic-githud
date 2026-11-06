# Implementation Plan: Configurable HUD Positioning and Repository Picker

## Phase 1: Model & Layer-Shell Anchoring
- [x] Task: Extend `GitHudConfig` with `HudPosition` and `git_client_cmd` <!-- skills: rust-master, api-and-interface-design -->
    - [x] Define `HudPosition` enum with 9 screen positions and `Default` (`TopRight`)
    - [x] Update `GitHudConfig` and `cosmic-config` serialization
- [x] Task: Implement Wayland `wlr-layer-shell` anchor and margin mapper <!-- skills: rust-master, performance-optimization -->
    - [x] Map each `HudPosition` to `Anchor` flags and margin tuples
    - [x] Write unit tests for position-to-anchor mapping
- [x] Task: Conductor - User Manual Verification 'Phase 1: Model & Layer-Shell Anchoring' (Protocol in workflow.md)

## Phase 2: Popup UI Controls & Folder Picker
- [x] Task: Add folder picker dialog and repository removal to popup view <!-- skills: senior-frontend, rust-master -->
    - [x] Add `rfd` or desktop portal folder selector invocation
    - [x] Wire add/remove repo messages to config updates and watcher pipeline
- [x] Task: Add HUD position and Git client configuration inputs <!-- skills: senior-frontend, design-system-tokens -->
- [x] Task: Conductor - User Manual Verification 'Phase 2: Popup UI Controls & Folder Picker' (Protocol in workflow.md)
