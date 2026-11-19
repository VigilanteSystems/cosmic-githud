# Specification: Bubble Size Scaling + Age Shrink

## Context

GitHUD bubbles have a fixed geometry. Users on compact or large displays cannot
adjust readability, and age is communicated only through opacity.

## Functional Requirements

1. Config gains `bubble_size: BubbleSize` (`Small`/`Medium`/`Large`, default `Medium`)
   and `bubble_age_shrink: bool` (default `true`), both `#[serde(default)]`.
2. `Small = 0.80x`, `Medium = 1.00x`, `Large = 1.25x` geometry multiplier.
3. Multiplier applies to text, padding, radius, spacing, and layer-shell surface size.
4. When shrink enabled: `1.00x -> 0.80x` smoothstep on the same horizon as the
   age opacity curve. Combined with the user preset.
5. Settings: S/M/L buttons and a shrink checkbox in the `GitHUD Position` card,
   below the position grid.
6. Single write path: Message -> update -> `save_config`.

## Non-Goals

- Per-repo size, slider, XL preset, or animation beyond smoothstep.
- Changing the opacity fade curve.

## Invariants

- Card order unchanged.
- Click-through unchanged.
- Shrink disabled preserves prior geometry.
- Legacy config without new fields still deserializes.