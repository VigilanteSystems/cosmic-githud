# Specification: Lifetime + Position Alignment

## Context
Cards on the Settings tab are centered. Two residual issues:
1. Lifetime presets appear left-aligned because the preset row sits inside a
   column whose width is set by the wider spin row; column default alignment
   is start.
2. Position buttons are fixed 100px but their labels are left-aligned inside.

Also swap order so it is: card title, custom time entry, presets.

## Requirements
1. Lifetime card order: title → H/M/S spin row → preset chips.
2. Center both rows inside the control column.
3. Position buttons: keep 100px width; center the label text inside.

## Research
- iced `Text` supports `.width(Length::Fill)` + `.center()`.
- `Column::align_x(Alignment::Center)` centers children narrower than it.
