# Calm UX rationale

This document explains the UX intent behind GitHUD's HUD. Current behavior is defined by the implementation in `src/ui/hud_view.rs` and `src/ui/settings/`.

## Peripheral awareness

GitHUD is designed to stay in the periphery: visible at a glance, but not demanding attention. It avoids focus-stealing, modal interruption, and interaction requirements on the HUD itself.

## Glanceable information

Each visible repository entry prioritizes fast recognition:

- a status dot for quick state/recency cues
- a short commit hash and compact actor badge
- a brief commit summary
- relative age

The goal is to answer “is something happening, and what changed recently?” without exposing a full Git interface on the desktop.

## Age and retirement

Activity should feel present when fresh and quiet when stale:

- recent changes appear at full strength during fresh activity (initial 10 seconds)
- older entries fade smoothly via a smoothstep transition toward a calm resting floor (0.32 opacity) over a 30-minute horizon (or custom TTL)
- when shrink is enabled, older entries also scale down toward 0.80x on the same curve
- when a display lifetime (TTL) is configured, inactive entries retire completely after that period

This keeps the HUD informative while limiting long-lived visual clutter.

## Color and backdrop

Repository color and backdrop settings let users adapt contrast to their wallpaper and preferences. Backdrops remain translucent so the HUD integrates with the desktop rather than reading as a separate opaque window. Layer-shell limitations mean translucency is achieved through tint and borders rather than true backdrop blur.

## Monitor, don’t manage

GitHUD is a read-only ambient monitor. The HUD is click-through, and repository management/actions live in the tray and settings window. Detailed Git workflows remain in dedicated tools.
