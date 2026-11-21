# Release copy drafts — GitHUD v0.1.8

## 1. GitHub Release notes

## GitHUD v0.1.8

A COSMIC/Wayland Git activity daemon: SNI tray applet + click-through layer-shell
HUD showing recent commits per watched repository. Built with Rust + libcosmic + gix.
Reads `Agent:` and `Co-authored-by:` trailers to show agent/author badges — made for
watching AI coding agents work in the background.

**Highlights**
- Autostart toggle card in settings
- Per-repo "show repo name instead of commit message" toggle
- Minute- and second-level TTL presets (1m–7d)
- Full opacity retained when the TTL timer is off
- Code version now always includes the commit hash

**Install**
```bash
cargo build --release          # or: make install
./scripts/install.sh --user    # systemd user service + autostart
```
Config: `~/.config/cosmic/com.system76.CosmicAppletGitHud/v1/config` (RON)

## 2. X posts (@vigilantesystems) — lengths verified

a) (260) GitHUD v0.1.8 is out — a COSMIC/Wayland Git activity daemon: tray applet + click-through HUD showing recent commits per repo. New: autostart toggle, per-repo name display, minute-level TTL presets. https://github.com/VigilanteSystems/cosmic-applet-githud [GIF]

b) (231) Watch your AI coding agents work in the background. GitHUD reads Agent:/Co-authored-by: trailers and shows agent badges on a click-through HUD. v0.1.8: autostart toggle, repo-name display, finer TTL presets. Rust + libcosmic. [GIF]

c) (220) Built on COSMIC, for COSMIC. GitHUD v0.1.8 — SNI tray applet + layer-shell HUD for Git activity, agent-aware, per-repo colors and display lifetime. @System76 https://github.com/VigilanteSystems/cosmic-applet-githud [GIF]

## 3. YouTube Short (60–90s)

Titles:
- "GitHUD v0.1.8: Ambient Git Awareness While Agents Code"
- "Tiny COSMIC Applet That Watches Your AI Agents Commit"

Beats:
- 0–3s: Desktop recording — HUD top-right, click-through, 3 repos with colored bubbles
- 3–8s: Agent commits land — HUD updates live, agent badge appears on the row
- 8–14s: Settings — scroll to Autostart card, toggle on
- 14–20s: Watchlist — toggle "show repo name", HUD label switches instantly
- 20–28s: Lifetime card — minute/second TTL presets; demo repo fades at 30s
- 28–35s: Position card — cycle 9 anchors live; Bubbles card — S/M/L + age-shrink
- 35–42s: Tray menu — Cosmic GitHUD / Quit; systemd service survives reboot
- 42–50s: Terminal — `scripts/install.sh --user`; `cargo build --release`
- 50–60s: Repo link + one-liner: "Rust + libcosmic + gix. GPL-3.0. Watch agents work."

Description:
GitHUD v0.1.8 — COSMIC/Wayland Git activity daemon. SNI tray applet + click-through
layer-shell HUD showing recent commits per watched repo. Agent-aware: reads
Agent:/Co-authored-by: trailers, shows agent badges.

New: autostart toggle in settings, per-repo "show repo name" toggle, minute/second
TTL presets (1m–7d), full opacity when TTL off, commit hash always in version.

Install:
    cargo build --release
    ./scripts/install.sh --user   # systemd user service + XDG autostart

Repo: https://github.com/VigilanteSystems/cosmic-applet-githud

## 4. System76 ping (cosmic-utils Discord / GitHub)

Hi System76 team — built a small applet-style tool on libcosmic for the COSMIC
desktop: GitHUD, a Git activity daemon with an SNI tray applet and a click-through
layer-shell HUD. It watches repositories and shows recent commits with per-repo
colors, backdrop tint/opacity, TTL-based fading, and 9-position anchoring.
Agent-aware: it reads Agent: and Co-authored-by: trailers to surface AI coding
agent commits with a badge.

v0.1.8 adds an autostart toggle in settings, per-repo "show repo name" display,
minute/second TTL presets, and commit-hash-in-version.

Sharing in case it fits any community listing — happy for any feedback.
Repo: https://github.com/VigilanteSystems/cosmic-applet-githud [screenshot/GIF]

## 5. cosmic-utils PR (cosmic-project-collection → applets.ron)

Entry (paste into `applets.ron`, format verified from the live file):
```
    (
      name: "GitHUD",
      description: "Ambient Git activity HUD and tray applet for COSMIC — shows recent commits per watched repository, agent-aware (Agent:/Co-authored-by: badges).",
      repo: "https://github.com/VigilanteSystems/cosmic-applet-githud",
      image: "https://raw.githubusercontent.com/VigilanteSystems/cosmic-applet-githud/main/images/screenshots/settings.png"
    ),
```
Swap `image` for a dedicated HUD screenshot if one gets committed (stronger than the
settings window). PR title: "Add GitHUD to Applets". PR body: 2-3 lines from the
release notes + repo link + GPL-3.0 note.

## 6. r/pop_os post

Title: GitHUD — an ambient Git activity HUD for COSMIC (made for watching AI agents work)

Built a small libcosmic applet I wanted to share: GitHUD watches your git
repositories and shows the latest commit per repo in a click-through desktop HUD
(layer-shell, ignores pointer and keyboard), plus an SNI tray item. It reads
Agent:/Co-authored-by: trailers, so commits made by coding agents get an agent
badge — handy for peripheral awareness while agents work in the background.

Per-repo colors, backdrop tint/opacity, display lifetime (hide inactive repos),
S/M/L bubble sizes, autostart toggle. Rust + libcosmic + gix, GPL-3.0.

Install: `./scripts/install.sh --user` (binary + systemd user service + autostart)
or `make install`. Repo + screenshots:
https://github.com/VigilanteSystems/cosmic-applet-githud — feedback welcome.

