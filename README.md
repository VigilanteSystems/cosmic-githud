<p align="center">
  <img src="resources/GitHUD_Logo.png" alt="GitHUD Logo" width="512">
</p>

# GitHUD (COSMIC Desktop)

> Event-driven, ambient Git activity monitor designed specifically for the System76 COSMIC desktop environment (Wayland).

GitHUD operates on the foundational principles of **Calm Computing**: providing ambient peripheral awareness of background AI agent or developer git activity without demanding active attention, stealing input focus, or interrupting flow state.

```
       +--------------------------------------------------------------------+
       |                       COSMIC Wayland Desktop                       |
       |                                                                    |
       |  [Active Windows: Code Editor / Terminal]          [Top-Right HUD] |
       |  (100% click-through, zero distraction)    +---------------------+ |
       |                                            | ● [Claude] feat: .. | |
       |                                            |   (2m ago)          | |
       |                                            +---------------------+ |
       |                                                                    |
       |                     +-----------------------------+                |
       |                     |     GitHUD Preferences      |                |
       |                     |  (Floating Centered Window) |                |
       |                     +-----------------------------+                |
       +--------------------------------------------------------------------+
       | Display 1 Panel: [Apps] [Workspaces]            [Tray: (●) GitHUD] |
       +--------------------------------------------------------------------+
       | Display 2 Panel: [Apps] [Workspaces]            [Tray: (●) GitHUD] |
       +--------------------------------------------------------------------+
       | Display 3 Panel: [Apps] [Workspaces]            [Tray: (●) GitHUD] |
       +--------------------------------------------------------------------+
```

---

## Screenshots

| Settings | System color picker modal |
|---|---|
| <img src="images/screenshots/settings.png" width="380" alt="GitHUD settings window"> | <img src="images/screenshots/color-picker.png" width="380" alt="GitHUD color picker modal"> |

---

## Brand Assets

| Asset | Path | Use |
|---|---|---|
| Vector lockup | `resources/GitHUD_Logo.svg` | Transparent emblem + `GitHUD` wordmark; source for the raster export |
| PNG lockup | `resources/GitHUD_Logo.png` | 1024×570 transparent export embedded in the app and used by this README |
| Square icon master | `resources/GitHUD_AppIcon.png` | Square emblem/wordmark source for `scripts/generate_icons.py` (desktop/tray icons) |

Documentation copies live under `images/` (`GitHUD_Logo.svg`, `GitHUD_Logo.png`,
`GitHUD_Icon.png`).

---

## Architecture Overview

GitHUD runs as a background daemon decoupled from any specific panel wing, exposing standard desktop interfaces:

```
                      +-----------------------------+
                      |    cosmic-applet-git-hud    |
                      |       (Ambient Daemon)      |
                      +--------------+--------------+
                                     |
         +---------------------------+---------------------------+
         |                           |                           |
         v                           v                           v
+-----------------+         +-----------------+         +-----------------+
|  Freedesktop    |         |  Wayland Layer  |         |   Unix Domain   |
|   SNI on D-Bus  |         |   Shell Overlay |         |   Socket IPC    |
| (ksni / D-Bus)  |         | (wlr-layer-shell|         |  Remote Control |
+--------+--------+         +--------+--------+         +--------+--------+
         |                           |                           |
         v                           v                           v
+-----------------+         +-----------------+         +-----------------+
| Status Area on  |         |  Click-Through  |         | CLI & Shortcuts |
| ALL 3 Displays  |         |  Desktop HUD    |         | --settings      |
| (status-area)   |         | (empty input-z) |         | --toggle-hud    |
+-----------------+         +-----------------+         +-----------------+
```

1. **StatusNotifierItem (SNI) Systray on All Monitors**:
   - Implements `org.kde.StatusNotifierItem` on the D-Bus session bus via `ksni`.
   - COSMIC's native `cosmic-applet-status-area` automatically detects the item and renders its symbolic status icon in the status area on every connected monitor.
2. **100% Click-Through Desktop HUD**:
   - Rendered using Wayland `wlr-layer-shell` on `Layer::Top` with an empty input region (`input_zone = Some(Vec::new())`).
   - Mouse clicks, drag events, and keyboard input pass directly through to background applications without interference.
3. **Floating Centered Preferences Window**:
   - Built on `libcosmic` standalone multi-window capabilities (`cosmic::iced::window::Position::Centered`) with native HeaderBar.
   - Opens on demand when the systray icon is clicked, preferences selected, or `--settings` invoked.
   - Closing the window dismisses only the preferences UI; the background daemon, HUD overlay, and systray icons remain active.
4. **Single-Instance Enforcement & IPC**:
   - Unix domain socket listener (`cosmic-applet-git-hud.sock`) ensures only one instance runs per session.
   - Secondary invocations forward commands and exit immediately.
5. **Systemd User Service Integration**:
   - Packaged with a native systemd user unit (`cosmic-applet-git-hud.service`) tied to `graphical-session.target`.

---

## Key Features

* **Multi-Monitor Systray Presence**:
  * Icon appears in the Status Area across all monitors without duplicating processes.
  * Right-click menu: **Open GitHUD** (settings window) and **Quit**.
* **Single-Page Settings Window**:
  * One centered, scrollable column of cards (no navigation rail): About, GitHUD Position, Repository Display Lifetime, Watched Repositories, Version.
  * Transparent GitHUD lockup (emblem + wordmark, no backdrop) above the About card.
* **Configurable Repository Colors, Backdrops & HUD Toggle**:
  * Per-repo commit/dot color from the built-in 64-swatch picker.
  * Per-repo backdrop tint and opacity via the same color picker; unset values fall back to the global tint/opacity.
  * Per-repo HUD checkbox to include or hide a repository row.
* **Glassmorphic HUD Backdrops**:
  * Every bubble draws a translucent tint with a hairline border and rounded corners (true backdrop blur is unavailable on Wayland layer surfaces).
  * Per-repo tint defaults to fully opaque; per-repo opacity overrides the global fallback.
* **Configurable Display Lifetime**:
  * Preset buttons (Off, 1h, 6h, 12h, 24h, 48h, 7d) plus custom hours/minutes/seconds fields.
  * A repository row retires from the HUD once its last-activity age reaches the selected lifetime.
* **Calm Ambient Activity Bubbler**:
  * On new commit, an activity bubble glides into view showing author/agent badge, commit summary, and recency (`● [Agent] <subject> <time-ago>`).
  * Stays at full strength for 10 seconds, then the whole bubble, backdrop included, fades smoothly to about 32% by 30 minutes (or by the display lifetime, if that is shorter).
  * Subtle breathing pulse indicates uncommitted/dirty changes in monitored repositories.
* **9 Screen Positioning Anchors**:
  * Selectable positions: `TopLeft`, `TopCenter`, `TopRight`, `CenterLeft`, `Center`, `CenterRight`, `BottomLeft`, `BottomCenter`, `BottomRight`.
  * Applies to the desktop HUD overlay; safe margins (8px) avoid desktop borders.
* **About, Support & Version**:
  * About card with the transparent GitHUD lockup above it, project links, support buttons (Buy Me a Coffee, Ko-fi, PayPal) and the author website.
  * Version card with the app version, the exact code version (`git describe`), and the Flatpak version when running in a sandbox.
* **Zero Polling & Zero Idle CPU**:
  * Monitors `.git/refs/` and `.git/index` via inotify (`notify` crate).
  * Redraws exclusively upon filesystem git change events.
* **Strict Rust Memory Safety**:
  * Enforces `#![forbid(unsafe_code)]` across all modules.

---

## Installation

### Method 1: Automated Script (Recommended)

From the project repository:
```bash
./scripts/install.sh --user
```

Or for system-wide installation:
```bash
sudo ./scripts/install.sh --system
```

To uninstall:
```bash
./scripts/install.sh --uninstall
```

The installer:
- Compiles the release binary with multi-window support and StatusNotifierItem integration.
- Installs executable to `~/.local/bin/cosmic-applet-git-hud`.
- Installs the full-color and symbolic PNG icons across `~/.local/share/icons/hicolor/`.
- Registers the desktop application in `~/.local/share/applications/`.
- Configures and enables the systemd user service `cosmic-applet-git-hud.service`.

### Method 2: Build and Run from Source

**Prerequisites**:
- Rust toolchain 1.80+: `rustup default stable`
- Wayland development libraries and `libxkbcommon`
- D-Bus development headers

```bash
# Build release binary
cargo build --release

# Run unit and integration tests
cargo test

# Run daemon directly
./target/release/cosmic-applet-git-hud
```

### Method 3: Flatpak

A standard manifest is provided under `packaging/flatpak/com.system76.CosmicAppletGitHud.yaml`:
```bash
flatpak-builder --user --install --force-clean build-dir packaging/flatpak/com.system76.CosmicAppletGitHud.yaml
```

---

## CLI & IPC Reference

The `cosmic-applet-git-hud` binary supports command-line options that automatically communicate with the running daemon:

| Option | Shorthand | Description |
|---|---|---|
| `--settings` | `-s`, `--preferences` | Open or bring to focus the floating centered preferences window. |
| `--toggle-hud` | | Toggle visibility of the desktop HUD layer-shell overlay. |
| `--quit` | `--stop` | Terminate the running daemon and clear active session sockets. |
| `--help` | `-h` | Display help and usage information. |

### Examples

```bash
# Open preferences window from terminal or shortcut
cosmic-applet-git-hud --settings

# Toggle HUD overlay visibility
cosmic-applet-git-hud --toggle-hud

# Stop running instance
cosmic-applet-git-hud --quit
```

---

## Systemd Service Management

When installed via `scripts/install.sh`, GitHUD runs under systemd user session supervision:

```bash
# Check service status
systemctl --user status cosmic-applet-git-hud

# Restart service
systemctl --user restart cosmic-applet-git-hud

# Stop service
systemctl --user stop cosmic-applet-git-hud

# View live service logs
journalctl --user -u cosmic-applet-git-hud -f
```

---

## Configuration

Configuration is persisted in `ron` format under:
`~/.config/cosmic/com.system76.CosmicAppletGitHud/v1/config`

```ron
(
    repos: [
        (
            name: "cosmic-applet-git-hud",
            path: "/home/user/Projects/cosmic-applet-git-hud",
            show_on_hud: true,
            color: Some("#eab308"),
            bg_color: Some("#be185d"),
            bg_opacity: Some(0.85),
        ),
    ],
    max_commits_hud: 8,
    position: TopRight,
    color_commit_text: true,
    hud_bg_color: Some("#14141e"),
    hud_bg_opacity: Some(0.18),
    hud_repo_ttl_secs: Some(86400),
)
```

| Field | Type | Description |
|---|---|---|
| `repos` | `Vec<WatchedRepo>` | Watched repositories. |
| `repos[].name` / `path` | `String` / `PathBuf` | Display name and repository root. |
| `repos[].show_on_hud` | `bool` | Include this repository on the desktop HUD. |
| `repos[].color` | `Option<String>` | Commit/dot tint for this repository (6-digit hex). |
| `repos[].bg_color` | `Option<String>` | Per-repo backdrop tint; `None` falls back to the global tint. |
| `repos[].bg_opacity` | `Option<f32>` | Per-repo backdrop alpha in `0.0..=1.0`; `None` falls back to the global alpha. |
| `max_commits_hud` | `usize` | Maximum commits included in the activity DAG (default: `8`). |
| `position` | `HudPosition` | Screen anchor: `TopLeft`, `TopCenter`, `TopRight`, `CenterLeft`, `Center`, `CenterRight`, `BottomLeft`, `BottomCenter`, `BottomRight`. |
| `color_commit_text` | `bool` | Tint the commit text and badge with the repository color (config-only; no UI switch). |
| `hud_bg_color` | `Option<String>` | Global backdrop tint fallback (6-digit hex). |
| `hud_bg_opacity` | `Option<f32>` | Global backdrop alpha fallback; legacy 8-digit hex alpha is honored when set. |
| `hud_repo_ttl_secs` | `Option<u64>` | Repository row lifetime in seconds. `None` = always show; a row hides once its idle age reaches this value. |

> `hud_bubble_bg` and `git_client_cmd` exist only for backward compatibility with
> older config files; they are ignored by the current UI.

---

## Versioning

GitHUD follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) and
tags releases as `vMAJOR.MINOR.PATCH`. The full release flow (Conventional
Commits → release-plz → tag → Flatpak metainfo) is documented in
[docs/versioning.md](docs/versioning.md).

The About → Version card shows:
- **Version** — package version from `Cargo.toml`.
- **Code version** — exact `git describe --tags --always --dirty` embedded by `build.rs`.
- **Flatpak version** — AppStream release version when running inside a sandbox.

---

## Cognitive Psychology & Calm UX

For analysis of the human-computer interaction (HCI) research, peripheral vision perception, and cognitive load management behind GitHUD:
* [docs/psychology_and_calm_ux.md](docs/psychology_and_calm_ux.md)

---

## Troubleshooting

### Systray Icon Not Visible
1. Verify `cosmic-applet-status-area` is running in your panel:
   ```bash
   ps aux | grep cosmic-applet-status-area
   ```
2. Verify StatusNotifierWatcher on D-Bus:
   ```bash
   busctl --user get-property org.kde.StatusNotifierWatcher /StatusNotifierWatcher org.kde.StatusNotifierWatcher RegisteredStatusNotifierItems
   ```
   `com.system76.CosmicAppletGitHud` or `org.kde.StatusNotifierItem-<PID>-1` should be listed.

### Stale Socket Recovery
If the daemon was terminated abruptly and reports address in use:
```bash
rm -f $XDG_RUNTIME_DIR/cosmic-applet-git-hud*.sock
cosmic-applet-git-hud
```

### Systemd Service Exits Immediately
The unit runs `--daemon`, which deliberately exits when another GitHUD instance
already owns the IPC socket. Stop any manual instance first:
```bash
cosmic-applet-git-hud --quit
systemctl --user restart cosmic-applet-git-hud
```

### GPU VRAM Starvation
If layer surfaces glitch under heavy GPU workloads (e.g., local LLMs or PyTorch consuming 95%+ VRAM), assign background compute jobs to a dedicated GPU or set memory allocation limits so `wgpu` can allocate Wayland swapchains.

---

## License

GPL-3.0-or-later
