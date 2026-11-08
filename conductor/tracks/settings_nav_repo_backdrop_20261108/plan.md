# Implementation Plan: Settings Nav + Per-Repo Backdrop

## Phase 1: Navigation & chrome
- [x] Task: Rename General title to Settings; reorder ALL to Repositories, Settings, About <!-- skills: frontend-ui-engineering -->
- [x] Task: Window header title GitHUD <!-- skills: frontend-ui-engineering -->

## Phase 2: Repo row control
- [x] Task: Replace toggler with compact checkbox <!-- skills: frontend-ui-engineering -->

## Phase 3: Per-repo backdrop
- [x] Task: Add bg_color/bg_opacity to WatchedRepo + config tests <!-- skills: rust-engineer, test-driven-development -->
- [x] Task: Add ColorTarget::RepoBg + picker write-back + opacity message <!-- skills: rust-engineer -->
- [x] Task: Opacity slider in picker modal for backdrop targets <!-- skills: frontend-ui-engineering -->
- [x] Task: Per-repo backdrop swatch button in repo rows <!-- skills: frontend-ui-engineering -->
- [x] Task: HUD resolves per-repo tint/alpha with global fallback <!-- skills: rust-engineer, test-driven-development -->

## Phase 4: Verify
- [x] Task: cargo test + clippy -D warnings; manual check nav order, checkbox, per-repo picker
