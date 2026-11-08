# Specification: Settings Nav + Per-Repo Backdrop

## Requirements
1. Rename the "General" tab (visible title) to "Settings".
2. Nav order: Repositories first, Settings second, About last. Stop GitHUD stays at the rail bottom.
3. Window title "GitHUD Preferences" → "GitHUD".
4. Repositories rows: replace the HUD toggler with a compact checkbox.
5. Per-repo HUD backdrop tint and opacity, using the same color picker as the
   global backdrop:
   - `WatchedRepo.bg_color: Option<String>` (None falls back to global).
   - `WatchedRepo.bg_opacity: Option<f32>` (None falls back to global).
   - Picker target `ColorTarget::RepoBg(usize)`.
   - Opacity slider shown inside the picker modal for backdrop targets
     (global HudBg and repo RepoBg), writing the matching opacity.
   - HUD resolves per-repo tint/alpha; global values remain the fallback.

## Compatibility
- New fields use `#[serde(default)]`; existing configs load unchanged.
