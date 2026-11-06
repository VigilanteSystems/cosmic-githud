# Implementation Plan: Git Watcher and Commit Parser (Task 2)

## Phase 1: Test Suite & Parser Implementation
- [ ] Task: Write unit tests for Git commit parsing and trailer detection <!-- skills: test-driven-development, rust-master -->
    - [ ] Create test fixtures with synthetic git commits and trailers
    - [ ] Verify `agent_badge` extraction for `Co-authored-by:` and `Agent:` trailers
- [ ] Task: Implement `src/git_backend/parser.rs` using `gix` <!-- skills: rust-master, rust-engineer -->
    - [ ] Discover repo and walk commit history
    - [ ] Extract `RawCommit` metadata and branch pointers
    - [ ] Implement dirty working tree check against `.git/index`
- [ ] Task: Conductor - User Manual Verification 'Phase 1: Test Suite & Parser Implementation' (Protocol in workflow.md)

## Phase 2: Filesystem Watcher & Event Channel
- [ ] Task: Write tests for `notify` event handling and debounce filter <!-- skills: test-driven-development, rust-master -->
- [ ] Task: Implement `src/git_backend/watcher.rs` <!-- skills: rust-master, rust-engineer -->
    - [ ] Configure `notify::RecommendedWatcher` for `.git/refs/`, `.git/HEAD`, `.git/index`, `.git/worktrees/`
    - [ ] Debounce event burst and emit `GitChanged` events over `tokio::sync::mpsc`
- [ ] Task: Wire watcher and parser into unified background pipeline <!-- skills: rust-master, rust-engineer -->
- [ ] Task: Conductor - User Manual Verification 'Phase 2: Filesystem Watcher & Event Channel' (Protocol in workflow.md)
