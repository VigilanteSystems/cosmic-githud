//! Git history, filesystem events, and the swimlane layout.
//!
//! Task 1 owns [`layout`]. Task 2 fills [`parser`] and [`watcher`].

#![forbid(unsafe_code)]

use std::path::PathBuf;
use tokio::sync::mpsc as tokio_mpsc;

use crate::git_backend::layout::compute_layout;
use crate::git_backend::parser::parse_repository;
use crate::git_backend::watcher::{GitChanged, RepoWatcher};
use crate::model::DagLayout;

pub mod layout;
pub mod parser;
pub mod watcher;

#[derive(Clone, Debug)]
pub struct RepoUpdate {
    pub repo_path: PathBuf,
    pub layout: DagLayout,
    pub is_initial: bool,
}

/// Start an event-driven background pipeline for a repository.
///
/// Sends an initial update immediately, then sends fresh updates whenever
/// `notify` detects git filesystem activity. Zero polling.
pub fn spawn_repo_pipeline(
    repo_path: PathBuf,
    max_commits: usize,
    update_tx: tokio_mpsc::Sender<RepoUpdate>,
) -> Result<RepoWatcher, notify::Error> {
    // Initial parse
    if let Ok((commits, is_dirty)) = parse_repository(&repo_path, max_commits) {
        let mut layout = compute_layout(commits);
        layout.has_uncommitted_changes = is_dirty;
        let _ = update_tx.try_send(RepoUpdate {
            repo_path: repo_path.clone(),
            layout,
            is_initial: true,
        });
    }

    let (changed_tx, mut changed_rx) = tokio_mpsc::channel::<GitChanged>(16);
    let watcher = RepoWatcher::watch(&repo_path, changed_tx)?;

    let path_clone = repo_path.clone();
    tokio::spawn(async move {
        while let Some(_event) = changed_rx.recv().await {
            let path = path_clone.clone();
            // Run gix parse in blocking threadpool to keep async runtime unblocked
            let res =
                tokio::task::spawn_blocking(move || parse_repository(&path, max_commits)).await;

            if let Ok(Ok((commits, is_dirty))) = res {
                let mut layout = compute_layout(commits);
                layout.has_uncommitted_changes = is_dirty;
                if update_tx
                    .send(RepoUpdate {
                        repo_path: path_clone.clone(),
                        layout,
                        is_initial: false,
                    })
                    .await
                    .is_err()
                {
                    break;
                }
            }
        }
    });

    Ok(watcher)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn pipeline_emits_initial_update_and_file_change_update() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().to_path_buf();

        std::process::Command::new("git")
            .args(["init", "-b", "main"])
            .current_dir(&path)
            .output()
            .expect("git init");

        std::process::Command::new("git")
            .args(["config", "user.name", "Test"])
            .current_dir(&path)
            .output()
            .expect("git config");
        std::process::Command::new("git")
            .args(["config", "user.email", "test@test.com"])
            .current_dir(&path)
            .output()
            .expect("git config");

        std::fs::write(path.join("README.md"), "# Initial").expect("write file");
        std::process::Command::new("git")
            .args(["add", "README.md"])
            .current_dir(&path)
            .output()
            .expect("git add");
        std::process::Command::new("git")
            .args(["commit", "-m", "initial commit"])
            .current_dir(&path)
            .output()
            .expect("git commit");

        let (update_tx, mut update_rx) = tokio_mpsc::channel(10);
        let _watcher = spawn_repo_pipeline(path.clone(), 10, update_tx).expect("pipeline");

        // First update should arrive
        let initial = tokio::time::timeout(Duration::from_secs(2), update_rx.recv())
            .await
            .expect("initial timeout")
            .expect("initial Some");
        assert_eq!(initial.layout.nodes.len(), 1);
        assert!(!initial.layout.has_uncommitted_changes);
        assert!(initial.is_initial);

        // Edit file to cause dirty status
        std::fs::write(path.join("README.md"), "# Modified").expect("modify");
        // Touch index or add to trigger notify event
        std::process::Command::new("git")
            .args(["add", "README.md"])
            .current_dir(&path)
            .output()
            .expect("git add");

        // Wait for pipeline event
        let next_update = tokio::time::timeout(Duration::from_secs(2), update_rx.recv())
            .await
            .expect("next timeout")
            .expect("next Some");
        assert!(next_update.layout.has_uncommitted_changes);
        assert!(!next_update.is_initial);
    }
}
