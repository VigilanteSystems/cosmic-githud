# Implementation Plan: HUD Repo TTL Timing + Custom Time Entry

## Phase 1: Timing verification
- [x] Task: Re-verify `should_show_repo` + Tick repaint path; add exact-boundary tests if missing <!-- skills: rust-engineer, test-driven-development -->

## Phase 2: Custom entry
- [x] Task: `split_ttl` helper + tests in model.rs <!-- skills: rust-engineer, test-driven-development -->
- [x] Task: `SetTtlHours/Minutes/Seconds` messages + update arms (recompute total, 0→None) <!-- skills: rust-engineer -->
- [x] Task: General page: presets row + H/M/S spin buttons with derived values <!-- skills: frontend-ui-engineering -->

## Phase 3: Verify
- [x] Task: cargo test + clippy -D warnings green; manual check: preset click updates spins, spin edit updates TTL, row drops at exact boundary
