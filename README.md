<p align="center">
  <img src="resources/GitHUD_Logo.png" alt="GitHUD Logo" width="512">
</p>

# GitHUD (COSMIC Desktop)

> Event-driven, ambient Git activity monitor and launcher designed specifically for the System76 COSMIC desktop environment (Wayland).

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
  * Identical to native apps like Telegram or Slack: icon appears in the Status Area across all monitors without duplicating processes.
  * Context menu provides direct access to preferences and application exit.
* **Configurable Repository Colors & HUD Indicator**:
  * Assign distinct colors to monitored repositories in settings (Green, Blue, Purple, Orange, Red, Yellow, Cyan, Pink).
  * The circular status indicator dot on the HUD renders in the repository's assigned color.
* **Optional Commit Text & Backdrop Styling**:
  * Toggle in settings to colorize the commit hash, agent badge, and commit message with the repository color.
  * Translucent glassmorphic backdrop behind HUD commit bubbles: preset tints (Glass Dark, Glass Teal, Glass Slate, Slate, Pitch Black, Midnight, Charcoal), an independent opacity slider, and a custom tint picker. True backdrop blur is unavailable on Wayland layer surfaces, so glass is simulated with a translucent tint plus a hairline border.
  * Global repository display lifetime: retire a repo line from the HUD after a configurable idle window (Off, 1h, 6h, 12h, 24h, 48h, 7d) so stale repositories quietly leave the desktop.
* **Calm Ambient Activity Bubbler**:
  * On new commit, an activity bubble glides into view showing author/agent badge, commit summary, and recency (`● [Agent] <subject> <time-ago>`).
  * Persists at 100% opacity for 10 seconds, then gracefully decays to a translucent resting pill (0.25 opacity).
  * Subtle breathing pulse indicates uncommitted/dirty changes in monitored repositories.
* **9 Screen Positioning Anchors**:
  * Selectable positions: `TopLeft`, `TopCenter`, `TopRight`, `CenterLeft`, `Center`, `CenterRight`, `BottomLeft`, `BottomCenter`, `BottomRight`.
  * Safe margins (8px) prevent clipping by desktop borders or panel docks.
* **External Git Client Delegation**:
  * Seamlessly launches your dedicated Git GUI client for staging, diffing, and merging (supports GitButler, LazyGit, Sublime Merge, GitKraken, VS Code, or custom command).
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
- Installs SVG application and symbolic status icons to `~/.local/share/icons/hicolor/`.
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
            color: Some("#4ade80"),
        ),
    ],
    max_commits_hud: 8,
    position: TopRight,
    git_client_cmd: Some("flatpak run com.gitbutler.gitbutler"),
    color_commit_text: false,
    hud_bubble_bg: true,
    hud_bg_color: Some("#14141e"),
    hud_bg_opacity: Some(0.72),
    hud_repo_ttl_secs: Some(86400),
)
```

| Field | Type | Description |
|---|---|---|
| `repos` | `Vec<WatchedRepo>` | List of watched Git repository roots with individual HUD toggle and assigned color. |
| `max_commits_hud` | `usize` | Maximum commits included in the activity DAG (default: `8`). |
| `position` | `HudPosition` | Screen anchor: `TopLeft`, `TopCenter`, `TopRight`, `CenterLeft`, `Center`, `CenterRight`, `BottomLeft`, `BottomCenter`, `BottomRight`. |
| `git_client_cmd` | `Option<String>` | Custom launch command for external Git client. |
| `color_commit_text` | `bool` | Whether to tint the commit text and badge on the HUD using the repository color (default: `false`). |
| `hud_bubble_bg` | `bool` | Whether to draw a backdrop background container behind HUD commit bubbles (default: `false`). |
| `hud_bg_color` | `Option<String>` | Backdrop tint as 6-digit hex (e.g., `"#14141e"`). Legacy 8-digit values still parse; alpha is then taken from `hud_bg_opacity` when set. |
| `hud_bg_opacity` | `Option<f32>` | Backdrop transparency in `0.0..=1.0`. `None` derives from a legacy 8-digit hex alpha, else defaults to `0.85`. |
| `hud_repo_ttl_secs` | `Option<u64>` | Global repo-row display lifetime in seconds. `None` = always show. A row hides once its last-activity age reaches this value. |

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

### GPU VRAM Starvation
If layer surfaces glitch under heavy GPU workloads (e.g., local LLMs or PyTorch consuming 95%+ VRAM), assign background compute jobs to a dedicated GPU or set memory allocation limits so `wgpu` can allocate Wayland swapchains.

---

## License

GPL-3.0-or-later
