# Specification: Git Watcher and Commit Parser (Task 2)

## Overview
Implement filesystem watching via `notify` and Git commit traversal/inspection via `gix`. This layer powers the event-driven updates for watched repositories, notifying the UI whenever repository state changes (new commits, branch switches, or uncommitted edits).

## Functional Requirements
1. **Watcher (`src/git_backend/watcher.rs`)**:
   - Recursively or selectively monitor `.git/refs/`, `.git/HEAD`, `.git/index`, and `.git/worktrees/`.
   - Forward detected change events over a `tokio::sync::mpsc` channel.
   - Implement debouncing so bursts of file writes trigger a single re-parse.
   - Zero polling: thread sleeps until notify events arrive.
2. **Parser (`src/git_backend/parser.rs`)**:
   - Use `gix` to discover and walk commit history starting from HEAD and branch tips up to N commits.
   - Populate `RawCommit` with ID, parents, timestamp, summary, branch names, and `is_head` flag.
   - Parse commit trailers (`Co-authored-by:`, `Agent:`, or agent branch patterns) into `agent_badge: Option<String>`.
   - Check working tree dirty status against `.git/index` to set `has_uncommitted_changes`.
3. **Integration Pipeline**:
   - Wire watcher events to trigger parser execution on background task.
   - Deliver updated `DagLayout` or `RepoUpdate` to consumer channels.

## Acceptance Criteria
- Unit tests verify `notify` detects changes to `.git/HEAD` and `.git/index`.
- Unit tests verify `gix` parser correctly extracts commits, branches, and `agent_badge` trailers.
- Dirty working tree detection accurately flags unstaged and staged changes.
- `cargo check` and `cargo test` pass with zero warnings.

## Out of Scope
- Direct UI canvas drawing or window creation (handled in subsequent tracks).
