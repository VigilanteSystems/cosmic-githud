# Implementation Plan: Simplify Settings Cards + Repo Checkbox Position

## Phase 1: Remove cards
- [x] Task: General page renders only position + lifetime sections <!-- skills: frontend-ui-engineering -->
- [x] Task: Delete appearance module + obsolete messages/arms <!-- skills: rust-engineer -->

## Phase 2: Repo row + backdrops
- [x] Task: Row order color, backdrop, remove, checkbox <!-- skills: frontend-ui-engineering -->
- [x] Task: HUD always resolves/draws backdrop (drop global gate) <!-- skills: rust-engineer -->

## Phase 3: Verify
- [x] Task: cargo test + clippy -D warnings; visual check Settings tab has 2 cards
