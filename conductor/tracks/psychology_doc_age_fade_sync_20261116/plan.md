# Plan: Align psychology/UX doc with age-fade behavior

## Target scope

- `docs/psychology_and_calm_ux.md`

## Phases

### Phase 1 — Update
- [ ] Task: Revise sections describing persistence/decay/resting opacity and quiet retirement to match `bubble_age_opacity` (10s fresh, smoothstep, 0.32 floor, horizon 30m or TTL clamp) and backdrop+ink fade. <!-- skills: tech-copywriter -->

### Phase 2 — Verification
- [ ] Task: Cross-check against `src/ui/hud_view.rs`, README, ARCHITECTURE for consistency. <!-- skills: code-review-and-quality -->
- [ ] Task: Conductor - User Manual Verification (doc accuracy review).

## Verification

Doc review; no code changes required.
