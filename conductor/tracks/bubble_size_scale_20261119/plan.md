# Plan: Bubble Size Scaling + Age Shrink

## Target scope

Modify:
- `src/model.rs`
- `src/config.rs`
- `src/ui/hud_view.rs`
- `src/ui/mod.rs`
- `src/ui/settings/general.rs`
- `README.md`, `ARCHITECTURE.md`, `docs/psychology_and_calm_ux.md`
- `Cargo.toml`, `resources/de.vigilantesystems.cosmic-githud.metainfo.xml`

## Phases

### Phase 1 — Config + pure functions
- [x] Task: Add `BubbleSize`, config fields, `Default` override, `bubble_age_scale`, `hud_surface_size`, `scaled*`. <!-- skills: rust-engineer, test-driven-development -->

### Phase 2 — Render
- [x] Task: Apply combined scale in `view_hud`; scale surface dims; recreate surface on size change. <!-- skills: rust-engineer -->

### Phase 3 — Settings
- [x] Task: S/M/L buttons + shrink checkbox in Position card. <!-- skills: frontend-ui-engineering -->

### Phase 4 — Docs + release
- [x] Task: Update docs, bump to 0.1.7, metainfo, tag. <!-- skills: tech-copywriter -->

## Verification

`cargo fmt`, `cargo test`, `cargo clippy --all-targets -- -D warnings`.