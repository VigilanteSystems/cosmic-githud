# Specification: Comprehensive Documentation, Architecture Refinement, and README Overhaul

## Context
`cosmic-applet-git-hud` has evolved from an embedded single-panel applet into a decoupled ambient daemon architecture:
1. **Multi-Monitor Systray**: StatusNotifierItem (SNI) on D-Bus via `ksni`, natively displayed by `cosmic-applet-status-area` across all connected displays simultaneously without panel embedding.
2. **Transparent Layer-Shell HUD**: Wayland `wlr-layer-shell` top-level click-through overlay on the desktop.
3. **Decoupled Centered Preferences**: Standalone floating desktop window (`cosmic::iced::window::Position::Centered`) with native HeaderBar that only opens on demand (tray icon click or CLI `--settings`) and does not close or interfere with the background daemon when dismissed.
4. **Single-Instance IPC Router**: Unix domain socket (`cosmic-applet-git-hud.sock`) enforcing single instance and forwarding remote control commands (`--quit`, `--toggle-hud`, `--settings`).
5. **Systemd User Service**: Managed session lifecycle via `cosmic-applet-git-hud.service`.

All project documentation (`README.md`, `ARCHITECTURE.md`, `conductor/tracks.md`) must be fully synchronized, accurate, and comprehensive.

## Requirements
1. **`README.md` Overhaul**:
   - Clear project summary, calm computing philosophy, and architectural diagram.
   - Comprehensive multi-monitor StatusNotifierItem (SNI) explanation.
   - Transparent click-through HUD overlay capabilities (9 anchors, breathing pulse for dirty repo, calm decay).
   - CLI usage guide with full arguments reference (`--help`, `--settings`, `--toggle-hud`, `--quit`).
   - Systemd user service management instructions (`systemctl --user {status,restart,stop}`).
   - Installation methods (automated script, manual cargo build, systemd service, Flatpak).
   - Configuration specification (`ron` format, key options, and directory locations).
   - Troubleshooting section (VRAM / Wayland considerations, IPC socket recovery).
2. **`ARCHITECTURE.md` Overhaul**:
   - Update architecture diagram to reflect the decoupled daemon, D-Bus SNI, layer-shell HUD, and IPC router.
   - Clarify the libcosmic multi-window model and daemon mode (`no_main_window: true`, `is_daemon: true`).
   - Detail the file watcher pipeline (`notify` + `gix`), async IPC server, and event flow.
3. **Conductor Tracking**:
   - Update `conductor/tracks.md` with the new documentation track and link.
