# Plan: Narrow Flatpak filesystem permissions

## Target scope

- `packaging/flatpak/de.vigilantesystems.cosmic-githud.yaml`
- `README.md` / `ARCHITECTURE.md` / packaging docs as needed

## Phases

### Phase 1 — Permission reduction
- [ ] Task: Audit required filesystem access (repo watch paths, config, icons/resources) and replace `--filesystem=host` with least-privilege defaults. <!-- skills: security-reviewer, devops-engineer -->
- [ ] Task: Adjust finish-args for any additional portals/talk-names only if required. <!-- skills: devops-engineer -->

### Phase 2 — Documentation & verification
- [ ] Task: Document Flatpak filesystem behavior and override instructions for non-home repos. <!-- skills: tech-copywriter -->
- [ ] Task: Conductor - User Manual Verification (Flatpak build/run if environment available; otherwise manifest lint/review and doc check).

## Verification

Manifest review; `flatpak-builder` build if available; docs accurate.
