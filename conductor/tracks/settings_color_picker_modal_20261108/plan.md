# Implementation Plan: Color Picker Modal Polish

## Phase 1: Centered overlay
- [x] Task: Render picker via iced Stack centered over settings content; remove popover wrapper <!-- skills: frontend-ui-engineering, rust-engineer -->
- [x] Task: Triggers open/close the modal state directly <!-- skills: rust-engineer -->

## Phase 2: Modal layout cleanup
- [x] Task: Remove "Rainbow strip" and "Palette" labels <!-- skills: frontend-ui-engineering -->
- [x] Task: Double swatch dot size (12→24); hex field 240→120 <!-- skills: frontend-ui-engineering -->
- [x] Task: Bottom-center Cancel/Save row <!-- skills: frontend-ui-engineering -->

## Phase 3: Verify
- [x] Task: cargo test + clippy -D warnings; visual check modal centered and readable
