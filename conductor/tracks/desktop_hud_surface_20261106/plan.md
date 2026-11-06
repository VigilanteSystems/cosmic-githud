# Implementation Plan: Wayland Desktop HUD Surface (Task 5)

## Phase 1: Wayland Layer-Shell Surface Setup
- [ ] Task: Configure layer-shell surface in `src/ui/hud_view.rs` <!-- skills: rust-master, rust-engineer -->
    - [ ] Request `Layer::Bottom` with `Anchor::TOP | Anchor::RIGHT`
    - [ ] Configure `KeyboardInteractivity::None`
    - [ ] Apply empty pointer input region for click-through behavior
- [ ] Task: Integrate HUD window ID into 3-window router in `src/ui/mod.rs` <!-- skills: rust-master, senior-frontend -->
- [ ] Task: Conductor - User Manual Verification 'Phase 1: Wayland Layer-Shell Surface Setup' (Protocol in workflow.md)

## Phase 2: Multi-Repo Rendering & Inactivity Dimming
- [ ] Task: Implement stacked multi-repo layout with `max_commits_hud` limit <!-- skills: senior-frontend, rust-master -->
    - [ ] Stack active repos vertically with clean spacing
    - [ ] Render repo name header and branch status
- [ ] Task: Implement inactivity timer and 0.3 opacity dimming <!-- skills: rust-master, performance-optimization -->
    - [ ] Track timestamp of latest commit / watcher event
    - [ ] Dim after 30 minutes of no activity; wake immediately on event
- [ ] Task: Conductor - User Manual Verification 'Phase 2: Multi-Repo Rendering & Inactivity Dimming' (Protocol in workflow.md)
