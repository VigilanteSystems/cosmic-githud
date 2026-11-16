# Plan: IPC socket race hardening

## Target scope

- `src/ipc.rs`
- `src/main.rs`
- tests in `src/ipc.rs` / integration as needed

## Phases

### Phase 1 — Safe bind and ownership
- [ ] Task: Refactor `try_bind_primary`/`try_bind_settings` to avoid unconditional unlink; distinguish live vs stale sockets (connect probe + timeout) and handle `AddrInUse` races safely. <!-- skills: rust-engineer, test-driven-development -->
- [ ] Task: Introduce listener/cleanup guard so `cleanup_socket*` only removes the socket owned by this process (e.g. compare inode/device or track bound state). <!-- skills: rust-engineer -->
- [ ] Task: Update `main.rs` secondary/startup paths to not blindly remove sockets on non-stale errors; keep stale recovery explicit and safe. <!-- skills: rust-engineer -->

### Phase 2 — Verification
- [ ] Task: Add/adjust tests for bind/race-relevant helpers where possible without flakiness. <!-- skills: test-driven-development -->
- [ ] Task: Conductor - User Manual Verification (concurrent start/stop, `--daemon` idempotence, `--quit`/`--settings` forwarding).

## Verification

`cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings`
Manual: start service + manual interactions do not orphan or steal each other's IPC.
