//! Filesystem watcher for git metadata.
//!
//! Task 2: `notify` on `.git/refs/`, `.git/HEAD`, `.git/index`, and
//! `.git/worktrees/`. Events travel on a `tokio::sync::mpsc` channel.
//! The watcher does not poll `git log`.
