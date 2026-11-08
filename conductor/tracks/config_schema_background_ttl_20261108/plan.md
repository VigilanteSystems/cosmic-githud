# Implementation Plan: Config Schema Extension

## Phase 1: Model & Serialization
- [x] Task: Extend `GitHudConfig` with `hud_bg_opacity` and `hud_repo_ttl_secs` <!-- skills: rust-engineer, api-and-interface-design, test-driven-development -->
    - [x] Add fields with `#[serde(default)]`
    - [x] Remove `Eq` derive (f32 not Eq)
    - [x] Update roundtrip/legacy tests
- [x] Task: Define `HudBgPreset` + `HUD_BG_PRESETS` const <!-- skills: rust-engineer, test-driven-development -->
    - [x] 5 legacy + 3 glass presets
    - [x] Preset table integrity test (valid RGB hex)
- [x] Task: Verify `cargo test` green
