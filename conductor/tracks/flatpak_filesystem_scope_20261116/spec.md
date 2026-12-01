# Spec: Narrow Flatpak filesystem permissions

## Problem

`packaging/flatpak/de.vigilantesystems.cosmic-githud.yaml` grants `--filesystem=host`, allowing the sandboxed app broad read access to the entire host filesystem. This exceeds least privilege; GitHUD only needs to read/watch git repositories the user configures and access its config/runtime paths.

## Goals

- Reduce default filesystem permissions to the minimum practical set while keeping the app usable for common setups.
- Document any required overrides for repositories outside default paths.
- Keep Flatpak build/install functional.

## Non-goals

- Full portal-based dynamic repo access redesign (large scope) unless trivially achievable.
- Changing non-Flatpak installs.

## Approach (proposed)

- Replace `--filesystem=host` with narrower defaults (e.g. `--filesystem=home` and/or `xdg-config`, `xdg-cache` as needed) informed by actual access patterns (git dirs, config in `~/.config/cosmic/...`, runtime dir provided by sandbox).
- Evaluate if read-only variants suffice for repo watching/reads; ensure write access where truly required (config persistence handled via cosmic-config/portals?).
- Update README/packaging docs with Flatpak permission notes and how to grant extra paths (`flatpak override --filesystem=/path ...`).
- Validate manifest builds conceptually (source/type unchanged).

## Acceptance

- Manifest no longer uses blanket `--filesystem=host` by default (or documents justified exception if impossible).
- Permissions documented; typical home-based repos remain accessible under new defaults.
- No regression to core app behavior described in docs.

## Risks

- Users with repos outside `$HOME` (e.g. `/mnt`, `/srv`) need explicit overrides; must be clearly documented.
