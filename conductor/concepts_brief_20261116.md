# Concepts brief — window transparency and bubble age

Date: 2026-11-16
Status: awaiting review. No application code until approval.

## Hypothesis

COSMIC now honors window-background transparency (`theme.transparent` plus compositor blur). GitHUD was built when that setting did not show. Two surfaces mis-handle it, and bubble age is computed but never drawn.

The HUD is a 420 by 220 layer-shell surface (`src/ui/mod.rs`, `create_hud_surface_task`). libcosmic blurs layer surfaces when `frosted_system_interface` is on and `LiveSettings.blur` is unset (`Auto::System` is on by default). The blur region is the whole surface, so a frosted rectangle appears behind the bubbles. The bubbles themselves already paint their own backdrops.

The settings window is opened with `iced::window::open` (`transparent: false`, `blur: false`) and is not registered in libcosmic `surface_views`. When the theme is frosted, `Application::style` clears the app to a transparent color. The settings buffer is transparent while the xdg window is neither transparent nor blur-tracked, which glitches. The correct adaptation is to let libcosmic own that window so blur and corner radius follow the system theme. Do not force the window opaque, and do not turn the desktop setting off.

`calculate_bubble_metrics` returns an age opacity. `view_hud` discards it (`_opacity`). Freshness is only a padding tweak plus the time string.

## Goals

- HUD surface stays fully clear except for the bubbles. No frosted rectangle.
- Settings window follows system window transparency: blur and translucent window background when the desktop asks for them, solid when it does not.
- Bubble strength falls smoothly with age so freshness is visible without reading the timestamp.
- Click-through, tray, TTL hide, per-repo colors, and `#![forbid(unsafe_code)]` stay.

## Non-goals

- Disabling COSMIC window transparency.
- Removing bubble backdrops or the time label.
- Deleting the unused graph canvas in this change.
- Changing config schema.

## Risks

- `blur: Some(false)` on the HUD must stick across theme updates. libcosmic re-enables blur unless the override stays `Some(false)`.
- Settings must move to `app_window` or theme changes will not update blur and corners.
- Age fade multiplies backdrop alpha. A user-chosen opaque repo tint still dims with age. That is the point of the fade.
- The one-second `Tick` already redraws the app. Smoother fade does not need a faster tick.

## Tracks

1. `hud_clear_surface_20261116` — HUD layer is not a frosted window.
2. `settings_system_transparency_20261116` — settings window joins the COSMIC surface list.
3. `bubble_age_fade_20261116` — continuous age opacity on each bubble.
