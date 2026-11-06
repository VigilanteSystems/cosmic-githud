# Specification: Desktop Integration and Packaging (Task 6)

## Overview
Package `cosmic-applet-git-hud` into a fully integrated COSMIC applet and desktop utility. Provide desktop entries, applet metadata, icons, installation scripts/Justfile, and comprehensive test suite validation.

## Functional Requirements
1. **Desktop Entry & COSMIC Metadata**:
   - Provide `resources/com.system76.CosmicAppletGitHud.desktop`.
   - Provide `resources/com.system76.CosmicAppletGitHud.metainfo.xml` (or applet schema).
   - Provide SVG icon suitable for the COSMIC panel.
2. **Installation Automation (`Justfile` / `Makefile`)**:
   - Add build, check, test, and install targets.
   - Install binary to `~/.local/bin` or system path.
   - Install desktop file to `~/.local/share/applications` and icons to `~/.local/share/icons/hicolor/scalable/apps/`.
3. **End-to-End Validation & Verification**:
   - Automated test suite validating parser, watcher, config, and layout pipelines.
   - Ensure `cargo clippy --all-targets -- -D warnings` passes cleanly.
   - Ensure zero idle CPU usage on running applet.

## Acceptance Criteria
- Applet can be installed and discovered by COSMIC desktop environment.
- Icon displays correctly in COSMIC panel.
- All integration and unit tests pass with zero warnings.

## Out of Scope
- Distribution to third-party apt repositories or Flathub (can be addressed in future maintenance).
