# Flathub prep — de.vigilantesystems.cosmic-githud

Status: PREPARED, NOT EXECUTED. Do this after the public launch (RUNBOOK step 8).
The `com.system76.*` app-id is a protected Flathub prefix: "The project must be hosted
in the pop-os organization on GitHub" (docs.flathub.org/docs/for-app-authors/requirements).

## 1. App-id rename checklist (one small track)

- [ ] `resources/de.vigilantesystems.cosmic-githud.desktop` → `de.vigilantesystems.cosmic-githud.desktop`
- [ ] `resources/de.vigilantesystems.cosmic-githud.metainfo.xml` → new id + launchable + filename
- [ ] Icons: `resources/icons/hicolor/*/apps/de.vigilantesystems.cosmic-githud*.png` + `scripts/generate_icons.py`
- [ ] Tray icon name in `src/tray.rs` (ksni icon path)
- [ ] cosmic-config app id in `src/main.rs`/`src/config.rs` → config path becomes
      `~/.config/cosmic/de.vigilantesystems.cosmic-githud/v1/config`
      (decide: migrate old config or let it reset — README + release notes must say)
- [ ] `Makefile`, `Justfile`, `scripts/install.sh`, `README.md`, flatpak manifest filenames
- [ ] Binary name may stay `cosmic-githud` (no need to rename)

## 2. Domain verification (you own vigilantesystems.de)

After first submission, in the Flathub Developer Portal either:
- DNS: TXT record `_flathub.vigilantesystems.de` = verification token, or
- Website: token line in `https://vigilantesystems.de/.well-known/org.flathub.VerifiedApps.txt`

## 3. Manifest

Template in this folder: `de.vigilantesystems.cosmic-githud.yml`. Key changes vs the current
packaging/flatpak manifest:
- `app-id: de.vigilantesystems.cosmic-githud`
- source `type: git` pointing at the repo + tag (Flathub cannot use local `type: dir`)
- `--filesystem=home` instead of `--filesystem=host` (broad static permissions must be
  justified in review; start narrow)

## 4. Known gap: Rust dependency vendoring

The current manifest's `cargo --offline fetch` works locally but NOT on the Flathub
buildbot — Rust submissions need vendored sources:
- Run `flatpak-cargo-generator.py` (from flatpak-builder-tools) on Cargo.lock →
  `cargo-sources.json`, declare it in the manifest sources, then `cargo build --offline`
  uses the vendored crates.

## 5. Submission

1. Connect GitHub account on flathub.org, enable 2FA.
2. Fork `flathub/flathub`, add `de.vigilantesystems.cosmic-githud.yml` + `cargo-sources.json`.
3. Open a "New App" submission PR. Reviewers check: metainfo validation (developer tag,
   screenshots, releases — all present now), permission rationale, test build.
4. Renames of the ID later are "reviewed conservatively" — get the ID right first time.
