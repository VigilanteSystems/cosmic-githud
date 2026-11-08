# Implementation Plan: Native COSMIC Settings Look

## Phase 1: Nav rail + layout
- [x] Task: Add `nav_model: nav_bar::Model` + `selected_page: SettingsPage` state; build 5 entries with icons <!-- skills: frontend-ui-engineering, rust-engineer -->
- [x] Task: `Message::NavSelected(nav_bar::Id)` + update arm (activate + resolve page via `data::<SettingsPage>`) <!-- skills: rust-engineer, test-driven-development -->
- [x] Task: Rewrite `build_settings_content`: row[nav_bar, scrollable(page pane)]; banner + footer inside pane <!-- skills: frontend-ui-engineering -->

## Phase 2: System color picker
- [x] Task: Replace custom `settings/color_picker.rs` with system `cosmic::widget::color_picker` integration <!-- skills: frontend-ui-engineering, rust-engineer -->
- [x] Task: `OpenColorPicker(target)` rebuilds model from target color + activates; `ColorPickerUpdate(u)` forwards to model; on `AppliedColor`/`ActionFinished` write hex back to config, on `Cancel` close <!-- skills: rust-engineer -->
- [x] Task: Add `color_to_hex(Color)->String` helper + tests in model.rs <!-- skills: rust-engineer, test-driven-development -->
- [x] Task: Remove obsolete hue/swatch state + messages <!-- skills: rust-engineer -->

## Phase 3: Verify
- [x] Task: cargo test + clippy -D warnings green; manual check nav switch + picker save/cancel write-back
