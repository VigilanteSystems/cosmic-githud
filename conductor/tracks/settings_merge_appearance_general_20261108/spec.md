# Specification: Merge Appearance into General

## Context
The General tab has room; the Appearance tab duplicates a small amount of content.
User wants all appearance controls on the General tab.

## Requirements
1. General page renders: HUD position, HUD appearance & colors, backdrop &
   transparency, repository display lifetime (single scroll).
2. Remove the Appearance entry from the nav rail (SettingsPage enum/ALL/router).
3. Keep `appearance.rs` as a content module (not a nav page).
4. Remove the inline picker rendering from appearance (picker is now a centered modal).

## Non-Goals
- Changing any control behavior.
