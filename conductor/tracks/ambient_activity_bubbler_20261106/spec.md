# Specification: Ambient Activity Bubbler and External Client Dispatch

## Context
Instead of a heavy full-blown Git graph on the desktop wallpaper, user requests an ambient, glanceable "Git Weather" interface. The HUD should display a lightweight status indicator where recent commits "bubble out" when AI agents or developers work, and clicking on a repository or commit opens the user's preferred external Git client.

## Functional Requirements
1. **Calm Activity Bubbler Widget**:
   * Replace dense commit DAG on desktop HUD with an ambient, minimalist activity pill.
   * State 1: **Resting Idle**: Semi-translucent compact badge (0.25 opacity) showing repo name, branch, and dirty status.
   * State 2: **Active Commit / Bubble**: When watcher detects a new commit, a message bubble animates into view (translates upward 12px, fades to 1.0 opacity, dwells for 8 seconds, then fades back to resting opacity).
   * Displays:
     * Compact agent pill (`[Claude]`, `[Antigravity]`, `[Dev]`).
     * Truncated commit subject (max 35 chars).
     * Time recency (`now`, `2m`, `1h`).
2. **Ambient Pulse / Activity Glow**:
   * Subtle breathing cyan/teal glow when uncommitted changes are present or commit was made within the last 5 minutes.
   * Zero idle CPU: static rendering cached when inactive.
3. **External Client Launcher**:
   * Clicking a repository entry in the applet popup or HUD widget dispatches a detached child process:
     ```rust
     std::process::Command::new(&client_cmd)
         .current_dir(&repo_path)
         .spawn()
     ```
   * Falls back to `xdg-open .` if the configured tool is not installed.
