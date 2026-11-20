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

- [ ] Publish Release notes (drafts.md §1) with a HUD GIF (record: agent commits
      landing live — the strongest visual).
- [ ] Existing `images/screenshots/settings.png` + `color-picker.png` for the release page.

## Phase 2 — System76 / COSMIC community (the right spots)

1. [ ] PR to `cosmic-utils/cosmic-project-collection` → `applets.ron`
       (verified how-to in their README). Sits next to GitWork (GitHub notifications
       applet). This is THE community directory.
2. [ ] Share in cosmic-utils Discord ("App Dev Community", linked from
       system76.com/cosmic/community).
3. [ ] Post to r/pop_os (active; OSS tools welcome).
4. [ ] X post variant C tagging @System76 (bonus; don't expect a reply).
- Note: "This Week in COSMIC" is NOT running (open feature request pop-os/cosmic-epoch#3110,
  Feb 2026). Don't wait for it.
- After listing: the system76.com/cosmic/community + COSMIC Store "Made by you"
  sections feature cosmic-utils projects — listing first, then ask politely.

## Phase 3 — Flathub (blockers first, heavier track)

1. [ ] RENAME app-id: `com.system76.*` is a protected prefix — "must be hosted in the
       pop-os organization" (docs.flathub.org/docs/for-app-authors/requirements).
       New ID: `de.vigilantesystems.GitHUD`.
       Ripple: desktop file, metainfo ID, icon names, cosmic-config path
       (`~/.config/cosmic/<app-id>/v1/config`), tray icon name, install.sh. Plan a
       small migration track; decide whether old configs migrate or reset.
2. [ ] Verify domain: DNS TXT `_flathub.vigilantesystems.de` or token at
       `https://vigilantesystems.de/.well-known/org.flathub.VerifiedApps.txt`.
3. [ ] Manifest: must live top-level named after app-id, source must be git/archive
       (`type: dir` is local-only), submit via flathub/flathub GitHub PR.
       Justify or narrow `--filesystem=host` (try `--filesystem=home` first).
4. [ ] Payoff: Flathub listing = visible in COSMIC Store directly
       (system76.com/cosmic/apps: store indexes Flathub).

## Phase 4 — X + YouTube

- [ ] X: drafts.md §2 — post B (agent angle) is the differentiator; attach GIF.
- [ ] YouTube Short: drafts.md §3 — record 60-90s HUD demo while agents commit.

## Verified sources

- Flathub requirements + protected prefixes: docs.flathub.org/docs/for-app-authors/requirements
- Verification methods (DNS TXT / well-known): docs.flathub.org/docs/for-app-authors/verification
- Project collection PR flow: github.com/cosmic-utils/cosmic-project-collection
- Community page: system76.com/cosmic/community · Store: system76.com/cosmic/apps
- TWIC dead: github.com/pop-os/cosmic-epoch/issues/3110 · r/pop_os active (Aug 2026 thread)
