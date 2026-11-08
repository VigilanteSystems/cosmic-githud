# Specification: HUD Background Render Engine

## Context
Backdrop rendering is a single `Background::Color` with embedded alpha and radius 6.
Needs: independent opacity, glassmorphism-style presentation, and preset-driven color+opacity.

## Functional Requirements
1. `resolve_hud_background(cfg) -> (Color, f32)`:
   - RGB from `hud_bg_color` (6-digit) else default `#14141e`.
   - alpha = `hud_bg_opacity` else (8-digit hex alpha if present) else 0.85; clamp 0..=1.
2. Render: `Background::Color(rgba)` + hairline border (white, 8% alpha, width 1.0) + radius 8.
3. Keep master toggle `hud_bubble_bg`.

## Non-Goals
- Real backdrop blur (unavailable in libcosmic layer-shell).
