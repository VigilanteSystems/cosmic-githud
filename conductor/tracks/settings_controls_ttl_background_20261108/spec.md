# Specification: Settings Controls (TTL + Background)

## Context
Track D delivered navigation/pages. Track E wires the actual controls for repo TTL and
background presets/opacity.

## Functional Requirements
1. General page: repo TTL selector (Off / 1h / 6h / 12h / 24h / 48h / 7d) -> `SetRepoTtl(Option<u64>)`.
   `hud_repo_ttl_secs = Some(secs)` or `None` (Off).
2. Appearance page: background preset chip grid from `HUD_BG_PRESETS` -> `SelectHudBgPreset(rgb, opacity)`
   writes `hud_bg_color` + `hud_bg_opacity`; selected highlight derived by matching color.
3. Appearance page: opacity slider 0.0..=1.0 -> `SetHudBgOpacity(f32)`.
4. Live HUD preview widget reflecting current bubble backdrop.
5. Single write path: control -> Message -> update -> `save_config`.

## Non-Goals
- Per-repo TTL. Custom TTL numeric entry (presets cover common values).
