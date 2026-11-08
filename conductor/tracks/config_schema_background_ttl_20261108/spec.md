# Specification: Config Schema Extension (Background Opacity + Repo TTL)

## Context
The HUD currently supports a boolean bubble backdrop (`hud_bubble_bg`) and a single
8-digit hex color (`hud_bg_color`) where alpha is embedded. Two new capabilities require
schema changes: a settable background opacity independent of tint, and a global
repo-display time-to-live (TTL) for HUD rows.

## Decisions (locked)
- Global TTL only (no per-repo override).
- Background presets are UI shortcuts that write color + opacity; no persisted preset-name field.
- Glassmorphism simulated via translucent tint + hairline border + radius (no real backdrop blur in libcosmic).
- `hud_bg_color` standardized to 6-digit RGB; alpha moves to `hud_bg_opacity`.
  Legacy 8-digit values still parse (alpha extracted, ignored in favor of `hud_bg_opacity` when set).

## Functional Requirements
1. Add `hud_bg_opacity: Option<f32>` to `GitHudConfig` (`#[serde(default)]`, None = derive default 0.85).
2. Add `hud_repo_ttl_secs: Option<u64>` to `GitHudConfig` (`#[serde(default)]`, None = always show).
3. Define `HudBgPreset { name, rgb, default_opacity }` and `HUD_BG_PRESETS` const:
   - 5 legacy: Dark Glass `#14141e`/0.72, Slate `#1e293b`/0.85, Pitch Black `#050505`/0.94,
     Midnight `#0f172a`/0.94, Charcoal `#262626`/0.90.
   - 3 glass: Glass Dark `#14141e`/0.72, Glass Teal `#0f2a2a`/0.68, Glass Slate `#1e293b`/0.70.
4. Drop `Eq` derive from `GitHudConfig` (f32 not Eq). `WatchedRepo` keeps `Eq`.

## Non-Goals
- Per-repo TTL override.
- Real backdrop blur.
- Persisting preset name.
