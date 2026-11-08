# Specification: Per-Repo Backdrop Visibility

## Problem
Per-repo backdrop colors are persisted (`bg_color`) and the HUD resolves them,
but when `bg_opacity` is unset the alpha falls back to the **global** opacity.
With a low global opacity (e.g. 18%), the selected per-repo tint is nearly
invisible, so bubbles appear to keep the default background.

## Fix
- If a repo defines its own `bg_color`, default its alpha to fully opaque
  (`1.0`) instead of the global opacity.
- A repo's own `bg_opacity` always wins.
- Repos without `bg_color` keep using the global tint and global opacity.
- Global opacity still applies to bubbles that only inherit the global tint.

## Tests
- repo tint overrides global tint, defaults to 1.0 alpha.
- repo without tint uses global tint + global alpha.
- repo opacity overrides while keeping global tint.
