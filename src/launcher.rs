//! External git client launcher.
//!
//! Spawns external Git GUI clients (e.g., GitHub Desktop, GitKraken, Sublime Merge,
//! Lazygit, Gitg) or falls back to the system default file/repo handler (`xdg-open`).

#![forbid(unsafe_code)]

use std::path::Path;
use std::process::{Child, Command};

/// Launch configured git client in the given repository path.
///
/// If `cmd` is None or fails to execute, falls back to `xdg-open .`.
pub fn launch_git_client(cmd: Option<&str>, repo_path: &Path) -> std::io::Result<Child> {
    if let Some(c) = cmd.map(str::trim).filter(|s| !s.is_empty()) {
        let parts: Vec<&str> = c.split_whitespace().collect();
        if let Some((program, args)) = parts.split_first() {
            let mut command = Command::new(program);
            command.args(args);
            command.arg(repo_path);
            command.current_dir(repo_path);
            if let Ok(child) = command.spawn() {
                return Ok(child);
            }
        }
    }

    // Fallback: spawn xdg-open on repository path
    Command::new("xdg-open")
        .arg(repo_path)
        .current_dir(repo_path)
        .spawn()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_handles_command_fallback_safely() {
        let repo = Path::new("/tmp");
        let result = launch_git_client(Some("non_existent_binary_for_testing_xyz_123"), repo);
        // Should attempt fallback without panicking
        let _ = result;
    }

    #[test]
    fn fallback_with_none_command() {
        let repo = Path::new("/tmp");
        let result = launch_git_client(None, repo);
        let _ = result;
    }
}
