# Technology Stack: cosmic-applet-git-hud

## Programming Language & Edition
- **Rust**: 2021 Edition (stable, `#![forbid(unsafe_code)]` enforced).

## Core Frameworks & Libraries
- **GUI Framework**: `libcosmic` (git: `https://github.com/pop-os/libcosmic.git`, features: `["multi-window", "tokio", "wayland"]`). Desktop application (`cosmic::app::run`), not a panel applet.
  - Wraps `iced` GUI runtime and Wayland layer-shell protocol bindings.
  - Zero idle CPU via `cosmic::iced::widget::canvas::Cache`.
- **Git Backend**: `gix` (version `0.66`, features: `["max-performance-safe", "revision"]`).
  - History walk, object parsing, commit trailer extraction (`Co-authored-by:`, `Agent:`), dirty index detection.
- **Filesystem Monitoring**: `notify` (version `6.1` / inotify).
  - Watches `.git/refs/`, `.git/HEAD`, `.git/index`, `.git/worktrees/`.
  - Non-polling, pure event-driven wakeup.
- **Async Runtime**: `tokio` (version `1`, features: `["sync", "time", "rt-multi-thread"]`).
  - Communicates filesystem events to UI via `tokio::sync::mpsc`.
- **Serialization**: `serde` (version `1.0`, features: `["derive"]`) + `cosmic-config`.

## System Architecture
- **Single Process Binary**: Background COSMIC application with a layer-shell HUD, an SNI tray icon, and an on-demand settings window.
- **Window Routing**: `view_window` routes the HUD surface and the settings window. `view` is empty because the daemon starts with `no_main_window`.
- **Wayland Protocol**: `wlr-layer-shell` via `cosmic-client-toolkit` (`Layer::Bottom`, `KeyboardInteractivity::None`, empty pointer input region).
