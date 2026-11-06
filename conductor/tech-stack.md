# Technology Stack: cosmic-applet-git-hud

## Programming Language & Edition
- **Rust**: 2021 Edition (stable, `#![forbid(unsafe_code)]` enforced).

## Core Frameworks & Libraries
- **GUI Framework**: `libcosmic` (git: `https://github.com/pop-os/libcosmic.git`, features: `["applet", "tokio", "wayland"]`).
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
- **Single Process Binary**: Operates both as COSMIC panel applet icon and desktop HUD surface.
- **3-Window Routing Pattern**: `cosmic::Application::view` routes across `main_window_id`, `popup_id`, and `hud_surface_id`.
- **Wayland Protocol**: `wlr-layer-shell` via `cosmic-client-toolkit` (`Layer::Bottom`, `KeyboardInteractivity::None`, empty pointer input region).
