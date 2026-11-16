# Plan: bubble age fade

## Target scope

Modify:

- `src/ui/hud_view.rs`
- `README.md` and `ARCHITECTURE.md` only where they still describe the unused step opacity (10 seconds at full, then 0.25). One sentence each, matching this spec.

Do not change config structs.

## Contract

Replace the stepped body of `calculate_bubble_metrics` with:

```text
fn bubble_age_opacity(elapsed_secs: u64, ttl: Option<u64>) -> f32
```

- `FRESH_SECS = 10`
- `FLOOR = 0.32`
- `DEFAULT_HORIZON = 1800`
- `horizon = ttl.unwrap_or(DEFAULT_HORIZON).clamp(60, DEFAULT_HORIZON)`
- elapsed `<= 10` → `1.0`
- elapsed `>= horizon` → `FLOOR`
- else smoothstep `t = (elapsed - 10) / (horizon - 10)`, `s = t * t * (3 - 2 * t)`, result `1 + (FLOOR - 1) * s`

`calculate_bubble_metrics(last, now)` keeps its signature for the no-TTL call sites and uses `ttl = None`. Add an argument or a second function that takes `ttl` for `view_hud`, which already knows `hud_repo_ttl_secs`.

`is_fresh` stays `elapsed < 10`.

`view_hud` multiplies resolved backdrop alpha by the factor and applies the same factor to text and dot color alpha. Stop discarding the opacity.

`calculate_repo_opacity` may keep its current clamp or delegate to the new curve. Update its tests to the new curve. Do not leave tests asserting the old steps.

## Phases

### Phase 1 — Curve

- [x] Task: Write failing tests for fresh, midpoint, floor, TTL horizon clamp, and missing timestamp. Then implement `bubble_age_opacity` and point `calculate_bubble_metrics` at it. <!-- skills: test-driven-development, rust-engineer -->
    - [x] Red: tests fail on the old steps.
    - [x] Green: curve matches the tests.
- [x] Task: Conductor - User Manual Verification 'Phase 1' (Protocol in workflow.md)

### Phase 2 — Draw the factor

- [x] Task: Apply the factor in `view_hud` to backdrop alpha and ink alpha. Pass the configured TTL into the curve. <!-- skills: rust-engineer -->
- [x] Task: Update the one-sentence opacity description in `README.md` and `ARCHITECTURE.md`. <!-- skills: tech-copywriter -->
- [x] Task: Conductor - User Manual Verification 'Phase 2' (Protocol in workflow.md)

## Verification

`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt`.

Manual: two repos, one just committed and one idle. The new one reads stronger without looking at the time label.
