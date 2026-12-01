//! `cosmic_config` definitions for [`crate::model::GitHudConfig`].
//!
//! Task 3: load and store the watched-repo list. `GitHudConfig::default()`
//! leaves `max_commits_hud` at 0; a newly created config uses 8.

#![forbid(unsafe_code)]

use cosmic::cosmic_config::{self, Config, ConfigGet, ConfigSet};

use crate::model::GitHudConfig;

pub const APP_ID: &str = "de.vigilantesystems.cosmic-githud";
/// Earlier ids. The newest previous id is tried first.
const LEGACY_APP_IDS: &[&str] = &[
    "de.vigilantesystems.GitHUD",
    "com.system76.CosmicAppletGitHud",
];
pub const CONFIG_VERSION: u64 = 1;
pub const DEFAULT_MAX_COMMITS_HUD: usize = 8;

fn cosmic_config_dir() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    Some(base.join("cosmic"))
}

/// Copy `v1/` from the old app id when the new id has no config yet.
fn migrate_legacy_config() {
    let Some(root) = cosmic_config_dir() else {
        return;
    };
    let new_dir = root.join(APP_ID).join(format!("v{CONFIG_VERSION}"));
    if new_dir.join("config").exists() {
        return;
    }
    let Some(old_dir) = LEGACY_APP_IDS
        .iter()
        .map(|id| root.join(id).join(format!("v{CONFIG_VERSION}")))
        .find(|dir| dir.join("config").exists())
    else {
        return;
    };
    if std::fs::create_dir_all(&new_dir).is_err() {
        return;
    }
    if let Ok(entries) = std::fs::read_dir(&old_dir) {
        for entry in entries.flatten() {
            let dest = new_dir.join(entry.file_name());
            if dest.exists() {
                continue;
            }
            let _ = std::fs::copy(entry.path(), dest);
        }
    }
}

/// Open the COSMIC configuration handle for this application.
pub fn open_config() -> Result<Config, cosmic_config::Error> {
    Config::new(APP_ID, CONFIG_VERSION)
}

/// Load the application configuration, applying `max_commits_hud = 8` if newly created.
pub fn load_config() -> GitHudConfig {
    migrate_legacy_config();
    let mut cfg = if let Ok(config) = open_config() {
        config.get::<GitHudConfig>("config").unwrap_or_default()
    } else {
        GitHudConfig::default()
    };

    if cfg.max_commits_hud == 0 {
        cfg.max_commits_hud = DEFAULT_MAX_COMMITS_HUD;
    }
    cfg
}

/// Save the application configuration.
pub fn save_config(cfg: &GitHudConfig) -> Result<(), cosmic_config::Error> {
    let handle = open_config()?;
    handle.set("config", cfg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::HudPosition;
    use crate::model::WatchedRepo;
    use std::path::PathBuf;

    #[test]
    fn default_config_sets_eight_commits() {
        let mut cfg = GitHudConfig::default();
        if cfg.max_commits_hud == 0 {
            cfg.max_commits_hud = DEFAULT_MAX_COMMITS_HUD;
        }
        assert_eq!(cfg.max_commits_hud, 8);
        assert_eq!(cfg.position, HudPosition::TopRight);
        assert_eq!(cfg.hud_bg_opacity, None);
        assert_eq!(cfg.hud_repo_ttl_secs, None);
        assert_eq!(cfg.bubble_size, crate::model::BubbleSize::Medium);
        assert!(cfg.bubble_age_shrink);
        assert!(!cfg.hud_show_repo_name);
        assert!(cfg.repos.is_empty());
    }

    #[test]
    fn serialize_and_deserialize_config_roundtrip() {
        let original = GitHudConfig {
            repos: vec![WatchedRepo {
                name: "test-repo".to_string(),
                path: PathBuf::from("/tmp/test-repo"),
                show_on_hud: true,
                color: Some("#4ade80".to_string()),
                bg_color: None,
                bg_opacity: None,
            }],
            max_commits_hud: 12,
            position: HudPosition::BottomLeft,
            color_commit_text: true,
            hud_bubble_bg: true,
            hud_bg_color: Some("#14141e".to_string()),
            hud_bg_opacity: Some(0.72),
            hud_repo_ttl_secs: Some(86_400),
            bubble_size: crate::model::BubbleSize::Large,
            bubble_age_shrink: false,
            hud_show_repo_name: true,
        };

        let ron_str = ron::to_string(&original).expect("serialize");
        let deserialized: GitHudConfig = ron::from_str(&ron_str).expect("deserialize");
        assert_eq!(original, deserialized);
    }

    #[test]
    fn deserializes_legacy_config_without_new_fields() {
        let legacy_ron = "(repos: [], max_commits_hud: 8)";
        let deserialized: GitHudConfig = ron::from_str(legacy_ron).expect("legacy ron deserialize");
        assert_eq!(deserialized.position, HudPosition::TopRight);
        assert_eq!(deserialized.max_commits_hud, 8);
        assert_eq!(deserialized.hud_bg_opacity, None);
        assert_eq!(deserialized.hud_repo_ttl_secs, None);
        assert_eq!(deserialized.bubble_size, crate::model::BubbleSize::Medium);
        assert!(deserialized.bubble_age_shrink);
        assert!(!deserialized.hud_show_repo_name);
    }
}
