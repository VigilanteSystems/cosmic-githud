# Plan: Cosmic GitHUD v0.1.8 Features & Enhancements

## Target Scope & File Boundaries
Modify:
- `Cargo.toml`
- `src/model.rs`
- `src/config.rs`
- `src/ui/mod.rs`
- `src/ui/hud_view.rs`
- `src/ui/settings/general.rs`
- `resources/com.system76.CosmicAppletGitHud.desktop`
- `resources/com.system76.CosmicAppletGitHud.metainfo.xml`
- `scripts/install.sh`
- `conductor/tracks.md`

## Phases

### Phase 1 — Config & Model (`hud_show_repo_name`, Minute TTL Presets)
- [x] Task: Add `hud_show_repo_name` to `GitHudConfig` with `#[serde(default)]`, update tests in `src/config.rs`. <!-- skills: rust-engineer, test-driven-development -->
- [x] Task: Add `5min`, `15min`, `30min` presets to `TTL_PRESETS` in `src/ui/settings/general.rs` and update preset unit tests. <!-- skills: rust-engineer, test-driven-development -->

### Phase 2 — Auto-startup Logic & Settings Control
- [x] Task: Add autostart detection and toggle helper (inspect/write `~/.config/autostart/cosmic-applet-git-hud.desktop`). <!-- skills: rust-engineer -->
- [x] Task: Add `ToggleAutostart` message in `src/ui/mod.rs` and autostart toggle button in `src/ui/settings/general.rs`. <!-- skills: frontend-ui-engineering -->

### Phase 3 — HUD Bubble Content Toggle (Repo Name vs Commit Summary)
- [x] Task: Add `SetHudShowRepoName(bool)` message and checkbox/button in Bubble Size settings card. <!-- skills: frontend-ui-engineering -->
- [x] Task: Update `view_hud` in `src/ui/hud_view.rs` to render repo name when `hud_show_repo_name` is true. <!-- skills: frontend-ui-engineering -->

### Phase 4 — Desktop Branding & Version Bump
- [x] Task: Update app name to "Cosmic GitHUD" in desktop entry, metainfo, and installer. <!-- skills: tech-copywriter -->
- [x] Task: Bump version to `0.1.8` in `Cargo.toml`, add release entry in metainfo. <!-- skills: release-management -->

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
