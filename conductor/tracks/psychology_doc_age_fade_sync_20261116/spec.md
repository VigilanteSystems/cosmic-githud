# Spec: Align psychology/UX doc with age-fade behavior

## Problem

`docs/psychology_and_calm_ux.md` still describes the old opacity behavior (e.g. decay to 0.25 resting baseline, 8s persistence/10s decay steps in sections 4/5/7) while implementation now uses `bubble_age_opacity`: full for 10s, smoothstep to floor `0.32` by horizon (repo TTL clamped 60s..30m, default 30m), applied to backdrop and ink.

## Goals

- Update the document so its described timings/opacities match current implementation and README/ARCHITECTURE.
- Preserve the document's intent (calm computing rationale) while correcting facts.

## Non-goals

- Changing runtime behavior.
- Large rewrites unrelated to age fade/resting opacity.

## Acceptance

- No references claiming 0.25 resting/step-decay remain where they describe current HUD behavior.
- Text reflects 10s fresh, smooth fade to ~32% floor, TTL-aware horizon, backdrop+text dim together.
