# Product Definition: cosmic-applet-git-hud

## Initial Concept
Event-driven Git activity monitor for the COSMIC desktop (Pop!_OS / Wayland). It is a desktop application: one background process owns a click-through HUD, a status-area tray icon, and a settings window.

## Vision & Problem Statement
Developers frequently lose situational awareness of git branches, uncommitted changes, active rebases, and parallel agent worktrees while coding. Existing Git GUIs are heavy, intrusive window-based applications or require manual polling that drains CPU and battery.

`cosmic-applet-git-hud` shows recent git activity on the desktop wallpaper layer. The tray icon opens settings. The process does not poll and does not take focus.

## Target Audience
- Developers running Pop!_OS and COSMIC desktop environment.
- Multi-repo, multi-worktree, and AI-agent pair-programming workflows where branches move rapidly.
- Users who demand zero idle CPU consumption and native Wayland performance.

## Key Capabilities
1. **Zero-Polling Git Monitoring**: Uses `notify` on specific git internal paths (`.git/refs/`, `.git/HEAD`, `.git/index`, `.git/worktrees/`) for instant reaction with zero idle CPU wakeups.
2. **Deterministic DAG Swimlane Layout**: Compact graph layout algorithm ordering commits chronologically and allocating lanes for straight, fork, and merge edges.
3. **Ghost Node for Dirty Working Trees**: Renders a pulsating ghost node at row -1 above HEAD when uncommitted or unstaged changes exist.
4. **Agent Badge Extraction**: Automatically parses `Co-authored-by:` and `Agent:` trailers or branch naming patterns to visually flag AI-agent commits.
5. **Multi-Surface COSMIC Application**:
   - **Status-area tray**: StatusNotifierItem. Left-click toggles settings. The menu opens settings or quits.
   - **Settings window**: Centered application window, opened from the tray, the launcher, or `--settings`.
   - **Wayland Desktop HUD**: Layer-shell surface (`Layer::Bottom`) with transparent background, empty input region for mouse click-through, and inactivity dimming.
