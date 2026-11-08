# Specification: Native COSMIC Settings Look

## Research (context7 + libcosmic source @ 7cd76ae)

| Widget | API | Notes |
|---|---|---|
| Nav rail | `nav_bar::nav_bar(&model, on_activate: fn(Entity)->Message)` | Converts into a themed Container (height Fill, scrollable, `SegmentedButton::NavBar` style). Model = `segmented_button::SingleSelectModel`. |
| Nav model | `model.insert().text("X").icon(icon).data::<T>(d).activate()` | `model.activate(id)`, `model.data::<T>(id)` retrieve page. |
| Grouped rows | `settings::section().title().add(settings::item(label, control))` | Native grouping; `settings::item::builder().description(...)` adds sub-text. |
| System color picker | `cosmic::widget::color_picker::Model::new(hex_label, rgb_label, fallback, initial)` | `picker_button(f)`, `builder(on_update).save_label().cancel_label().reset_label().build(recent, copy, copied)`, `update(ColorPickerUpdate)->Task<M>`, `get_is_active()`, `get_applied_color()`. Panel: Hex/RGB segmented control, gradient canvas, hue slider, hex input + copy, recent colors, reset + save/cancel buttons. |
| Number field | `spin_button(label, value, step, min, max, on_press)` | Native +/- stepper (no a11y feature in our build). |

## Requirements
1. Two-pane: left `nav_bar` rail (icon + text), right scrollable pane with grouped `settings::section` rows.
2. Replace custom color picker (hue slider + 64 swatches + hex input) with the system `color_picker` widget for both HUD backdrop tint and repo colors.
3. Typography via `settings::section().title()` / `settings::item` labels (COSMIC system font, native sizes).
4. Error banner + Stop GitHUD footer inside the content pane.
5. Remove obsolete color state (`color_hue`, `color_hex_input`) and messages (`SetColorHue`, `SetColorHexInput`, `SelectColorSwatch`, `ResetTargetColor`).

## Non-goals
- Alpha channel in color picker (backdrop opacity stays a separate slider).
- Per-repo TTL (Track 2 adds custom time entry only).
