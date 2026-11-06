# Implementation Plan: Ambient Activity Bubbler and External Client Dispatch

## Phase 1: External Client Launcher & Activity State Model
- [ ] Task: Implement external Git client process dispatcher <!-- skills: rust-master, security-and-hardening -->
    - [ ] Add `launch_git_client(cmd: &str, path: &Path)` with graceful fallback to `xdg-open`
    - [ ] Add unit test verifying process command construction and fallback logic
- [ ] Task: Model bubble lifecycle and temporal recency in state <!-- skills: api-and-interface-design, rust-engineer -->
    - [ ] Track recent commit events with arrival timestamp and decay window
- [ ] Task: Conductor - User Manual Verification 'Phase 1: External Client Launcher & Activity State Model' (Protocol in workflow.md)

## Phase 2: Ambient Bubbler & Glow Widget
- [ ] Task: Build minimal Activity Bubbler widget for HUD surface <!-- skills: senior-frontend, antigravity-design-expert -->
    - [ ] Render compact pill with agent badge, subject line, and recency
    - [ ] Implement smooth fade and displacement decay based on elapsed seconds
- [ ] Task: Integrate click interaction to launch external client from popup and HUD <!-- skills: senior-frontend, rust-master -->
- [ ] Task: Verify test suite and clippy clean <!-- skills: code-quality, verification-before-completion -->
- [ ] Task: Conductor - User Manual Verification 'Phase 2: Ambient Bubbler & Glow Widget' (Protocol in workflow.md)
