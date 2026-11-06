# Specification: Configurable HUD Positioning and Repository Picker

## Context
User requires full screen positioning control for the desktop HUD (Top-Left, Top-Right, Bottom-Left, Bottom-Right, Center-Left, Center-Right, Top-Center, Bottom-Center, Center), user-configurable external Git client launcher (`git_client_cmd`), and the ability to add and remove repository directories via the applet popup without editing config files manually.

## Functional Requirements
1. **Screen Positioning Engine**:
   - `HudPosition` enum in `model.rs` supporting 9 positions:
     - `TopLeft`, `TopRight`, `BottomLeft`, `BottomRight`
     - `CenterLeft`, `CenterRight`, `TopCenter`, `BottomCenter`, `Center`
   - Map `HudPosition` to Wayland `wlr-layer-shell` `Anchor` bits and appropriate margin offsets in `ui/mod.rs`.
   - Selector dropdown/segmented control in popup settings.
2. **Repository Folder Picker**:
   - Add "+ Add Repository" button to popup view.
   - Triggers native Wayland file folder dialog (or text path entry modal) to select git repository directory.
   - Automatically registers new repository, starts file watcher pipeline, and persists to `cosmic-config`.
   - Remove repository action next to each watched item.
3. **External Client Configuration**:
   - Config field `git_client_cmd: String` (defaults to auto-detection: `github-desktop`, `gitkraken`, `sublime-merge`, `gitg`, `lazygit`, or fallback `xdg-open`).
   - UI input field in popup settings to customize the command template.
