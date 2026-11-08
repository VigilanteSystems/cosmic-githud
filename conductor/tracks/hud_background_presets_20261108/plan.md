# Implementation Plan: HUD Background Render Engine

## Phase 1: Resolution + Rendering
- [x] Task: Add `resolve_hud_background` + tests <!-- skills: rust-engineer, test-driven-development -->
    - [x] RGB/alpha precedence, alpha extraction, clamping
- [x] Task: Apply glass style in `view_hud` bubble container <!-- skills: rust-engineer, frontend-ui-engineering -->
    - [x] hairline border + radius 8 + rgba background
- [x] Task: Verify `cargo test` green
