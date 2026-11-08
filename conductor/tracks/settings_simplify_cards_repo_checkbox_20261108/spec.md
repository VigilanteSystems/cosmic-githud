# Specification: Simplify Settings Cards + Repo Checkbox Position

## Requirements
1. Settings tab: remove the "HUD Appearance & Colors" and "Backdrop &
   Transparency" cards entirely (all switches/controls in them).
   Remaining: HUD Screen Position + Repository Display Lifetime.
2. Repositories tab: move the activate (HUD) checkbox to the far right of the
   row: color swatch, backdrop swatch, remove, checkbox.
3. Backdrops keep working after the global switch is removed:
   - Remove the `hud_bubble_bg` render gate; bubbles always draw the resolved
     backdrop (per-repo tint/opacity, global fallback).
4. Remove obsolete appearance-only messages and their update arms.

## Compatibility
- Config fields remain (hud_bubble_bg, color_commit_text, hud_bg_color,
  hud_bg_opacity) so existing files load unchanged; they are simply no longer
  edited from Settings.
