# Plan: Remove unused popup/graph canvas code

## Target scope

- `src/ui/mod.rs`
- `src/ui/graph_canvas.rs` (remove if dead)
- `src/lib.rs` / other exports if applicable
- any related messages/state

## Phases

### Phase 1 — Confirm and remove
- [x] Task: Prove `graph_canvas`/popup paths are unused; remove module, exports, and `popup_id` plumbing safely. <!-- skills: rust-engineer, code-simplification -->
- [x] Task: Clean up any now-unused imports/types/messages. <!-- skills: rust-engineer -->

### Phase 2 — Verification
- [x] Task: Run fmt/test/clippy; smoke-check HUD and settings launch. <!-- skills: test-driven-development -->
- [x] Task: Conductor - User Manual Verification (HUD bubbles, settings window, tray actions unchanged).

## Verification

`cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings`
Manual: no behavioral regression in active surfaces.
