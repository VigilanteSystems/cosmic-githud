# Bubble age fade

Author: conductor
Date: 2026-11-16
Status: draft, awaiting review

## Problem

HUD bubbles do not show age. The code computes a stepped opacity and then ignores it. The only age cue is the small "time ago" label, which requires focus. A glance should show which bubbles are fresh.

## Behavior

Each visible bubble has one age factor in the closed range from a floor to 1.

- Age under 10 seconds: factor 1. The commit just happened.
- From 10 seconds to the fade horizon: smoothstep from 1 down to 0.32.
- At and past the horizon: factor stays 0.32 until the existing TTL hides the row.
- No recorded activity: factor 1, same as today, so a repo with no timestamp does not look dead.

Fade horizon:

- If the repo TTL is unset ("always show"), the horizon is 30 minutes.
- If a TTL is set, the horizon is that TTL, but not shorter than 60 seconds and not longer than 30 minutes. A short lifetime still ends dim. A long lifetime does not keep fading for days.

The factor multiplies the bubble backdrop alpha and the ink alpha of the hash, agent, subject, recency, and status dot. The time string stays. Per-repo tint and the user's opacity still apply first. Age only scales the result.

Dirty state does not pin a bubble at full strength. Age is the freshness signal. The existing dirty breathing, if any, must not override this fade. Today the dirty flag only swaps the dot glyph. Keep that.

Rows still disappear by the existing TTL rule. Fade does not replace TTL.

## Invariants

- Order of bubbles and their text content stay.
- Fresh bubbles stay easy to read. Old bubbles stay visible until TTL.
- No new settings control and no config migration.
- The one-second tick is enough. Do not raise the tick rate.

## Non-goals

- Hiding the recency string.
- Animating position or size with age, beyond the existing fresh padding.
- A per-repo fade curve in the settings window.

## Alternatives

- Keep the old steps (1, 0.85, 0.65, 0.40, 0.25). Rejected. Steps are hard to compare at a glance, and they are not drawn today.
- Fade opacity to 0 before TTL. Rejected. The row would vanish twice, and a zero-alpha bubble still occupies the column.
- Encode freshness only by color. Rejected. Repos already have user colors.

## Acceptance

- A bubble a few seconds old is clearly stronger than one many minutes old, with no need to read the label.
- Two bubbles of different ages are ordered correctly by strength.
- Tests cover the fresh plateau, a midpoint below 1 and above the floor, the floor at the horizon, the TTL clamp, and the unknown-timestamp case.
- Existing backdrop resolution tests still pass.
