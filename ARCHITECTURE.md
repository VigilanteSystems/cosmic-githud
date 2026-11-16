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
- Activating the tray icon or selecting **Open GitHUD** sends `IpcCommand::ShowSettings` or `ToggleSettings`; **Quit** terminates the daemon.

### 3.2 Transparent Desktop HUD Surface (`src/ui/hud_view.rs`)
- Created via `app_layer_shell` on `cosmic-client-toolkit` using Wayland `wlr-layer-shell` protocol.
- Configured with `Layer::Top`, `KeyboardInteractivity::None`, and empty input zone (`input_zone: Some(Vec::new())`).
- All mouse clicks and key events pass through cleanly to underlying windows.
- Automatically adjusts anchors and margins based on user-selected `HudPosition` (9 anchors).
- The layer surface opts out of compositor blur. Only the bubbles paint a backdrop. The box that holds them stays clear.
- Renders author badge, commit subject, and age fade:
  - Full strength for 10 seconds after activity.
  - Backdrop and text then smoothstep down to 0.32 by 30 minutes, or sooner when a shorter display lifetime is set.
  - A dirty tree changes the status dot. It does not override the age fade.
- Every bubble draws a glass backdrop: resolved tint+alpha, hairline 8%-alpha
  white border, 8px radius.

### 3.3 Single-Page Preferences (`src/ui/settings/`)
- Managed through `libcosmic` with `multi-window` feature enabled.
- A transparent GitHUD lockup sits above the About card:
  `resources/GitHUD_Logo.png` (1024×570, exported from
  `resources/GitHUD_Logo.svg`) is embedded in the binary and drawn 340px wide
  with aspect-preserving height. No background plate.
- One centered, scrollable card column (no navigation rail), fixed 454px
  minimum width, in this order:
  - `about`: About card (identity, links, support buttons) — first.
  - `general`: GitHUD Position and Repository Display Lifetime cards.
  - `repositories`: Watched Repositories card (per-repo color, backdrop swatch,
    remove, HUD checkbox).
  - Version card (bottom): app version, code version, Flatpak version.
- The custom color picker (`picker.rs`) opens as a centered modal overlay
  (SV square, rainbow hue strip, hex field, 64-swatch palette, opacity for
  backdrop targets, Cancel/Save).
- Daemon initializes with `Settings::default().is_daemon(true).no_main_window(true)`:
  - No initial window pops up on application launch.
- On demand, opens a tracked transparent app window through
  `cosmic::surface::action::app_window` (centered 680×720, min 500×360) so
  libcosmic applies the system blur/corner settings. Reopening calls
  `gain_focus` instead of creating another window.
- Renders native COSMIC `header_bar()` with close button, drag handle, and window decorations.
- Closing the window calls `cosmic::iced::window::close(id)`, dismisses the window, and leaves the background daemon, HUD overlay, and tray icons uninterrupted.
- Brand/icon assets: `resources/GitHUD_Logo.svg` → `GitHUD_Logo.png` for the UI;
  `scripts/generate_icons.py` renders the SVG and crops the emblem for
  desktop/tray icons.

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
- `hud_view::resolve_repo_background` resolves each bubble's backdrop:
  - A repo-specific `bg_color` sets the tint; its `bg_opacity` sets the alpha
    (default fully opaque when unset).
  - Repos without a tint fall back to the global `hud_bg_color` and
    `hud_bg_opacity`.
- Backdrops are always drawn (no global on/off gate); bubbles use an rgba
  background, a hairline white border (8% alpha), and radius 8 — simulated
  glassmorphism that avoids unsupported backdrop blur on layer surfaces.
- `hud_view::should_show_repo` applies the global TTL: a row is hidden once `now_unix - last_active_unix >= hud_repo_ttl_secs`.
- `last_activity` is stored as unix seconds, seeded from the head commit timestamp on first load, so TTL survives daemon restarts without monotonic-clock underflow.

### 3.7 Version & Release Metadata (`build.rs`, `release-plz.toml`)
- `Cargo.toml` version is the SemVer source of truth; releases are tagged
  `v<version>`.
- `build.rs` embeds `GITHUD_CODE_VERSION` via
  `git describe --tags --always --dirty`.
- `release-plz.toml` (`git_only = true`) derives bumps from Conventional
  Commits and creates the single tag without publishing to crates.io.
- `resources/com.system76.CosmicAppletGitHud.metainfo.xml` carries the AppStream
  `<releases>` entry; the About → Version card reads it inside a Flatpak
  sandbox (branch fallback from `/.flatpak-info`).

---

## 4. Module Directory Layout

```text
src/
├── lib.rs                  # Crate root, module exports, and shared contracts
├── main.rs                 # CLI parser, single-instance socket gate, and app entry
├── model.rs                # Data models: GitHudConfig, RawCommit, DagLayout, HudPosition
├── config.rs               # cosmic-config persistence schema
├── ipc.rs                  # Unix domain socket IPC listener and client
├── tray.rs                 # Freedesktop StatusNotifierItem (SNI) D-Bus tray
├── git_backend/
│   ├── mod.rs              # Pipeline coordinator and message types
│   ├── watcher.rs          # notify inotify filesystem watcher
│   ├── parser.rs           # gix commit walker, trailer parser, dirty check
│   └── layout.rs           # Deterministic DAG swimlane algorithm
└── ui/
    ├── mod.rs              # Application router, layer-shell lifecycle, update logic
    ├── graph_canvas.rs     # Canvas renderer with smooth bezier curves and badges
    ├── hud_view.rs         # HUD overlay, TTL filter, per-repo backdrop resolver
    └── settings/
        ├── mod.rs          # Single-page layout, centered card column, modal overlay
        ├── about.rs        # About card, support links, version card
        ├── general.rs      # GitHUD Position + repo display lifetime cards
        ├── repositories.rs # Watched repositories card
        └── picker.rs       # Custom color picker (SV square, hue strip, palette)
```

Build/release files:
```text
build.rs                    # Embeds GITHUD_CODE_VERSION from git describe
release-plz.toml            # SemVer tag automation (git-only)
docs/versioning.md          # Release flow documentation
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
ExecStart=%h/.local/bin/cosmic-applet-git-hud --daemon
Restart=on-failure
RestartSec=3

[Install]
WantedBy=graphical-session.target
```

- Supervised by `systemd --user`.
- Survives subshell exits and desktop unlocks.
- Fully controllable via `systemctl --user {status,restart,stop} cosmic-applet-git-hud`.
