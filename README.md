# Git HUD (COSMIC Desktop)

> Event-driven, ambient Git activity monitor and launcher designed specifically for System76 COSMIC desktop (Wayland).

Git HUD operates on the principles of **Calm Computing**: providing ambient awareness of background AI agent or developer git activity in your peripheral vision without demanding active attention or context switching away from your code editor.

```
       +--------------------------------------------------------+
       |                  COSMIC Wayland Desktop                |
       |                                                        |
       |                                        [Top-Right HUD] |
       |                               +----------------------+ |
       |                               | ● [Claude] feat: ... | |
       |                               |   (just now)         | |
       |                               +----------------------+ |
       |                                                        |
       |  [Active Windows: Editor / Terminal]                   |
       |  (100% click-through, zero interruption)               |
       |                                                        |
       +--------------------------------------------------------+
       | [Panel / Dock]                              (●) [Git]  |
       +--------------------------------------------------------+
```

---

## Key Features

* **Calm Ambient Activity Bubbler**:
  * When a commit occurs, a floating message bubble animates into view (`● [Agent] <subject> <time-ago>`).
  * Stays visible at 100% opacity for 10 seconds, then gently decays to a resting semi-translucent status pill (0.25 opacity).
  * Breathing pulse indicator for uncommitted/dirty changes and active agent writing.
* **100% Click-Through Desktop HUD**:
  * Rendered via Wayland `wlr-layer-shell` on `Layer::Top` with an empty input region (`input_zone = Some(Vec::new())`).
  * Mouse clicks and keyboard focus pass directly through to whatever application window is behind it.
* **9 Screen Positioning Anchors**:
  * Fully configurable positioning: `TopLeft`, `TopCenter`, `TopRight`, `CenterLeft`, `Center`, `CenterRight`, `BottomLeft`, `BottomCenter`, `BottomRight`.
  * Automatic margin offsets prevent overlap with system panels and docks.
* **External Git Client Delegation**:
  * Avoids reimplementing complex git staging, diffing, and merge tools.
  * 1-click launch from the settings window to your preferred external client (`github-desktop`, `gitkraken`, `sublime-merge`, `gitg`, `lazygit`, or default `xdg-open`).
* **Zero Polling & Zero Idle CPU**:
  * Filesystem monitoring via `notify` on `.git/refs/` and `.git/index`.
  * Renders with `cosmic::iced::widget::canvas::Cache`: redraws occur exclusively upon git change events.
* **Strict Rust Memory Safety**:
  * Enforces `#![forbid(unsafe_code)]` across the entire codebase.

---

## Cognitive Psychology & Calm UX

For a deep dive into the human-computer interaction (HCI) research and perceptual neuroscience behind Git HUD, refer to:
* [docs/psychology_and_calm_ux.md](docs/psychology_and_calm_ux.md)

---

## Installation

### Method 1: Automated Script (Recommended)

From the project root:
```bash
./scripts/install.sh
```

Or for system-wide installation (requires sudo):
```bash
sudo ./scripts/install.sh --system
```

To uninstall:
```bash
./scripts/install.sh --uninstall
```

### Method 2: Build from Source

**Prerequisites**:
* Rust toolchain (1.80+): `rustup default stable`
* Wayland development headers and `libxkbcommon`

```bash
# Build optimized release binary
cargo build --release

# Run unit and integration tests
cargo test

# Install executable and desktop entry
install -Dm755 target/release/cosmic-applet-git-hud ~/.local/bin/cosmic-applet-git-hud
install -Dm644 resources/com.system76.CosmicAppletGitHud.desktop ~/.local/share/applications/com.system76.CosmicAppletGitHud.desktop
install -Dm644 resources/com.system76.CosmicAppletGitHud.svg ~/.local/share/icons/hicolor/scalable/apps/com.system76.CosmicAppletGitHud.svg

# Update desktop database
update-desktop-database ~/.local/share/applications
```

### Method 3: Flatpak

A standard Flatpak manifest is provided under `packaging/flatpak/com.system76.CosmicAppletGitHud.yaml`:
```bash
flatpak-builder --user --install --force-clean build-dir packaging/flatpak/com.system76.CosmicAppletGitHud.yaml
```

---

## Usage

1. Open your **COSMIC App Library** (press the `Super` key) and launch **Git HUD**.
2. Click **+ Add Repository Folder** to choose any local Git repository directory to monitor.
3. Configure your preferred **HUD Screen Position** and optional **External Git Client Command** (e.g., `gitkraken`, `github-desktop`).
4. As background agents or local terminal commands commit changes, observe the activity bubble smoothly appear and update on your desktop.

---

## Configuration

Configuration is automatically persisted using `cosmic-config` under:
`~/.config/cosmic/com.system76.CosmicAppletGitHud/v1/config`

```ron
(
    repos: [
        (
            name: "my-project",
            path: "/home/user/Projects/my-project",
            show_on_hud: true,
        ),
    ],
    max_commits_hud: 8,
    position: TopRight,
    git_client_cmd: Some("github-desktop"),
)
```

---

## Troubleshooting: Wayland & WGPU VRAM Starvation

If desktop panels or Wayland layer surfaces appear blocky, glitch, or freeze:

1. **Check GPU VRAM utilization**:
   ```bash
   nvidia-smi
   ```
2. **Identify heavy background GPU consumers**:
   * If an external process (e.g. background deep learning jobs, Ollama, PyTorch, LLM agents) consumes 95%+ of GPU memory, `wgpu` cannot allocate swapchains or texture surfaces for Wayland compositors (`cosmic-comp`, `xdg-desktop-portal-cosmic`), causing `wgpu error: Out of Memory` fatal panics.
3. **Mitigation**:
   * Limit background GPU process allocations or run memory-heavy Python/CUDA workloads on a dedicated CUDA device (`CUDA_VISIBLE_DEVICES=...`).

---

## License

Dual-licensed under MIT or Apache-2.0 at your option.
