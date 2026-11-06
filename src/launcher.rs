//! External git client detector and launcher.
//!
//! Discovers installed Git GUI clients (GitButler, GitHub Desktop, GitKraken,
//! Sublime Merge, VS Code, Gitg, Lazygit) both natively on PATH and via Flatpak.
//! Launches chosen client without unwanted file-manager directory fallbacks.

#![forbid(unsafe_code)]

use std::path::Path;
use std::process::{Child, Command};

/// Known Git client candidate with availability status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitClientCandidate {
    pub id: &'static str,
    pub name: &'static str,
    pub command: String,
    pub is_available: bool,
}

/// Check if a binary or flatpak application is available on the host system.
#[must_use]
pub fn is_executable_available(bin: &str) -> bool {
    // Check standard PATH
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let full = dir.join(bin);
            if full.is_file() {
                return true;
            }
        }
    }

    // Check Flatpak export paths (user and system)
    let home = std::env::var("HOME").unwrap_or_default();
    let flatpak_paths = [
        format!("{home}/.local/share/flatpak/exports/bin/{bin}"),
        format!("/var/lib/flatpak/exports/bin/{bin}"),
    ];
    for p in &flatpak_paths {
        if Path::new(p).exists() {
            return true;
        }
    }

    false
}

/// Detect installed git clients on the system.
#[must_use]
pub fn detect_git_clients() -> Vec<GitClientCandidate> {
    let mut candidates = Vec::new();

    // 1. GitButler
    let gitbutler_avail =
        is_executable_available("gitbutler") || is_executable_available("com.gitbutler.gitbutler");
    let gitbutler_cmd = if is_executable_available("com.gitbutler.gitbutler") {
        "flatpak run com.gitbutler.gitbutler".to_string()
    } else {
        "gitbutler".to_string()
    };
    candidates.push(GitClientCandidate {
        id: "gitbutler",
        name: "GitButler",
        command: gitbutler_cmd,
        is_available: gitbutler_avail,
    });

    // 2. GitHub Desktop
    let gh_desktop_avail = is_executable_available("github-desktop")
        || is_executable_available("io.github.shiftey.Desktop");
    let gh_desktop_cmd = if is_executable_available("io.github.shiftey.Desktop") {
        "flatpak run io.github.shiftey.Desktop".to_string()
    } else {
        "github-desktop".to_string()
    };
    candidates.push(GitClientCandidate {
        id: "github-desktop",
        name: "GitHub Desktop",
        command: gh_desktop_cmd,
        is_available: gh_desktop_avail,
    });

    // 3. GitKraken
    let kraken_avail =
        is_executable_available("gitkraken") || is_executable_available("com.axosoft.GitKraken");
    let kraken_cmd = if is_executable_available("com.axosoft.GitKraken") {
        "flatpak run com.axosoft.GitKraken".to_string()
    } else {
        "gitkraken".to_string()
    };
    candidates.push(GitClientCandidate {
        id: "gitkraken",
        name: "GitKraken",
        command: kraken_cmd,
        is_available: kraken_avail,
    });

    // 4. Sublime Merge
    let smerge_avail = is_executable_available("smerge")
        || is_executable_available("sublime_merge")
        || is_executable_available("com.sublimemerge.App");
    let smerge_cmd = if is_executable_available("com.sublimemerge.App") {
        "flatpak run com.sublimemerge.App".to_string()
    } else if is_executable_available("smerge") {
        "smerge".to_string()
    } else {
        "sublime_merge".to_string()
    };
    candidates.push(GitClientCandidate {
        id: "sublime-merge",
        name: "Sublime Merge",
        command: smerge_cmd,
        is_available: smerge_avail,
    });

    // 5. VS Code
    let vscode_avail =
        is_executable_available("code") || is_executable_available("com.visualstudio.code");
    let vscode_cmd = if is_executable_available("com.visualstudio.code") {
        "flatpak run com.visualstudio.code".to_string()
    } else {
        "code".to_string()
    };
    candidates.push(GitClientCandidate {
        id: "vscode",
        name: "VS Code",
        command: vscode_cmd,
        is_available: vscode_avail,
    });

    // 6. Gitg
    let gitg_avail = is_executable_available("gitg") || is_executable_available("org.gnome.Gitg");
    let gitg_cmd = if is_executable_available("org.gnome.Gitg") {
        "flatpak run org.gnome.Gitg".to_string()
    } else {
        "gitg".to_string()
    };
    candidates.push(GitClientCandidate {
        id: "gitg",
        name: "Gitg",
        command: gitg_cmd,
        is_available: gitg_avail,
    });

    // 7. Lazygit
    let lazygit_avail = is_executable_available("lazygit");
    candidates.push(GitClientCandidate {
        id: "lazygit",
        name: "Lazygit",
        command: "lazygit".to_string(),
        is_available: lazygit_avail,
    });

    candidates
}

/// Resolve user command string into concrete executable and args.
#[must_use]
pub fn resolve_git_command(raw_cmd: Option<&str>) -> Option<Vec<String>> {
    let trimmed = raw_cmd.map(str::trim).filter(|s| !s.is_empty());

    match trimmed {
        Some("gitbutler") => {
            if is_executable_available("com.gitbutler.gitbutler") {
                Some(vec![
                    "flatpak".into(),
                    "run".into(),
                    "com.gitbutler.gitbutler".into(),
                ])
            } else {
                Some(vec!["gitbutler".into()])
            }
        }
        Some("github-desktop") => {
            if is_executable_available("io.github.shiftey.Desktop") {
                Some(vec![
                    "flatpak".into(),
                    "run".into(),
                    "io.github.shiftey.Desktop".into(),
                ])
            } else {
                Some(vec!["github-desktop".into()])
            }
        }
        Some(cmd_str) => {
            let parts: Vec<String> = cmd_str
                .split_whitespace()
                .map(std::string::ToString::to_string)
                .collect();
            if parts.is_empty() {
                None
            } else {
                Some(parts)
            }
        }
        None => {
            // Auto-detect first available client
            detect_git_clients()
                .into_iter()
                .find(|c| c.is_available)
                .map(|c| {
                    c.command
                        .split_whitespace()
                        .map(std::string::ToString::to_string)
                        .collect()
                })
        }
    }
}

/// Launch configured git client in the given repository path.
///
/// Returns `Ok(Child)` on successful process start, or `Err(String)` describing the failure.
/// Will NEVER open directory folders or fall back to file managers.
pub fn launch_git_client(cmd: Option<&str>, repo_path: &Path) -> Result<Child, String> {
    let resolved = resolve_git_command(cmd).ok_or_else(|| {
        "No Git client configured and no supported Git client detected on system.".to_string()
    })?;

    let (program, args) = resolved
        .split_first()
        .ok_or_else(|| "Empty Git client command configured.".to_string())?;

    let mut command = Command::new(program);
    command.args(args);
    command.arg(repo_path);
    command.current_dir(repo_path);

    command.spawn().map_err(|err| {
        format!("Failed to execute Git client '{program}': {err}. Ensure the client application is installed.")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_candidates_without_panic() {
        let clients = detect_git_clients();
        assert!(!clients.is_empty());
        assert!(clients.iter().any(|c| c.id == "gitbutler"));
    }

    #[test]
    fn resolves_gitbutler_to_flatpak_or_native() {
        let resolved = resolve_git_command(Some("gitbutler")).expect("should resolve");
        assert!(!resolved.is_empty());
    }

    #[test]
    fn refuses_nonexistent_command_without_falling_back_to_folder() {
        let repo = Path::new("/tmp");
        let result = launch_git_client(Some("non_existent_binary_xyz_987"), repo);
        assert!(result.is_err());
        let err_msg = result.unwrap_err();
        assert!(err_msg.contains("non_existent_binary_xyz_987"));
        assert!(err_msg.contains("Failed to execute"));
    }
}
