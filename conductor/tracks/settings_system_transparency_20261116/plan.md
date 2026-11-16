# Plan: settings system transparency

## Target scope

Modify:

- `src/ui/mod.rs` (`open_settings_window`, window view shell)
- `src/ui/settings/mod.rs` (picker overlay scrim only)

Do not change card contents in `about.rs`, `general.rs`, or `repositories.rs`.

## Contract

`open_settings_window`:

- If `settings_window_id` is set, `gain_focus` only.
- Else `cosmic::surface::action::app_window`:
  - `LiveSettings { blur: None, corners: None, padding: None }`
  - `window::Settings`: centered, size 680 by 720, `decorations: false`, `exit_on_close_request: false`, `resizable: true`, `transparent: true`, min size about 500 by 360
  - view closure returns the same header-plus-body tree `view_window` uses for this id
- Dispatch `cosmic::Action::Surface(action)` and set `settings_window_id` immediately from the returned id.
- `Message::SettingsOpened` can remain as a no-op focus record if the id is already stored.

Picker overlay in `view_settings_window`:

- Full-size scrim container using `Container::Dialog(true)` (or `WindowBackground` if Dialog clips badly) behind the existing centered picker.
- Picker panel itself unchanged.

## Phases

### Phase 1 — Tracked settings window

- [x] Task: Switch `open_settings_window` to `app_window` with `transparent: true` and live blur unset. Keep single-instance focus behavior. <!-- skills: rust-engineer, source-driven-development -->
    - [x] Confirm `app_window` signature against the pinned libcosmic checkout before editing.
    - [x] Wire the surface action into the existing task return type.
- [x] Task: Conductor - User Manual Verification 'Phase 1' (Protocol in workflow.md)

### Phase 2 — Picker scrim

- [x] Task: Put a dialog scrim under the color picker stack so the modal stays readable on a translucent window. <!-- skills: senior-frontend -->
- [x] Task: Conductor - User Manual Verification 'Phase 2' (Protocol in workflow.md)

## Verification

`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt`.

Manual, both transparency on and off: open settings from the tray, scroll, resize, open and close the color picker, close the window, confirm the HUD and tray remain.
