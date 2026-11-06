# Implementation Plan: Desktop Integration and Packaging (Task 6)

## Phase 1: Desktop Entry & Asset Setup
- [ ] Task: Create COSMIC applet desktop entry and metadata files <!-- skills: rust-master, senior-frontend -->
    - [ ] Create `resources/com.system76.CosmicAppletGitHud.desktop`
    - [ ] Add applet icon SVG asset
- [ ] Task: Create `Justfile` or `Makefile` for automated build & install <!-- skills: ci-cd-and-automation, rust-engineer -->
- [ ] Task: Conductor - User Manual Verification 'Phase 1: Desktop Entry & Asset Setup' (Protocol in workflow.md)

## Phase 2: Verification & Test Suite Hardening
- [ ] Task: Add integration test verifying end-to-end watcher to DAG layout flow <!-- skills: test-driven-development, rust-master -->
- [ ] Task: Run clippy and format checks across entire repository <!-- skills: code-quality, verification-before-completion -->
    - [ ] Run `cargo clippy --all-targets -- -D warnings`
    - [ ] Run `cargo fmt --check`
- [ ] Task: Conductor - User Manual Verification 'Phase 2: Verification & Test Suite Hardening' (Protocol in workflow.md)
