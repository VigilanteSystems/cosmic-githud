# Specification: Wayland Desktop HUD Surface (Task 5)

## Overview
Implement the transparent desktop HUD surface (`src/ui/hud_view.rs`) utilizing the Wayland `wlr-layer-shell` protocol. Renders compact git topology for watched repositories anchored to the desktop with mouse click-through and inactivity dimming.

## Functional Requirements
1. **Layer Shell Surface Creation (`src/ui/hud_view.rs`)**:
   - Request surface on `Layer::Bottom` (wallpaper tier, beneath normal application windows).
   - Set `KeyboardInteractivity::None`.
   - Set `Anchor::TOP | Anchor::RIGHT` with configurable screen margins.
2. **Transparent Background & Click-Through**:
   - Clear background with total or subtle translucency (`iced::Color::TRANSPARENT` or deep dark translucent tint).
   - Configure empty Wayland input region so pointer clicks pass through to whatever desktop/window sits behind the HUD.
3. **Multi-Repo Stacked Display**:
   - Render active watched repositories stacked vertically on the canvas.
   - Limit commits per repo to `GitHudConfig.max_commits_hud` (e.g. 8).
4. **Inactivity Dimming**:
   - Track elapsed time since last commit / file change per repo.
   - If no changes occur within 30 minutes, drop repo render opacity to 0.3.
   - Instantly restore full 1.0 opacity when a `GitChanged` event arrives.
5. **Dynamic Cache Management**:
   - UI caches update and re-render only upon receiving git backend events.

## Acceptance Criteria
- HUD surface appears on desktop anchored top-right beneath windows.
- Desktop and windows behind the HUD can be clicked through without interference.
- Opacity reduces after 30 minutes of inactivity and recovers on new git activity.
- Zero idle CPU consumption confirmed.
- `cargo check` and `cargo test` pass.

## Out of Scope
- Distribution packaging and desktop metadata files (handled in Track 5).
