# Implementation Plan: Repo HUD TTL

## Phase 1: Time Model Migration
- [x] Task: Add `unix_now()` helper in `model.rs` <!-- skills: rust-engineer, test-driven-development -->
- [x] Task: Migrate `last_activity` to `HashMap<PathBuf, i64>` in `ui/mod.rs` <!-- skills: rust-engineer, test-driven-development -->
    - [x] Non-initial update inserts `unix_now()`
    - [x] Initial update inserts head commit timestamp (when > 0)
    - [x] Remove obsolete `Instant` seeding logic
- [x] Task: Update `calculate_bubble_metrics`/`calculate_repo_opacity` to unix seconds <!-- skills: rust-engineer, test-driven-development -->

## Phase 2: Filtering
- [x] Task: Add `should_show_repo` + tests <!-- skills: rust-engineer, test-driven-development -->
- [x] Task: Apply filter in `view_hud` (skip expired rows) <!-- skills: rust-engineer -->
- [x] Task: Verify `cargo test` green
