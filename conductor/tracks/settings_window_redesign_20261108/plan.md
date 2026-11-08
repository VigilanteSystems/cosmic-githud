# Implementation Plan: Settings Window Redesign

## Phase 1: Module Split
- [x] Task: Create `src/ui/settings/` module scaffolding + `SettingsPage` enum <!-- skills: frontend-design, frontend-ui-engineering, ui-ux-pro-max -->
- [x] Task: Extract page builders from `popup_view.rs` into per-page modules <!-- skills: frontend-ui-engineering -->
    - [x] general, appearance, repositories, git_client, about
- [x] Task: Extract shared color picker into `color_picker.rs` <!-- skills: frontend-ui-engineering -->
- [x] Task: Add `settings_page` state + `SelectSettingsPage` message + update arm <!-- skills: frontend-ui-engineering, test-driven-development -->
- [x] Task: Rewrite router with sidebar/tab navigation + persistent banner/footer <!-- skills: frontend-design, frontend-ui-engineering -->
- [x] Task: Verify `cargo test` + `cargo build` green (behavior-preserving)
