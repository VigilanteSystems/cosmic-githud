# Implementation Plan: Wayland Desktop HUD Surface (Task 5)

## Phase 1: Wayland Layer-Shell Surface Setup
- [x] Task: Configure layer-shell surface in `src/ui/hud_view.rs` <!-- skills: rust-master, rust-engineer -->
    - [x] Request `Layer::Bottom` with `Anchor::TOP | Anchor::RIGHT`
    - [x] Configure `KeyboardInteractivity::None`
    - [x] Apply empty pointer input region for click-through behavior
- [x] Task: Integrate HUD window ID into 3-window router in `src/ui/mod.rs` <!-- skills: rust-master, senior-frontend -->
- [x] Task: Conductor - User Manual Verification 'Phase 1: Wayland Layer-Shell Surface Setup' (Protocol in workflow.md)

## Phase 2: Multi-Repo Rendering & Inactivity Dimming
- [x] Task: Implement stacked multi-repo layout with `max_commits_hud` limit <!-- skills: senior-frontend, rust-master -->
    - [x] Stack active repos vertically with clean spacing
    - [x] Render repo name header and branch status
- [x] Task: Implement inactivity timer and 0.3 opacity dimming <!-- skills: rust-master, performance-optimization -->
    - [x] Track timestamp of latest commit / watcher event
    - [x] Dim after 30 minutes of no activity; wake immediately on event
- [x] Task: Conductor - User Manual Verification 'Phase 2: Multi-Repo Rendering & Inactivity Dimming' (Protocol in workflow.md)
