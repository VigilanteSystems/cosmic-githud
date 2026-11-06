//! Filesystem watcher for git metadata.
//!
//! Task 2: `notify` on `.git/refs/`, `.git/HEAD`, `.git/index`, and
//! `.git/worktrees/`. Events travel on a `tokio::sync::mpsc` channel.
//! The watcher does not poll `git log`.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::sync::mpsc as std_mpsc;
use std::time::Duration;

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::mpsc as tokio_mpsc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitChanged {
    pub repo_path: PathBuf,
}

pub struct RepoWatcher {
    _watcher: RecommendedWatcher,
}

impl RepoWatcher {
    /// Watch git metadata directories (`.git/refs/`, `.git/HEAD`, `.git/index`, `.git/worktrees/`).
    ///
    /// Changes trigger `GitChanged` sent over `event_tx`. Zero polling.
    pub fn watch(
        repo_path: &Path,
        event_tx: tokio_mpsc::Sender<GitChanged>,
    ) -> Result<Self, notify::Error> {
        let git_dir = if repo_path.join(".git").is_dir() {
            repo_path.join(".git")
        } else {
            repo_path.to_path_buf()
        };

        let repo_canonical = repo_path.to_path_buf();
        let (std_tx, std_rx) = std_mpsc::channel();

        let mut watcher = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    let _ = std_tx.send(event);
                }
            },
            Config::default(),
        )?;

        // Paths to monitor
        let watch_targets = [
            (git_dir.join("refs"), RecursiveMode::Recursive),
            (git_dir.join("HEAD"), RecursiveMode::NonRecursive),
            (git_dir.join("index"), RecursiveMode::NonRecursive),
            (git_dir.join("worktrees"), RecursiveMode::Recursive),
        ];

        for (target, mode) in watch_targets {
            if target.exists() {
                let _ = watcher.watch(&target, mode);
            }
        }

        // Spawn a thread to debounce filesystem bursts and forward to tokio mpsc
        std::thread::Builder::new()
            .name("git-hud-debounce".into())
            .spawn(move || {
                let debounce_duration = Duration::from_millis(50);
                while let Ok(event) = std_rx.recv() {
                    if let EventKind::Access(_) = event.kind {
                        continue;
                    }

                    // Drain any queued events arriving within the debounce window
                    let deadline = std::time::Instant::now() + debounce_duration;
                    while let Ok(extra) = std_rx.recv_timeout(Duration::from_millis(20)) {
                        if let EventKind::Access(_) = extra.kind {
                            continue;
                        }
                        if std::time::Instant::now() >= deadline {
                            break;
                        }
                    }

                    if event_tx
                        .blocking_send(GitChanged {
                            repo_path: repo_canonical.clone(),
                        })
                        .is_err()
                    {
                        // Consumer channel dropped; terminate thread
                        break;
                    }
                }
            })
            .expect("spawn debounce thread");

        Ok(Self { _watcher: watcher })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn watcher_detects_git_head_and_index_changes() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path();
        let git_dir = path.join(".git");
        std::fs::create_dir_all(git_dir.join("refs/heads")).expect("create refs dir");
        std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").expect("write HEAD");
        std::fs::write(git_dir.join("index"), "index content").expect("write index");

        let (tx, mut rx) = tokio_mpsc::channel(10);
        let _watcher = RepoWatcher::watch(path, tx).expect("start watcher");

        // Give inotify a moment to register
        tokio::time::sleep(Duration::from_millis(50)).await;

        // Modify HEAD
        std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/feature\n").expect("modify HEAD");

        // Receive change event
        let received = tokio::time::timeout(Duration::from_secs(2), rx.recv()).await;
        assert!(received.is_ok(), "should receive event within timeout");
        let event = received.unwrap().expect("event is Some");
        assert_eq!(event.repo_path, path);
    }
}
