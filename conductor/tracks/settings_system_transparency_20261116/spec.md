# Settings window and system transparency

Author: conductor
Date: 2026-11-16
Status: draft, awaiting review

## Problem

The settings window glitches when COSMIC window-background transparency is active. The app must follow that system setting. It must not disable it and must not paint a fake opaque window to hide it.

## Background

`open_settings_window` uses `iced::window::open` with client-side decorations off, blur off, and transparency off. That window is not in libcosmic `surface_views`, so theme changes never enable blur or sync corner radii for it.

While the theme is frosted, the application style clears to a transparent color and `Container::WindowBackground` uses the theme's translucent background. A non-transparent, non-blurred xdg window filled with a transparent buffer composites incorrectly (seams, flicker, holes). That matches the reported glitches.

The header bar is already the COSMIC header with a transparent header class, inside one `WindowBackground` root. That structure is the right client layout. The bug is the window surface, not the card column.

## Architecture

Open the settings window through libcosmic `app_window` so the surface is tracked.

- Window flag `transparent` is true, so a translucent theme background can composite.
- Live blur stays `None`, so libcosmic enables blur only when `frosted_windows` is on and disables it when the theme is solid.
- Corner radius stays automatic.
- Client layout stays: header bar, then the scrollable card column, on `WindowBackground`.
- The color picker overlay gets a theme dialog scrim so the modal reads as a solid dialog on a translucent window instead of a hole.

Closing the window still only closes settings. The daemon and HUD stay up.

## Invariants

- One settings window. A second open request focuses the existing one.
- Card order unchanged: About, GitHUD Position, Repository Display Lifetime, Watched Repositories, Version.
- Minimum card width stays 454px.
- No nav rail, no in-window quit button.
- System transparency remains a desktop setting. This app only consumes it.

## Non-goals

- A custom blur implementation.
- Forcing opaque cards to cancel the theme.
- HUD surface work (other track).

## Alternatives

- Set `transparent: true` and `blur: true` on the raw `window::open` call and stop. Rejected. Theme toggles would not update a window outside `surface_views`.
- Drop `WindowBackground` and draw nothing. Rejected. The window would be an empty blur with unreadable cards.
- Hard-code an opaque background. Rejected. That disables the system setting inside this app.

## Acceptance

- Transparency on: settings shows the COSMIC frosted window background, header and cards readable, no flicker or torn corners during scroll and resize.
- Transparency off: settings is a normal solid window.
- Color picker still centers, saves, and cancels, and remains readable on the frosted window.
- HUD behavior is untouched by this track.
