# Implementation Plan: Per-Repo Backdrop Visibility

## Phase 1: Resolution
- [x] Task: resolve_repo_background uses per-repo tint with fully opaque (1.0); global fallback otherwise <!-- skills: rust-engineer, test-driven-development -->
- [x] Task: Unit tests for tint/opacity precedence <!-- skills: test-driven-development -->

## Phase 2: Verify
- [x] Task: cargo test + clippy -D warnings; visual check per-repo bubbles tinted
