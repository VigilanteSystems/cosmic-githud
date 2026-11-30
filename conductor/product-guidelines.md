# Product Guidelines: cosmic-applet-git-hud

## UX & Visual Design Principles
1. **Ambient & Unobtrusive**: The desktop HUD must feel part of the desktop wallpaper. Never steal focus, never block pointer events (`wl_subsurface` / empty input region), and dim opacity gracefully when idle.
2. **Instant Feedback, Zero Lag**: UI reactions to file modifications in watched repositories must occur within sub-100ms through `notify` without blocking UI thread.
3. **COSMIC Design Cohesion**: Strictly follow libcosmic theme variables, typography, corner radii, and color palettes so the application matches the rest of the COSMIC desktop suite.
4. **Information Density**: Prioritize readability over decorative clutter. Commits, branch tags, and swimlane curves should be clean and crisp at both high-DPI scaling and compact HUD sizing.

## Operational Directives
- **Zero Idle CPU**: No tick loops, no background polling. Background threads sleep until notified by inotify/kernel events.
- **Pure Rust Safe Code**: Strictly enforce `#![forbid(unsafe_code)]` across all modules.
- **Fail Gracefully**: If a watched repo is deleted or inaccessible, handle errors without crashing the application.
