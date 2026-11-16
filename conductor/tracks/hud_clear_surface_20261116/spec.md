# HUD clear surface

Author: conductor
Date: 2026-11-16
Status: draft, awaiting review

## Problem

With COSMIC window-background transparency working, the GitHUD overlay shows a transparent blurred rectangle around the git bubbles. The rectangle is the layer-shell surface, not a bubble. The overlay must stay click-through and visually empty outside the bubbles.

## Background

`create_hud_surface_task` builds a top-layer surface, namespace `git-hud`, keyboard interactivity none, empty input zone, fixed size about 420 by 220. Live settings only zero the corner radius. Blur is left unset.

libcosmic treats an unset blur flag as "follow the theme". Layer surfaces follow `frosted_system_interface` (`Auto::System`). When that is on, the compositor blurs the entire surface. The iced application clear color is already transparent while the theme is frosted, so the visible rectangle is the blur, not a painted fill.

Bubble backdrops are separate and must remain.

## Architecture

The HUD surface opts out of compositor blur for its own layer only. Settings windows keep the system blur policy. Theme updates must keep the HUD opt-out, because libcosmic reapplies blur when the theme changes.

The HUD root container stays transparent. No window-background class on that surface. Surface anchors, margins, and the empty input zone stay as they are.

## Invariants

- Clicks pass through the HUD, including the area that used to look frosted.
- Each visible repo still draws its own backdrop from the existing tint and opacity rules.
- System window transparency for normal windows is unchanged by this track.
- No new config keys.

## Non-goals

- Changing bubble age appearance (separate track).
- Resizing the surface to content bounds. A clear surface of the current size is enough.
- Disabling `Auto::Window` blur.

## Alternatives

- Remove `Auto::System` from the whole app. Rejected as broader than the one surface that is wrong. A per-surface blur override is the libcosmic hook for this.
- Paint an opaque HUD plate. Rejected. That is the rectangle the user does not want.
- Turn off desktop transparency. Rejected by the user.

## Acceptance

- With COSMIC window transparency on, the desktop behind the HUD is the real desktop. No frosted slab.
- Bubbles, position anchors, and click-through still work.
- Toggling the desktop transparency setting does not bring the slab back.
