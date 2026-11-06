#![forbid(unsafe_code)]

use std::process::Command;
use std::time::Duration;

use cosmic_applet_git_hud::git_backend::spawn_repo_pipeline;
use cosmic_applet_git_hud::git_backend::RepoUpdate;

#[tokio::test]
async fn test_end_to_end_git_monitoring_pipeline() {
    let temp_dir = tempfile::tempdir().expect("create tempdir");
    let path = temp_dir.path().to_path_buf();

    // 1. Initialize git repo
    Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(&path)
        .output()
        .expect("git init");

    Command::new("git")
        .args(["config", "user.name", "E2E Test"])
        .current_dir(&path)
        .output()
        .expect("git config user");

    Command::new("git")
        .args(["config", "user.email", "e2e@example.com"])
        .current_dir(&path)
        .output()
        .expect("git config email");

    // 2. Commit 1
    std::fs::write(path.join("file1.txt"), "hello").expect("write file1");
    Command::new("git")
        .args(["add", "file1.txt"])
        .current_dir(&path)
        .output()
        .expect("git add");
    Command::new("git")
        .args(["commit", "-m", "initial commit\n\nAgent: AutoAgent"])
        .current_dir(&path)
        .output()
        .expect("git commit");

    // 3. Connect watcher pipeline
    let (tx, mut rx) = tokio::sync::mpsc::channel::<RepoUpdate>(16);
    let _watcher = spawn_repo_pipeline(path.clone(), 10, tx).expect("spawn pipeline");

    // 4. Initial update verification
    let initial = tokio::time::timeout(Duration::from_secs(3), rx.recv())
        .await
        .expect("receive initial update")
        .expect("initial Some");

    assert_eq!(initial.repo_path, path);
    assert_eq!(initial.layout.nodes.len(), 1);
    assert_eq!(
        initial.layout.nodes[0].commit.agent_badge,
        Some("AutoAgent".to_string())
    );
    assert!(!initial.layout.has_uncommitted_changes);

    // 5. Modify file to cause uncommitted changes
    std::fs::write(path.join("file1.txt"), "hello world modified").expect("modify file1");
    Command::new("git")
        .args(["add", "file1.txt"])
        .current_dir(&path)
        .output()
        .expect("git add");

    // 6. Next update verification
    let updated = tokio::time::timeout(Duration::from_secs(3), rx.recv())
        .await
        .expect("receive update after dirty state")
        .expect("updated Some");

    assert_eq!(updated.repo_path, path);
    assert!(
        updated.layout.has_uncommitted_changes,
        "layout must flag uncommitted changes"
    );
}
