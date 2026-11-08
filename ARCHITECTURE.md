# System Architecture & Technical Specification: cosmic-applet-git-hud

## 1. System Philosophy & Objectives

`cosmic-applet-git-hud` is an event-driven Git DAG visualizer and peripheral activity monitor designed for the COSMIC Desktop environment on Wayland.

**Core Technical Tenets:**
- **Calm Computing**: Glancable, ambient peripheral awareness of background Git activity without context switching or input theft.
- **Pure Rust Stack**: Built exclusively with `libcosmic` (iced-based), `gix` (gitoxide), `notify`, `ksni`, and Wayland client protocols. No WebViews, Electron, or GTK bridges.
- **Strict Memory Safety**: Full codebase `#![forbid(unsafe_code)]`.
- **Zero Polling & Zero Idle CPU**: File watching via inotify triggers asynchronous processing pipelines. Redraws only execute on actual git repository state changes.
- **Decoupled Daemon Architecture**: Background daemon manages desktop surfaces and tray items independently of panel lifecycle.

---

## 2. Component Topology

```
+-------------------------------------------------------------------------------+
|                            cosmic-applet-git-hud                              |
|                          (Daemon Process / IPC Master)                        |
+---------------------------------------+---------------------------------------+
                                        |
       +--------------------------------+--------------------------------+
       |                                |                                |
       v                                v                                v
+--------------+               +------------------+               +--------------+
| File Watcher |               | Git DAG Pipeline |               | IPC Server   |
|   (notify)   |               |      (gix)       |               | (Unix Domain)|
+------+-------+               +--------+---------+               +------+-------+
       |                                |                                |
       | FS events                      | RawCommit & DagLayout          | IpcCommands
       v                                v                                v
+-------------------------------------------------------------------------------+
|                           GitHudApp State Machine                             |
|        (Core state: watched repos, activity timestamps, window IDs)           |
+---------------------------------------+---------------------------------------+
                                        |
       +--------------------------------+--------------------------------+
       |                                |                                |
       v                                v                                v
+--------------+               +------------------+               +--------------+
|  SNI Systray |               | Desktop HUD Layer|               | Floating UI  |
|    (ksni)    |               | (wlr-layer-shell)|               | (libcosmic)  |
+------+-------+               +--------+---------+               +------+-------+
       |                                |                                |
       v                                v                                v
D-Bus Session Bus               Wayland Compositor              Wayland Compositor
StatusNotifierItem              Top Layer Surface               XDG Toplevel Window
(All 3 Panels)                  Click-Through                   Centered & Decorated
```

---

## 3. Subsystem Breakdown

### 3.1 StatusNotifierItem (SNI) Systray (`src/tray.rs`)
- Implements `ksni::Tray` exposing the standard `org.kde.StatusNotifierItem` interface over D-Bus session bus.
- Run on a dedicated background thread with a multi-threaded Tokio runtime executor to prevent blocking the GUI thread.
- Automatically detected by `cosmic-applet-status-area` on all connected displays, rendering the symbolic status icon in the status area of every desktop panel simultaneously.
- Activating the tray icon or selecting "Git HUD Preferences..." sends `IpcCommand::ShowSettings` or `ToggleSettings`.

### 3.2 Transparent Desktop HUD Surface (`src/ui/hud_view.rs`)
- Created via `app_layer_shell` on `cosmic-client-toolkit` using Wayland `wlr-layer-shell` protocol.
- Configured with `Layer::Top`, `KeyboardInteractivity::None`, and empty input zone (`input_zone: Some(Vec::new())`).
- All mouse clicks and key events pass through cleanly to underlying windows.
- Automatically adjusts anchors and margins based on user-selected `HudPosition` (9 anchors).
- Renders author badge, commit subject, and dynamic opacity:
  - 1.0 opacity for 10 seconds following a commit.
  - Decays to resting opacity (0.25).
  - Subtle breathing pulse indicates uncommitted changes or active writing.

### 3.3 Dynamic Multi-Window Preferences (`src/ui/settings/`)
- Managed through `libcosmic` with `multi-window` feature enabled.
- Organised as modular pages behind a `SettingsPage` router:
  - `General`: HUD screen anchor and global repo display TTL.
  - `Appearance`: commit text tint, backdrop presets, opacity slider, custom tint, live HUD preview.
  - `Repositories`: watched repo list, per-repo color/HUD toggle, activity graph.
  - `GitClient`: detected client quick-select and custom launch command.
  - `About`: product identity.
  - `color_picker`: shared hue slider + 64-swatch grid for repo and backdrop colors.
- Window mode shows a left navigation rail; the applet popup stacks all pages in one scroll.
- Daemon initializes with `Settings::default().is_daemon(true).no_main_window(true)`:
  - No initial window pops up on application launch.
- On demand, calls `cosmic::iced::window::open(...)` with `cosmic::iced::window::Position::Centered`.
- Renders native COSMIC `header_bar()` with close button, drag handle, and window decorations.
- Closing the window calls `cosmic::iced::window::close(id)`, dismisses the window, and leaves the background daemon, HUD overlay, and tray icons uninterrupted.

### 3.4 Unix Domain Socket IPC Router (`src/ipc.rs`)
- Socket path: `$XDG_RUNTIME_DIR/cosmic-applet-git-hud.sock`.
- Primary instance binds the socket via `try_bind_primary()`.
- Secondary launches detect address in use, forward commands, and terminate:
  - `SHOW_SETTINGS`: Opens or focuses the preferences window.
  - `TOGGLE_SETTINGS`: Toggles the preferences window open/closed.
  - `TOGGLE_HUD`: Toggles visibility of the layer-shell HUD overlay.
  - `QUIT`: Gracefully shuts down all instances and unlinks sockets.
  - `RELOAD_CONFIG`: Synchronizes configuration changes.

### 3.5 Event-Driven Git Backend (`src/git_backend/`)
- `watcher.rs`: Listens for filesystem change notifications across `.git/refs/heads/`, `.git/HEAD`, `.git/index`, and `.git/worktrees/`. Debounces bursts into singular events.
- `parser.rs`: Traverses revision history via `gix::RevisionWalk`, detects AI agent commits via `Co-authored-by:` or trailer metadata, and assesses uncommitted changes.
- `layout.rs`: Deterministic swimlane DAG positioning algorithm assigning lane indices, parent pointers, and bezier edge geometry.

### 3.6 Calm Presentation: Backdrop and Repo TTL
- `hud_view::resolve_hud_background` turns config into `(rgb_tint, alpha)`:
  - Tint from `hud_bg_color` (6-digit) or the default `#14141e`.
  - Alpha from `hud_bg_opacity`, else a legacy 8-digit hex alpha, else `0.85`.
- Bubbles render with an rgba background, a hairline white border (8% alpha), and radius 8 — a simulated glassmorphism that avoids unsupported backdrop blur on layer surfaces.
- `hud_view::should_show_repo` applies the global TTL: a row is hidden once `now_unix - last_active_unix >= hud_repo_ttl_secs`.
- `last_activity` is stored as unix seconds, seeded from the head commit timestamp on first load, so TTL survives daemon restarts without monotonic-clock underflow.

---

## 4. Module Directory Layout

```text
src/
├── lib.rs                  # Crate root, module exports, and shared contracts
├── main.rs                 # CLI parser, single-instance socket gate, and app entry
├── model.rs                # Data models: GitHudConfig, RawCommit, DagLayout, HudPosition
├── config.rs               # cosmic-config persistence schema
├── ipc.rs                  # Unix domain socket IPC listener and client
├── launcher.rs             # External Git client detector and process dispatcher
├── tray.rs                 # Freedesktop StatusNotifierItem (SNI) D-Bus tray
├── git_backend/
│   ├── mod.rs              # Pipeline coordinator and message types
│   ├── watcher.rs          # notify inotify filesystem watcher
│   ├── parser.rs           # gix commit walker, trailer parser, dirty check
│   └── layout.rs           # Deterministic DAG swimlane algorithm
└── ui/
    ├── mod.rs              # Application router, layer-shell lifecycle, update logic
    ├── graph_canvas.rs     # Canvas renderer with smooth bezier curves and badges
    ├── hud_view.rs         # HUD overlay, TTL filter, backdrop resolver
    └── settings/
        ├── mod.rs          # SettingsPage router, sidebar/tab navigation
        ├── general.rs      # HUD position + repo TTL selector
        ├── appearance.rs   # Text tint, backdrop presets, opacity, live preview
        ├── repositories.rs # Watched repo list + activity graph
        ├── git_client.rs   # External Git client selector
        ├── about.rs        # Product identity
        └── color_picker.rs # Shared hue slider + 64-swatch grid
```

---

## 5. Systemd User Service Contract

Unit file: `resources/cosmic-applet-git-hud.service`

```ini
[Unit]
Description=Git HUD ambient desktop activity monitor
PartOf=graphical-session.target
After=graphical-session.target com.system76.CosmicStatusNotifierWatcher.service

[Service]
Type=simple
ExecStart=%h/.local/bin/cosmic-applet-git-hud
Restart=on-failure
RestartSec=3

[Install]
WantedBy=graphical-session.target
```

- Supervised by `systemd --user`.
- Survives subshell exits and desktop unlocks.
- Fully controllable via `systemctl --user {status,restart,stop} cosmic-applet-git-hud`.
