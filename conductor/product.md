# Product Definition: cosmic-applet-git-hud

## Initial Concept
Event-driven Git DAG visualizer designed natively for the System76 COSMIC desktop environment (Pop!_OS / Wayland). Operates simultaneously as a COSMIC top-bar panel applet and as an ambient, click-through desktop HUD.

## Vision & Problem Statement
Developers frequently lose situational awareness of git branches, uncommitted changes, active rebases, and parallel agent worktrees while coding. Existing Git GUIs are heavy, intrusive window-based applications or require manual polling that drains CPU and battery.

`cosmic-applet-git-hud` provides instant, ambient git branch topology directly on the desktop wallpaper layer or accessible from the COSMIC panel without polling or stealing focus.

## Target Audience
- Developers running Pop!_OS and COSMIC desktop environment.
- Multi-repo, multi-worktree, and AI-agent pair-programming workflows where branches move rapidly.
- Users who demand zero idle CPU consumption and native Wayland performance.

## Key Capabilities
1. **Zero-Polling Git Monitoring**: Uses `notify` on specific git internal paths (`.git/refs/`, `.git/HEAD`, `.git/index`, `.git/worktrees/`) for instant reaction with zero idle CPU wakeups.
2. **Deterministic DAG Swimlane Layout**: Compact graph layout algorithm ordering commits chronologically and allocating lanes for straight, fork, and merge edges.
3. **Ghost Node for Dirty Working Trees**: Renders a pulsating ghost node at row -1 above HEAD when uncommitted or unstaged changes exist.
4. **Agent Badge Extraction**: Automatically parses `Co-authored-by:` and `Agent:` trailers or branch naming patterns to visually flag AI-agent commits.
5. **Multi-Surface COSMIC Architecture**:
   - **Panel Applet Icon**: Top-bar icon with real-time dirty status indicator.
   - **Interactive Popup**: Detailed view with repo switcher, recent commit list, and settings.
   - **Wayland Desktop HUD**: Layer-shell surface (`Layer::Bottom`) with transparent background, empty input region for mouse click-through, and inactivity dimming.
