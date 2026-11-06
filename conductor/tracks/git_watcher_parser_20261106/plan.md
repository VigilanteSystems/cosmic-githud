# Implementation Plan: Git Watcher and Commit Parser (Task 2)

## Phase 1: Test Suite & Parser Implementation
- [x] Task: Write unit tests for Git commit parsing and trailer detection <!-- skills: test-driven-development, rust-master -->
    - [x] Create test fixtures with synthetic git commits and trailers
    - [x] Verify `agent_badge` extraction for `Co-authored-by:` and `Agent:` trailers
- [x] Task: Implement `src/git_backend/parser.rs` using `gix` <!-- skills: rust-master, rust-engineer -->
    - [x] Discover repo and walk commit history
    - [x] Extract `RawCommit` metadata and branch pointers
    - [x] Implement dirty working tree check against `.git/index`
- [x] Task: Conductor - User Manual Verification 'Phase 1: Test Suite & Parser Implementation' (Protocol in workflow.md)

## Phase 2: Filesystem Watcher & Event Channel
- [x] Task: Write tests for `notify` event handling and debounce filter <!-- skills: test-driven-development, rust-master -->
- [x] Task: Implement `src/git_backend/watcher.rs` <!-- skills: rust-master, rust-engineer -->
    - [x] Configure `notify::RecommendedWatcher` for `.git/refs/`, `.git/HEAD`, `.git/index`, `.git/worktrees/`
    - [x] Debounce event burst and emit `GitChanged` events over `tokio::sync::mpsc`
- [x] Task: Wire watcher and parser into unified background pipeline <!-- skills: rust-master, rust-engineer -->
- [x] Task: Conductor - User Manual Verification 'Phase 2: Filesystem Watcher & Event Channel' (Protocol in workflow.md)
