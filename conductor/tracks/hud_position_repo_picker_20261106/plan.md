# Implementation Plan: Configurable HUD Positioning and Repository Picker

## Phase 1: Model & Layer-Shell Anchoring
- [ ] Task: Extend `GitHudConfig` with `HudPosition` and `git_client_cmd` <!-- skills: rust-master, api-and-interface-design -->
    - [ ] Define `HudPosition` enum with 9 screen positions and `Default` (`TopRight`)
    - [ ] Update `GitHudConfig` and `cosmic-config` serialization
- [ ] Task: Implement Wayland `wlr-layer-shell` anchor and margin mapper <!-- skills: rust-master, performance-optimization -->
    - [ ] Map each `HudPosition` to `Anchor` flags and margin tuples
    - [ ] Write unit tests for position-to-anchor mapping
- [ ] Task: Conductor - User Manual Verification 'Phase 1: Model & Layer-Shell Anchoring' (Protocol in workflow.md)

## Phase 2: Popup UI Controls & Folder Picker
- [ ] Task: Add folder picker dialog and repository removal to popup view <!-- skills: senior-frontend, rust-master -->
    - [ ] Add `rfd` or desktop portal folder selector invocation
    - [ ] Wire add/remove repo messages to config updates and watcher pipeline
- [ ] Task: Add HUD position and Git client configuration inputs <!-- skills: senior-frontend, design-system-tokens -->
- [ ] Task: Conductor - User Manual Verification 'Phase 2: Popup UI Controls & Folder Picker' (Protocol in workflow.md)
