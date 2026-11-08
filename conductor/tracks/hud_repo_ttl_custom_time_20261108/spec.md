# Specification: HUD Repo TTL Timing + Custom Time Entry

## Context
- Existing: `hud_repo_ttl_secs: Option<u64>` (None = always show), preset chips Off/1h/6h/12h/24h/48h/7d, `should_show_repo` hides when `elapsed >= ttl`. Activity in unix seconds, seeded from head commit, 1s Tick drives view rebuild.
- Track `repo_hud_ttl_20261108` delivered the core; this track verifies timing and adds custom entry.

## Requirements
1. Verify boundary semantics: show while `elapsed < ttl`, hide at `elapsed >= ttl`; row drops on next Tick after crossing; no stuck rows. Keep as-is if correct; add tests.
2. Custom time entry on General page: `spin_button` for hours (0..=999), minutes (0..=59), seconds (0..=59), step 1.
3. Derived display: `split_ttl(secs: Option<u64>) -> (u64,u64,u64)` in model.rs + tests.
4. Messages `SetTtlHours/Minutes/Seconds(u64)` recompute total from current config components; total 0 → `None` (Off).
5. Preset click updates `hud_repo_ttl_secs` (spin fields derive); spin edit keeps presets working (highlight matches value).
6. Single save path: `save_config` after each change.

## Non-goals
- Free-typed text input (native spin button is the COSMIC number field).
- Per-repo TTL.
