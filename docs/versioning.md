# Versioning

GitHUD follows [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html):
`MAJOR.MINOR.PATCH`.

- **MAJOR** — incompatible change.
- **MINOR** — new, backwards-compatible functionality.
- **PATCH** — backwards-compatible bug fix.
- Pre-releases use a suffix (`1.2.0-alpha.1`); `0.y.z` is initial development.

## Where the version lives

| Place | Meaning |
|---|---|
| `Cargo.toml` → `version` | Source of truth for the app version. |
| Git tag `v<version>` | Release marker (e.g. `v0.1.0`). |
| `env!("CARGO_PKG_VERSION")` | App version embedded in the binary (About card). |
| `build.rs` → `GITHUD_CODE_VERSION` | `git describe --tags --always --dirty` (About card "Code version"). |
| AppStream `<release version="...">` | Packaged version read from a Flatpak install. |

## Release flow

1. Land changes with Conventional Commit messages (`feat:`, `fix:`, `feat!:`).
2. `release-plz update` bumps `Cargo.toml`, updates `CHANGELOG.md`, and opens a
   release PR (see `release-plz.toml`, `git_only = true`).
3. Merge the release PR → `release-plz release` creates the `v<version>` tag.
4. Update `resources/de.vigilantesystems.cosmic-githud.metainfo.xml` `<releases>`
   to match the tag (Flatpak/AppStream reads this).
5. Tag locally when releasing by hand:
   ```sh
   cargo set-version 1.23.42      # or edit Cargo.toml
   git commit -am "chore(release): v1.23.42"
   git tag -a v1.23.42 -m "GitHUD 1.23.42"
   ```
6. Push the commit and tag (`git push --follow-tags`) when ready.

The About card shows:
- **Version** — `CARGO_PKG_VERSION`
- **Code version** — `git describe` output
- **Flatpak version** — only when running inside a Flatpak sandbox, read from
  the installed metainfo `<release>` (falls back to the sandbox branch).
