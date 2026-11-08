# Specification: Versioning System + About Version Card

## Research
- **SemVer 2.0.0**: `MAJOR.MINOR.PATCH`; MAJOR = incompatible, MINOR = backwards-
  compatible feature, PATCH = backwards-compatible fix. Pre-release suffix
  (`-alpha.1`), build metadata (`+sha`). Version `0.y.z` = initial development.
- **Git tags**: canonical release marker `v<version>` (e.g. `v1.23.42`).
  `Cargo.toml` `version` is the source of truth; tags mirror it.
- **Automation**: release-plz derives the next version from Conventional
  Commits, updates CHANGELOG, and creates the tag. For non-published apps use
  `git_only = true` (tags-based version detection, no `cargo publish`).
- **Flatpak**: AppStream metainfo `<releases><release version="x.y.z"
  date="..."/></releases>` is the canonical packaged version; AppStream/Flathub
  consume it. The sandbox exposes `/.flatpak-info` and `FLATPAK_ID`.
- Build-time embed: `git describe --tags --always --dirty` via `build.rs` →
  `GITHUD_CODE_VERSION`.

## Requirements
1. `build.rs` embeds the code version; `Cargo.toml` version is the app version.
2. `release-plz.toml` with single tag `v{{ version }}`, git-only mode.
3. AppStream metainfo with a `<releases>` entry; Flatpak manifest installs it.
4. About: second card below the main card titled "Version" showing:
   - Version (package version)
   - Code version (git describe)
   - Flatpak version (only when running inside Flatpak; from metainfo
     `<release version>`, else the branch from `/.flatpak-info`).
5. Local annotated tag `v0.1.0` (not pushed).

## Non-goals
- CI workflow wiring (documented only).
