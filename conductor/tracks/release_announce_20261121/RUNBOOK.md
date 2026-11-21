# RUNBOOK — Go public & launch GitHUD v0.1.8

Everything is staged. Execute top to bottom. Nothing pushed/announced before you run it.

## 0. Push the prepared commits (I did not push — your call)
```
git push origin main
```
Contains: LICENSE, Cargo license field, metainfo (developer/content-rating/screenshots),
release track docs.

## 1. Make the repo public (the one irreversible-feeling step)
```
gh repo edit VigilanteSystems/cosmic-applet-githud --visibility public --accept-visibility-change-consequences
```

## 2. Verify (2 min, logged-out browser or curl)
- Repo reachable: https://github.com/VigilanteSystems/cosmic-applet-githud
- License badge = GPL-3.0 (GitHub re-detects after push)
- Raw screenshots 200:
  `curl -sI https://raw.githubusercontent.com/VigilanteSystems/cosmic-applet-githud/main/images/screenshots/settings.png | head -1`
- Release page reachable logged-out: https://github.com/VigilanteSystems/cosmic-applet-githud/releases/tag/v0.1.8
  (screenshots already attached as assets)

## 3. X (@vigilantesystems)
- Record 10-20s GIF of the HUD with agent commits landing (drafts.md §3 beats 0-14s).
- Post B first (agent angle), then A (release) next day, C (@System76) after the
  cosmic-utils PR is merged (so the tag isn't empty).
- Optional: swap `images/screenshots/settings.png` placeholder → real HUD shot.

## 4. cosmic-utils PR (the System76/COSMIC community listing)
- Content ready: drafts.md §5 (applets.ron entry + PR title/body).
- `gh` flow: fork cosmic-utils/cosmic-project-collection, add entry to `applets.ron`,
  open PR. Check listing live at https://cosmic-utils.org after merge.

## 5. cosmic-utils Discord ("App Dev Community")
- Paste drafts.md §4 (System76 ping). Linked from system76.com/cosmic/community.

## 6. r/pop_os
- Post ready: drafts.md §6. Attach HUD screenshot or GIF.

## 7. YouTube Short
- Record per drafts.md §3 (60-90s). Upload with prepared title/description.

## 8. Flathub (separate session, after launch dust settles)
- Follow conductor/tracks/release_announce_20261121/flathub_prep.md —
  app-id rename first (com.system76.* is a protected Flathub prefix).
