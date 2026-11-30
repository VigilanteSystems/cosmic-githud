//! Autostart detection and configuration for Cosmic GitHUD.
//!
//! Checks whether the systemd user service `cosmic-applet-git-hud` is enabled,
//! or whether `~/.config/autostart/cosmic-applet-git-hud.desktop` exists.
//! Toggling updates both mechanisms for consistency across desktop environments.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::Command;

/// Return path to `~/.config/autostart/cosmic-applet-git-hud.desktop`.
#[must_use]
pub fn autostart_desktop_path() -> Option<PathBuf> {
    if let Ok(config_home) = std::env::var("XDG_CONFIG_HOME") {
        if !config_home.trim().is_empty() {
            return Some(
                PathBuf::from(config_home)
                    .join("autostart")
                    .join("cosmic-applet-git-hud.desktop"),
            );
        }
    }
    std::env::var("HOME").ok().map(|home| {
        PathBuf::from(home)
            .join(".config")
            .join("autostart")
            .join("cosmic-applet-git-hud.desktop")
    })
}

/// Check if autostart is currently enabled.
#[must_use]
pub fn is_autostart_enabled() -> bool {
    // 1. Check systemd user service status
    if let Ok(output) = Command::new("systemctl")
        .args(["--user", "is-enabled", "cosmic-applet-git-hud"])
        .output()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.trim() == "enabled" {
            return true;
        }
    }

    // 2. Check XDG autostart desktop file
    if let Some(path) = autostart_desktop_path() {
        if path.exists() {
            return true;
        }
    }

    false
}

/// Set autostart enabled or disabled.
pub fn set_autostart_enabled(enable: bool) -> Result<(), String> {
    if enable {
        // Enable systemd service if available
        let _ = Command::new("systemctl")
            .args(["--user", "enable", "cosmic-applet-git-hud"])
            .output();

        // Also write ~/.config/autostart desktop entry as fallback
        if let Some(path) = autostart_desktop_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let desktop_content = "[Desktop Entry]\n\
                Name=Cosmic GitHUD\n\
                GenericName=Git Activity Monitor\n\
                Comment=Ambient Git activity monitor for COSMIC Desktop HUD and Status Area\n\
                Exec=cosmic-applet-git-hud --daemon\n\
                Icon=com.system76.CosmicAppletGitHud\n\
                Terminal=false\n\
                Type=Application\n\
                StartupNotify=false\n\
                Categories=COSMIC;Utility;Development;\n\
                Keywords=git;hud;activity;commits;cosmic;status;\n\
                X-GNOME-Autostart-Delay=2\n";
            let _ = std::fs::write(&path, desktop_content);
        }
    } else {
        // Disable systemd service
        let _ = Command::new("systemctl")
            .args(["--user", "disable", "cosmic-applet-git-hud"])
            .output();

        // Remove ~/.config/autostart desktop entry
        if let Some(path) = autostart_desktop_path() {
            let _ = std::fs::remove_file(&path);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_desktop_path_resolves() {
        let p = autostart_desktop_path();
        assert!(p.is_some());
        let path = p.unwrap();
        assert!(path.ends_with("autostart/cosmic-applet-git-hud.desktop"));
    }
}
