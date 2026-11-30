# AGENTS.md — cosmic-applet-git-hud

## What
COSMIC desktop application and Wayland Git activity daemon. Rust + libcosmic (iced) + gix + notify + ksni + tokio. Not a panel applet (`cosmic::app::run`, no `applet` feature).
One binary. SNI tray + click-through layer-shell HUD + centered settings window.
`#![forbid(unsafe_code)]` crate-wide.

## Commands
- `cargo test` — full suite (56 lib + 1 integration). Single: `cargo test <name>`.
- `cargo clippy --all-targets -- -D warnings`
- `cargo fmt --check` — fix with `cargo fmt`.
- `cargo build --release`
- `make test` / `make check` — same cargo test/clippy+fmt commands (Justfile has identical targets).
- `make install` / `just install` — build + install binary, desktop entry, PNG icons into `~/.local`.
- `scripts/install.sh --user` — install + systemd unit + enable/restart service.
- Runtime: `systemctl --user restart cosmic-applet-git-hud`; logs `journalctl --user -u cosmic-applet-git-hud -f`.
- Toolchain: Rust 1.93+; needs Wayland/libxkbcommon/D-Bus dev packages and `pkg-config`.

## Hard rules
- Do NOT push unless user asks. Commit local.
- Change done = `cargo fmt` + `cargo test` + `clippy -D warnings`.
- Deploy = `make install` then restart service. Order matters.

## Gotchas
- Single instance via Unix socket `$XDG_RUNTIME_DIR/cosmic-applet-git-hud.sock`.
  Service runs `--daemon`. Manual instance owning socket → systemd unit exits 0.
  Fix: `cosmic-applet-git-hud --quit` (or kill manual PID), then `systemctl --user start`.
- `--settings` as primary starts daemon + window. With daemon running, it forwards.
  Also `--toggle-hud` and `--quit` (accepts `--stop`) talk to the running instance.
- Never reintroduce `pkill -f cosmic-applet-git-hud` in quit path — killed unrelated shells. Quit cleans sockets + exits.
- libcosmic pinned git dep (Cargo.lock). Verify widget APIs against source in `~/.cargo/git/checkouts/libcosmic-*`.
- `build.rs` embeds `GITHUD_CODE_VERSION` from `git describe --tags --always --dirty --long` (commit hash always included); tags `vX.Y.Z`.
- Config: `~/.config/cosmic/com.system76.CosmicAppletGitHud/v1/config` (RON).
  Legacy `hud_bubble_bg` + `git_client_cmd` ignored.
- HUD backdrops always drawn. Per-repo `bg_color`/`bg_opacity` override global `hud_bg_color`/`hud_bg_opacity`.
- Repo TTL: `hud_repo_ttl_secs`; row hides when `elapsed >= ttl`. Off = full opacity, no hide.

## UI invariants (user-approved; do not regress)
- Settings = one scrollable centered card column, 454px min width. No tabs, no sidebar, no nav rail, no in-GUI Stop button.
- Card order: About → Position → Bubbles → Lifetime → Watchlist → Autostart → Version (one-word headers).
- Logo above About: transparent lockup (`resources/GitHUD_Logo.png`, from `GitHUD_Logo.svg`), 340px wide, aspect-preserving. No backdrop, no gradients. Icons regenerate from the SVG via `scripts/generate_icons.py`.
- Color picker = centered modal overlay: SV square, rainbow strip, hex field, 64 swatches, opacity for backdrop targets, Cancel/Save. No Hex/RGB tabs.
- Tray menu: `Cosmic GitHUD` (opens settings) / separator / `Quit`. Quit has no icon.
- Removed on purpose: external Git client/launcher, dirty/clean badges, activity graph, global Appearance/Backdrop cards, GUI quit button.
- About support links/icons mirror `KI_PROJECTS/Strichmaennchen3D/website/index.html`.

## Structure
- `src/main.rs` CLI + socket gate. `src/ui/mod.rs` state/router. `src/ui/hud_view.rs` HUD. `src/ui/settings/` single page (`about`, `general`, `repositories`, `picker`). `src/git_backend/` watcher/parser/layout. `src/autostart.rs` systemd user unit + XDG autostart toggle. `src/tray.rs` SNI. `src/ipc.rs` socket.
- `build.rs` version embed. `release-plz.toml` SemVer (`git_only`). `docs/versioning.md` release flow.
- Conductor tracks: `conductor/tracks/<name>_<date>/` + update `conductor/tracks.md`.
- Screenshots: `images/screenshots/`. Keep README gallery current after UI changes.

## Release
- SemVer tag `vMAJOR.MINOR.PATCH`. `release-plz.toml` single tag + `git_only`.
- Keep `resources/com.system76.CosmicAppletGitHud.metainfo.xml` `<releases>` in sync with tag.
- Flatpak manifest `packaging/flatpak/` uses PNG icons + metainfo, source `type: dir`.
