# Specification: Settings Window Redesign

## Context
`popup_view.rs` holds one monolithic `build_settings_content` (flagged `too_many_lines`),
a single scroll page, and an inline color picker. Needs proper navigation + modular pages.

## Functional Requirements
1. Split into `src/ui/settings/` module: `mod`, `general`, `appearance`, `repositories`,
   `git_client`, `about`, `color_picker`.
2. Add `SettingsPage` enum: `General, Appearance, Repositories, GitClient, About`.
3. Add `settings_page` field + `Message::SelectSettingsPage(SettingsPage)`.
4. Navigation: button-based sidebar (window) / tab row (popup), active page highlighted
   (suggested vs standard button). `nav_bar` in libcosmic is the applet popup bar, not a
   settings nav, so a custom button rail is used.
5. Page mapping:
   - General: HUD position grid.
   - Appearance: color-text toggle, bubble-bg toggle, background color (picker), shared color picker.
   - Repositories: repo list + activity graph.
   - GitClient: detected clients + custom command + test launch.
   - About: subtitle + version.
6. Error banner (global) + "Stop GitHUD" footer remain persistent across pages.
7. Pure refactor: zero behavior change; existing tests stay green.

## Non-Goals
- New controls (Track E adds TTL + presets + opacity).
