# Specification: Cosmic GitHUD v0.1.8 Features & Enhancements

## Context
Source: [`cosmicGitHud_ideas.md`](file:///home/vigilante/KI_PROJECTS/CosmicGitHUD/cosmicGitHud_ideas.md).
Target version: `0.1.8`.

## Functional Requirements
1. **Repository Display Lifetime (TTL) Minute Presets**:
   - Add minute block presets to `TTL_PRESETS` in `src/ui/settings/general.rs`: `5min` (300s), `15min` (900s), `30min` (1800s).
   - Retain existing `Off`, `1h`, `6h`, `12h`, `24h`, `48h`, `7d`.

2. **Auto-startup Checkbox in Settings**:
   - Provide an "Auto-start on login" toggle in the Settings UI (inside `GitHUD Position` / General settings section).
   - Check and toggle `~/.config/autostart/cosmic-applet-git-hud.desktop` (or systemd user unit when enabled).
   - Clean state reflection so toggle matches file existence/enabled state.

3. **Rename Desktop Presentation to "Cosmic GitHUD"**:
   - Rename `Name` entry in `resources/com.system76.CosmicAppletGitHud.desktop` to `Cosmic GitHUD`.
   - Update AppStream metainfo name to `Cosmic GitHUD`.
   - Update autostart desktop entry generator in `scripts/install.sh` to `Cosmic GitHUD`.
   - Binary name `cosmic-applet-git-hud` and icon IDs remain unchanged for compatibility.

4. **Bubble Card Content Toggle (Repo Name vs Commit Message)**:
   - Config field: `hud_show_repo_name: bool` (default `false` to preserve commit summary as primary default).
   - In the "Bubble Size" settings card, add a toggle/checkbox: "Show repo name" (toggles between showing the repository name and the commit summary, or showing the repository name prefix).
   - Update `src/ui/hud_view.rs` to display repository name when enabled.

## Invariants
- Zero emojis across all UI, documentation, and commits.
- Rust `#![forbid(unsafe_code)]` preserved.
- Card order in Settings window preserved: Logo -> About -> GitHUD Position -> Bubble Size -> Repository Display Lifetime -> Watched Repositories -> Version.
- Single write path: `Message -> update -> save_config`.
- Full backwards compatibility with existing RON config via `#[serde(default)]`.
