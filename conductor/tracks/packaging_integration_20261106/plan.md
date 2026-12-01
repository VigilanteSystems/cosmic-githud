# Implementation Plan: Desktop Integration and Packaging (Task 6)

## Phase 1: Desktop Entry & Asset Setup
- [x] Task: Create COSMIC applet desktop entry and metadata files <!-- skills: rust-master, senior-frontend -->
    - [x] Create `resources/de.vigilantesystems.cosmic-githud.desktop`
    - [x] Add applet icon SVG asset
- [x] Task: Create `Justfile` or `Makefile` for automated build & install <!-- skills: ci-cd-and-automation, rust-engineer -->
- [x] Task: Conductor - User Manual Verification 'Phase 1: Desktop Entry & Asset Setup' (Protocol in workflow.md)

## Phase 2: Verification & Test Suite Hardening
- [x] Task: Add integration test verifying end-to-end watcher to DAG layout flow <!-- skills: test-driven-development, rust-master -->
- [x] Task: Run clippy and format checks across entire repository <!-- skills: code-quality, verification-before-completion -->
    - [x] Run `cargo clippy --all-targets -- -D warnings`
    - [x] Run `cargo fmt --check`
- [x] Task: Conductor - User Manual Verification 'Phase 2: Verification & Test Suite Hardening' (Protocol in workflow.md)
