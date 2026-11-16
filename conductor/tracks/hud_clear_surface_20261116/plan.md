# Plan: HUD clear surface

## Target scope

Modify:

- `src/ui/mod.rs`

Do not modify other files in this track. Bubble drawing stays in `hud_view.rs` for the age-fade track.

## Contract

`create_hud_surface_task` passes `LiveSettings` with:

- `corners`: all zeros (already)
- `blur`: `Some(false)` so libcosmic calls the layer blur clear (`blur(id, None)`) on create and again on theme updates

`view_hud` root container keeps the default transparent container class. No `WindowBackground`.

## Phases

### Phase 1 — Surface opt-out

- [x] Task: Add a unit-level assertion if a pure helper is extracted; otherwise document the LiveSettings in a small test only if the settings struct can be built without a display. Prefer a focused test of any new helper `hud_live_settings() -> LiveSettings` that returns blur false and zero corners. <!-- skills: test-driven-development, rust-engineer -->
    - [x] Write the failing test for `hud_live_settings`.
    - [x] Set `blur: Some(false)` in `create_hud_surface_task` via that helper.
- [x] Task: Conductor - User Manual Verification 'Phase 1' (Protocol in workflow.md)

## Verification

`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt`.

Manual: transparency on, HUD shows bubbles only, clicks pass through the old rectangle.
