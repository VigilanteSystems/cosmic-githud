# Specification: Color Picker Modal Polish

## Context
The color picker currently renders inside a popover anchored below the trigger.
User wants a true centered modal in the settings panel, plus layout cleanup.

## Requirements
1. Picker panel always centered in the settings panel (both axes), overlaid on content.
2. Remove the "Rainbow strip" label; keep the gradient hue slider.
3. Double the palette swatch dot size (12 → 24).
4. Remove the "Palette" label above the grid.
5. Hex text field width halved (240 → 120) — 7 chars suffice.
6. Center Cancel/Save buttons at the bottom of the modal.

## Technical approach
- Replace the popover trigger wrapper with an iced `Stack` overlay in
  `view_settings_window`: base content + centered picker container.
- `settings/picker.rs`: drop label texts, bump dot size, shrink hex input,
  wrap the action row in a Fill container aligned to center.

## Non-Goals
- Any change to HSV math or color write-back.
