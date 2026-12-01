<p align="center">
  <img src="resources/GitHUD_Logo.png" alt="GitHUD" width="480">
</p>

# GitHUD

Ambient Git activity for the COSMIC desktop. GitHUD is a COSMIC application: a background process with a status-area tray icon, a click-through HUD, and a settings window.

GitHUD watches selected repositories and shows recent commit activity in a click-through HUD. It gives peripheral awareness of background work—agents or developers—without opening a terminal or stealing focus.

## Features

- **Ambient HUD** — Wayland layer-shell overlay; ignores pointer and keyboard input.
- **Agent-aware** — reads `Agent:` and `Co-authored-by:` trailers and shows an agent or author badge.
- **Per-repository control** — color, backdrop tint, opacity, and HUD visibility.
- **Display lifetime** — hide inactive repositories after a chosen duration, or keep them visible.
- **Bubble size** — S/M/L size presets for every bubble, plus optional shrink while fading.
- **Settings in one place** — position, size, lifetime, repositories, About, and version.
- **Tray and CLI** — open settings, toggle the HUD, or quit from the status area or terminal.

## Screenshots

<p align="center">
  <img src="images/screenshots/githud_cosmic_desktop.png" alt="GitHUD on the COSMIC desktop" width="640">
</p>

| Settings | Color picker |
|---|---|
| <img src="images/screenshots/settings.png" width="380" alt="GitHUD settings window"> | <img src="images/screenshots/color-picker.png" width="380" alt="GitHUD color picker modal"> |

## Install

### Quick install

```bash
./scripts/install.sh --user
```

System-wide install:

```bash
sudo ./scripts/install.sh --system
```

Uninstall:

```bash
./scripts/install.sh --uninstall
```

The installer places the binary in `~/.local/bin`, icons and a desktop entry under `~/.local/share`, and installs a user service that starts GitHUD in the background.

### Build from source

Prerequisites: Rust 1.93+, Wayland/libxkbcommon/D-Bus development packages, and `pkg-config`.

```bash
cargo build --release
./target/release/cosmic-githud --settings
```

`make install` or `just install` installs the binary, desktop entry, and icons. Use `scripts/install.sh --user` if you also want the background service.

### Flatpak

```bash
flatpak-builder --user --install --force-clean build-dir \
  packaging/flatpak/de.vigilantesystems.cosmic-githud.yaml
```

The Flatpak manifest requests broad filesystem access so GitHUD can watch repositories outside `$HOME`.

## Usage

### Tray

The status icon appears in the COSMIC status area.

- **Left-click:** toggle the settings window
- **Right-click:** `Open GitHUD` · `Quit`

### Command line

| Option | Description |
|---|---|
| `--daemon` | Run in the background. |
| `--settings`, `-s` | Open or focus settings. |
| `--toggle-hud` | Show or hide the HUD. |
| `--quit` | Stop the running instance. |
| `--help`, `-h` | Show help. |

```bash
cosmic-githud --settings
cosmic-githud --toggle-hud
cosmic-githud --quit
```

### Settings

1. **About** — links and app information.
2. **GitHUD Position** — choose one of nine screen anchors.
3. **Bubble Size** — Small/Medium/Large size preset for every bubble, plus optional shrink while fading.
4. **Repository Display Lifetime** — Off, 1h, 6h, 12h, 24h, 48h, 7d, or a custom duration.
5. **Watched Repositories** — add repositories and set per-repo color, backdrop, HUD visibility, or remove.
6. **Version** — app version, code version, and Flatpak version when applicable.

Click a repository color or backdrop swatch to open the picker (SV square, hue strip, hex field, palette, and opacity for backdrops).

## Configuration

Configuration is stored at:

```text
~/.config/cosmic/de.vigilantesystems.cosmic-githud/v1/config
```

```ron
(
    repos: [
        (
            name: "cosmic-githud",
            path: "/home/user/Projects/cosmic-githud",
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
    bubble_size: Medium,
    bubble_age_shrink: true,
)
```

| Field | Description |
|---|---|
| `repos` | Watched repositories. |
| `repos[].name`, `repos[].path` | Display name and repository root. |
| `repos[].show_on_hud` | Show this repository on the HUD. |
| `repos[].color` | Repository accent color (hex). |
| `repos[].bg_color` | Per-repo backdrop tint; falls back to the global tint when unset. |
| `repos[].bg_opacity` | Per-repo backdrop opacity (`0.0..=1.0`); falls back to the global opacity when unset. |
| `max_commits_hud` | Commits read per refresh (default `8`). |
| `position` | `TopLeft`, `TopCenter`, `TopRight`, `CenterLeft`, `Center`, `CenterRight`, `BottomLeft`, `BottomCenter`, `BottomRight`. |
| `color_commit_text` | Tint bubble text with the repository color. |
| `hud_bg_color`, `hud_bg_opacity` | Global backdrop tint and opacity fallback. |
| `hud_repo_ttl_secs` | Hide a repository after this many idle seconds; `None` keeps it visible. |
| `bubble_size` | `Small` (0.80x), `Medium` (1.00x), or `Large` (1.25x) geometry for all HUD bubbles. |
| `bubble_age_shrink` | Shrink bubbles from full size to 0.80x as they fade with age; default `true`. |

Legacy fields `hud_bubble_bg` and `git_client_cmd` may exist in older configs and are ignored.

## How it works

GitHUD watches repository Git metadata for changes, reads recent commits, and updates the HUD, tray, and settings views from one running instance. It shows the latest commit per visible repository and fades, shrinks, or hides inactive rows based on age and display lifetime.

## Troubleshooting

### Tray icon is missing
Restart the COSMIC status area/session or log out and back in, then start GitHUD again.

### GitHUD will not start or exits immediately
Another instance may already be running. Quit it and start again:

```bash
cosmic-githud --quit
cosmic-githud
```

If it was installed as a user service, restart the service after quitting the running instance.

### HUD is not visible
- Enable the repository in **Watched Repositories**.
- Run `cosmic-githud --toggle-hud`.
- Check **Repository Display Lifetime**.
- Re-select **GitHUD Position** if a display layout changed.

## Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) — internal design and runtime behavior.
- [docs/psychology_and_calm_ux.md](docs/psychology_and_calm_ux.md) — calm-UX rationale.
- [docs/versioning.md](docs/versioning.md) — release and versioning process.

## Brand assets

- `resources/GitHUD_Logo.svg` — vector lockup (emblem + wordmark).
- `resources/GitHUD_Logo.png` — transparent export used by the app and this README.
- `scripts/generate_icons.py` — generates desktop/tray icons from the SVG emblem (requires `cairosvg`).

## License

GPL-3.0-or-later
