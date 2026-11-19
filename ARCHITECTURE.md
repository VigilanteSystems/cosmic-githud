# Architecture

## Purpose

GitHUD is a Wayland-native Git activity monitor for the COSMIC desktop. It watches repository metadata, renders a click-through HUD, and provides a tray icon, settings window, and local control interface.

## Design constraints

- **Calm computing:** the HUD provides peripheral awareness without stealing focus.
- **Pure Rust stack:** `libcosmic` (iced), `gix`, `notify`, `ksni`, and Wayland protocols.
- **Memory safety:** `#![forbid(unsafe_code)]`.
- **Event-driven updates:** repository changes come from filesystem notifications; a lightweight UI tick updates time-based presentation.
- **Single instance:** one process owns desktop surfaces and control state.

## Runtime overview

```text
repositories --fs events--> git backend --state--> GitHudApp
                                                 |--> layer-shell HUD
                                                 |--> SNI tray
                                                 '--> settings window
CLI / tray actions ------------------- local control ----------------^
```

## Main subsystems

### Application and UI (`src/ui/`)

- `mod.rs` holds application state, message handling, and surface/window lifecycle.
- `hud_view.rs` renders HUD bubbles, resolves per-repo/global backdrops, applies the global bubble size, computes age fade and age shrink, and applies display-lifetime visibility.
- `settings/` implements the single-page settings window and modal color picker.
- The HUD is a click-through layer-shell surface; the settings window is a normal app window opened on demand.

### Tray (`src/tray.rs`)

- Exposes a StatusNotifierItem over D-Bus.
- Left-click toggles settings; menu actions open settings or quit.
- Tray actions are forwarded to the running application instance.

### Git backend (`src/git_backend/`)

- `watcher.rs` observes repository Git metadata (`refs`, `HEAD`, `index`, worktrees).
- `parser.rs` reads recent commits, extracts agent/author trailers, and detects uncommitted changes.
- `layout.rs` computes commit layout data; the current HUD presents the latest commit per visible repository.

### Configuration and model (`src/config.rs`, `src/model.rs`)

- Stores configuration in COSMIC config (RON).
- Key model data: watched repositories, HUD position, display lifetime, global/per-repo backdrop settings, and commit/layout state.
- Per-repo backdrop values override global defaults; display lifetime hides inactive repositories after the configured idle period.

### Control and process model (`src/main.rs`, `src/ipc.rs`)

- A local Unix socket coordinates a single running instance.
- Secondary invocations forward commands (show/toggle settings, toggle HUD, quit, reload) to the primary instance.
- `--daemon` is safe to use for background startup when an instance may already exist.

## Rendering and behavior notes

- **HUD content:** status dot, short hash, agent/author badge, truncated summary, and relative age per visible repository.
- **Age fade:** recent activity is shown at full strength, then fades smoothly toward a floor; final visibility is bounded by display lifetime when set.
- **Age shrink:** when enabled, bubbles scale from full size to 0.80x on the same curve as the age fade.
- **Bubble size:** global S/M/L preset (0.80x/1.00x/1.25x) scales text, padding, radius, spacing, and layer-shell surface size.
- **Backdrops:** always drawn; repo-specific tint/opacity take precedence over global fallback.
- **Click-through:** the HUD does not capture pointer or keyboard input.
- **Recency:** activity timing is based on stored wall-clock timestamps so lifetime behavior remains consistent across restarts.

## Module layout

```text
src/
├── main.rs                 # CLI and instance startup
├── lib.rs                  # crate exports
├── model.rs                # config and domain types
├── config.rs               # load/save config
├── ipc.rs                  # local control channel
├── tray.rs                 # SNI tray integration
├── git_backend/
│   ├── mod.rs
│   ├── watcher.rs
│   ├── parser.rs
│   └── layout.rs
└── ui/
    ├── mod.rs
    ├── hud_view.rs
    ├── graph_canvas.rs     # legacy/unwired UI path
    └── settings/
        ├── mod.rs
        ├── about.rs
        ├── general.rs
        ├── repositories.rs
        └── picker.rs
```

## Versioning and release metadata

- `Cargo.toml` is the package version source of truth.
- Releases are tagged `vMAJOR.MINOR.PATCH`.
- `build.rs` embeds a code version string; the settings/About view can show package, code, and Flatpak version information.
- Release metadata also includes `release-plz.toml` and AppStream metainfo under `resources/`.

## Known limitations

- The active HUD shows the latest commit per repository; graph/popup UI code remains in-tree but is not part of the active HUD path.
- Flatpak packaging currently requires broad filesystem access for repository watching.
- Layer-shell surfaces do not provide true backdrop blur; translucency is simulated with tint and borders.
- Time-based HUD presentation updates periodically; repository state updates are driven by filesystem events.
