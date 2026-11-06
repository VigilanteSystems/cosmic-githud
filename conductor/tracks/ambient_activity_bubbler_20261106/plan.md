# Implementation Plan: Ambient Activity Bubbler and External Client Dispatch

## Phase 1: External Client Launcher & Activity State Model
- [x] Task: Implement external Git client process dispatcher <!-- skills: rust-master, security-and-hardening -->
    - [x] Add `launch_git_client(cmd: &str, path: &Path)` with graceful fallback to `xdg-open`
    - [x] Add unit test verifying process command construction and fallback logic
- [x] Task: Model bubble lifecycle and temporal recency in state <!-- skills: api-and-interface-design, rust-engineer -->
    - [x] Track recent commit events with arrival timestamp and decay window
- [x] Task: Conductor - User Manual Verification 'Phase 1: External Client Launcher & Activity State Model' (Protocol in workflow.md)

## Phase 2: Ambient Bubbler & Glow Widget
- [x] Task: Build minimal Activity Bubbler widget for HUD surface <!-- skills: senior-frontend, antigravity-design-expert -->
    - [x] Render compact pill with agent badge, subject line, and recency
    - [x] Implement smooth fade and displacement decay based on elapsed seconds
- [x] Task: Integrate click interaction to launch external client from popup and HUD <!-- skills: senior-frontend, rust-master -->
- [x] Task: Verify test suite and clippy clean <!-- skills: code-quality, verification-before-completion -->
- [x] Task: Conductor - User Manual Verification 'Phase 2: Ambient Bubbler & Glow Widget' (Protocol in workflow.md)
