# Implementation Plan: Versioning System + About Version Card

## Phase 1: Version plumbing
- [x] Task: build.rs embeds GITHUD_CODE_VERSION via git describe <!-- skills: rust-engineer -->
- [x] Task: release-plz.toml single-tag git-only config + docs/versioning.md <!-- skills: documentation-and-adrs -->
- [x] Task: AppStream metainfo + Flatpak manifest installs it (fix stale icon paths) <!-- skills: rust-engineer -->

## Phase 2: About card
- [x] Task: Version card below the main About card (version/code/flatpak) <!-- skills: frontend-ui-engineering -->
- [x] Task: Flatpak detection + metainfo version parsing with tests <!-- skills: rust-engineer, test-driven-development -->

## Phase 3: Verify
- [x] Task: cargo test + clippy -D warnings; local tag v0.1.0; visual check
