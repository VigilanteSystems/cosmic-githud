# Track: Release Announcement GitHUD v0.1.8

Goal: put v0.1.8 (tagged 2026-11-20) in the right places — GitHub, Flathub,
System76/COSMIC community, X (@vigilantesystems), YouTube (vigilantesystems).
Scale: small OSS tool. No press campaign. Copy drafts live in `drafts.md`.

## Phase 0 — Ship-ready fixes (before any announcement)

- [ ] Make the GitHub repo PUBLIC (verified private via `gh repo view` —
      release page, raw screenshot URLs and every announcement link 404 until then).
- [x] Add `LICENSE` (GPL-3.0 text, canonical gnu.org copy) + `license = "GPL-3.0-or-later"` in Cargo.toml.
      (GitHub shows `license: null` again until pushed; license detection needs the file on the default branch.)
- [x] Create the missing GitHub Release for existing tag `v0.1.8`
      (https://github.com/VigilanteSystems/cosmic-applet-githud/releases/tag/v0.1.8 — draft notes from drafts.md §1).
- [x] Set repo topics (applet, cosmic, flatpak, git, hud, libcosmic, pop-os, rust, wayland — verified via gh).
- [x] Metainfo: `<developer id="de.vigilantesystems">`, `<content_rating type="oars-1.1"/>`,
      `<screenshots>` (raw.githubusercontent URLs — resolve once repo is public).

## Phase 1 — GitHub

- [x] Release published: https://github.com/VigilanteSystems/cosmic-applet-githud/releases/tag/v0.1.8
      (notes from drafts.md §1, settings.png + color-picker.png attached as assets — verified).
- [ ] Repo must be PUBLIC first (Phase 0 item 1) — release page 404s until then.
- [ ] Optional: record HUD GIF, add to release page + repo.

## Phase 2 — System76 / COSMIC community (the right spots)

PREPARED — execute from RUNBOOK.md §4-6:
1. [x] cosmic-utils PR entry drafted, `applets.ron` format verified from live file (drafts.md §5).
2. [x] cosmic-utils Discord ping drafted (drafts.md §4).
3. [x] r/pop_os post drafted (drafts.md §6).
4. [x] X post variants drafted, lengths verified ≤280 (drafts.md §2).
- Note: "This Week in COSMIC" is NOT running (open feature request pop-os/cosmic-epoch#3110,
  Feb 2026). Don't wait for it.
- After listing: the system76.com/cosmic/community + COSMIC Store "Made by you"
  sections feature cosmic-utils projects — listing first, then ask politely.

## Phase 3 — Flathub (blockers first, heavier track) — PREPARED, NOT EXECUTED

See `flathub_prep.md` + `flathub/de.vigilantesystems.GitHUD.yml` (template):
1. [x] Rename checklist written (app-id com.system76.* is protected — "must be hosted
       in the pop-os organization", docs.flathub.org requirements). New ID:
       `de.vigilantesystems.GitHUD`. Config path ripple documented.
2. [x] Domain verification steps documented (DNS TXT `_flathub.vigilantesystems.de`
       or well-known token file).
3. [x] Manifest template prepared (git source, `--filesystem=home`).
4. [x] Known gap documented: Rust deps need flatpak-cargo-generator vendoring
       (`cargo --offline fetch` won't work on the Flathub buildbot).
- [ ] Execute the rename + submission as its own track after the launch.

## Phase 4 — X + YouTube

- [x] Drafts ready (drafts.md §2 + §3). Post B (agent angle) is the differentiator.
- [ ] Record HUD GIF (runbook §3) and the 60-90s Short (drafts.md §3 beats).

## Verified sources

- Flathub requirements + protected prefixes: docs.flathub.org/docs/for-app-authors/requirements
- Verification methods (DNS TXT / well-known): docs.flathub.org/docs/for-app-authors/verification
- Project collection PR flow: github.com/cosmic-utils/cosmic-project-collection
- Community page: system76.com/cosmic/community · Store: system76.com/cosmic/apps
- TWIC dead: github.com/pop-os/cosmic-epoch/issues/3110 · r/pop_os active (Aug 2026 thread)
