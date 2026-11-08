# Specification: Repo HUD Display TTL

## Context
Repo rows on the desktop HUD currently render forever once a repo is marked `show_on_hud`.
Users want a global setting (e.g. 24h) so a repo line hides once its last-activity age
reaches the threshold.

## Functional Requirements
1. `should_show_repo(last_active_unix: Option<i64>, now_unix: i64, ttl: Option<u64>) -> bool`:
   - ttl None -> true; activity None -> true; else `elapsed < ttl`.
2. Migrate `last_activity` from `HashMap<PathBuf, Instant>` to `HashMap<PathBuf, i64>` (unix seconds).
   - Correct across restarts; avoids `Instant::checked_sub` monotonic underflow on fresh boot.
3. Seed `last_activity` from head commit `timestamp` on initial `RepoUpdated` (only when `timestamp > 0`).
4. Filter rows in `view_hud`: skip repo when `!should_show_repo(...)`.
5. Repaint: existing 1s `Tick` subscription rebuilds HUD view; elapsed crosses boundary -> row drops.
   No explicit request_redraw needed.
6. Add `unix_now()` helper in `model.rs` to DRY wall-clock retrieval.

## Non-Goals
- Per-repo TTL.
- Persisting activity across sessions (commit timestamp serves as persisted seed).
