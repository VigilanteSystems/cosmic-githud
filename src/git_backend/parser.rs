//! Commit walking and agent-badge detection.
//!
//! Task 2: a `gix` history walk, `Co-authored-by:` / `Agent:` trailers,
//! branch tips, and a dirty check against `.git/index`.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::path::Path;

use crate::model::{CommitId, RawCommit};

#[derive(Debug)]
pub enum ParserError {
    OpenRepo(String),
    Walk(String),
    Head(String),
    Status(String),
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OpenRepo(e) => write!(f, "Failed to open repository: {e}"),
            Self::Walk(e) => write!(f, "Failed to walk commit history: {e}"),
            Self::Head(e) => write!(f, "Failed to resolve HEAD: {e}"),
            Self::Status(e) => write!(f, "Failed to check working tree status: {e}"),
        }
    }
}

impl std::error::Error for ParserError {}

/// Extract an agent badge from commit message trailers or lines.
///
/// Looks for:
/// - `Agent: <name>`
/// - `Co-authored-by: <name> <...>`
#[must_use]
pub fn parse_agent_badge(message: &str) -> Option<String> {
    for line in message.lines().rev() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let lower = trimmed.to_lowercase();
        if let Some(rest) = lower.strip_prefix("agent:") {
            let name = trimmed[trimmed.len() - rest.len()..].trim();
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }

        if let Some(rest) = lower.strip_prefix("co-authored-by:") {
            let full_val = trimmed[trimmed.len() - rest.len()..].trim();
            let name = if let Some(idx) = full_val.find('<') {
                full_val[..idx].trim()
            } else {
                full_val
            };
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }
    None
}

/// Parse commit history and uncommitted changes for a git repository.
pub fn parse_repository(
    repo_path: &Path,
    max_commits: usize,
) -> Result<(Vec<RawCommit>, bool), ParserError> {
    let repo = gix::open(repo_path).map_err(|e| ParserError::OpenRepo(e.to_string()))?;

    // Collect branch tips and map commit hex -> branch names
    let mut branch_map: HashMap<String, Vec<String>> = HashMap::new();
    if let Ok(references) = repo.references() {
        if let Ok(local_branches) = references.local_branches() {
            for branch_ref in local_branches.flatten() {
                let name = branch_ref.name().shorten().to_string();
                if let Some(target) = branch_ref.target().try_id() {
                    branch_map.entry(target.to_string()).or_default().push(name);
                }
            }
        }
    }

    // Resolve HEAD id
    let head = repo.head().map_err(|e| ParserError::Head(e.to_string()))?;
    let head_id = head.id().map(|id| id.detach());

    let mut raw_commits: Vec<RawCommit> = Vec::new();

    if let Some(start_id) = head_id {
        let walk = repo
            .rev_walk([start_id])
            .all()
            .map_err(|e| ParserError::Walk(e.to_string()))?;

        for info in walk {
            if raw_commits.len() >= max_commits {
                break;
            }
            let info = info.map_err(|e| ParserError::Walk(e.to_string()))?;
            let commit = info
                .object()
                .map_err(|e| ParserError::Walk(e.to_string()))?;

            let commit_id_str = info.id.to_string();
            let is_head = head_id.as_ref().is_some_and(|h| *h == info.id);
            let timestamp = commit.time().map(|t| t.seconds).unwrap_or(0);

            let raw_msg = commit
                .message_raw()
                .map_err(|e| ParserError::Walk(e.to_string()))?;
            let full_message = String::from_utf8_lossy(raw_msg).to_string();
            let summary = full_message.lines().next().unwrap_or("").to_string();
            let agent_badge = parse_agent_badge(&full_message);

            let parents = commit
                .parent_ids()
                .map(|p| CommitId(p.to_string()))
                .collect();

            let branches = branch_map.remove(&commit_id_str).unwrap_or_default();

            raw_commits.push(RawCommit {
                id: CommitId(commit_id_str),
                parents,
                summary,
                agent_badge,
                timestamp,
                branches,
                is_head,
            });
        }
    }

    let has_uncommitted = check_uncommitted_changes(&repo)?;

    Ok((raw_commits, has_uncommitted))
}

/// Check if repo has uncommitted/unstaged changes or modified index.
pub fn check_uncommitted_changes(repo: &gix::Repository) -> Result<bool, ParserError> {
    if repo.is_dirty().unwrap_or(false) {
        return Ok(true);
    }

    // Check staged changes: index vs HEAD tree
    let head_commit = match repo.head_commit() {
        Ok(c) => c,
        Err(_) => return Ok(false),
    };
    let head_tree = head_commit
        .tree()
        .map_err(|e| ParserError::Status(e.to_string()))?;
    let index = match repo.open_index() {
        Ok(idx) => idx,
        Err(_) => return Ok(false),
    };

    let mut buf = Vec::new();
    for entry in index.entries() {
        let path = entry.path(&index);
        let path_ref = gix::path::from_bstr(path);
        match head_tree.lookup_entry_by_path(&path_ref, &mut buf) {
            Ok(Some(tree_entry)) => {
                if tree_entry.oid() != entry.id.as_ref() {
                    return Ok(true);
                }
            }
            _ => return Ok(true), // New staged file
        }
    }

    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_agent_trailer() {
        let msg = "feat: add super feature\n\nAgent: Claude-3.7-Sonnet";
        assert_eq!(
            parse_agent_badge(msg),
            Some("Claude-3.7-Sonnet".to_string())
        );
    }

    #[test]
    fn parses_co_authored_by_trailer() {
        let msg =
            "fix: resolve deadlock\n\nCo-authored-by: Antigravity Agent <antigravity@google.com>";
        assert_eq!(
            parse_agent_badge(msg),
            Some("Antigravity Agent".to_string())
        );
    }

    #[test]
    fn returns_none_when_no_agent_trailer() {
        let msg = "chore: standard human commit\n\nNo special trailer here.";
        assert_eq!(parse_agent_badge(msg), None);
    }

    #[test]
    fn parses_case_insensitive_trailer() {
        let msg = "refactor: clean code\n\nagent: gemini-pro";
        assert_eq!(parse_agent_badge(msg), Some("gemini-pro".to_string()));
    }

    #[test]
    fn parses_current_git_repo_commits() {
        let (commits, has_uncommitted) =
            parse_repository(Path::new("."), 10).expect("should parse current repo");
        assert!(!commits.is_empty(), "should find commits in current repo");
        assert!(commits[0].is_head, "HEAD commit flagged correctly");
        assert!(
            commits[0].timestamp > 0,
            "commit timestamp is valid positive unix time"
        );
        let _ = has_uncommitted;
    }

    #[test]
    fn detects_clean_and_dirty_repository() {
        use std::process::Command;

        let temp_dir = tempfile::tempdir().expect("create temp dir");
        let path = temp_dir.path();

        Command::new("git")
            .args(["init", "-b", "main"])
            .current_dir(path)
            .output()
            .expect("git init");

        Command::new("git")
            .args(["config", "user.name", "Test Runner"])
            .current_dir(path)
            .output()
            .expect("git config name");

        Command::new("git")
            .args(["config", "user.email", "test@example.com"])
            .current_dir(path)
            .output()
            .expect("git config email");

        std::fs::write(path.join("file.txt"), "initial content\n").expect("write file");
        Command::new("git")
            .args(["add", "file.txt"])
            .current_dir(path)
            .output()
            .expect("git add");

        Command::new("git")
            .args(["commit", "-m", "initial commit\n\nAgent: AutoBot"])
            .current_dir(path)
            .output()
            .expect("git commit");

        let (commits, is_dirty) = parse_repository(path, 5).expect("parse repo");
        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].summary, "initial commit");
        assert_eq!(commits[0].agent_badge, Some("AutoBot".to_string()));
        assert!(!is_dirty, "repo should be clean");

        // Modify file without committing -> should be dirty
        std::fs::write(path.join("file.txt"), "modified content\n").expect("modify file");
        let (_, is_dirty_after) = parse_repository(path, 5).expect("parse repo after edit");
        assert!(is_dirty_after, "repo should now be dirty");

        // Stage change -> should also be dirty
        Command::new("git")
            .args(["add", "file.txt"])
            .current_dir(path)
            .output()
            .expect("git add");
        let (_, is_dirty_staged) = parse_repository(path, 5).expect("parse repo after staging");
        assert!(is_dirty_staged, "repo should still be dirty when staged");
    }
}
