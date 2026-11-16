# Spec: IPC socket race hardening

## Problem

Single-instance enforcement uses filesystem Unix sockets in `$XDG_RUNTIME_DIR`. Current flow in `src/ipc.rs`/`src/main.rs`:

- `try_bind_primary()` probes with `UnixStream::connect`; on connect failure it unconditionally removes the socket path, then binds.
- `main` secondary path on forward failure calls `cleanup_socket()` (unconditional remove) and retries bind.
- `cleanup_socket()` / `cleanup_settings_socket()` remove by path on shutdown without proving ownership.

This is racy (TOCTOU): between stale-check/remove/bind another process can create/bind; unconditional cleanup can unlink a live socket owned by a newer instance, breaking IPC for the real daemon.

## Goals

- Make bind/startup resilient against concurrent starts without unlinking a live peer's socket.
- Make shutdown cleanup best-effort and safe (do not remove a socket the process does not own).
- Preserve behavior: one daemon instance, `--daemon` exits 0 when already running, CLI forwarding works, stale-socket recovery still possible.

## Non-goals

- Cross-user isolation changes beyond current XDG runtime dir model.
- Replacing IPC protocol/commands.
- Abstract namespace sockets (would break existing tooling expectations unless carefully handled).

## Approach (proposed)

- Bind strategy: attempt `UnixListener::bind` first where safe; if `AddrInUse`, probe liveness via connect+PING/handshake timeout to distinguish stale vs live. Only remove path when proven stale and re-bind with race-aware handling.
- Track listener ownership (bound path/inode or guard) so cleanup removes only if the socket still corresponds to this instance.
- Avoid secondary `cleanup_socket()` on generic connect failure except explicit stale-recovery path with safeguards.
- Add tests for command parsing/roundtrip where feasible; document race rationale.

## Acceptance

- No unconditional `remove_file` before confirming staleness.
- Shutdown cleanup cannot unlink a different live instance's socket (best-effort ownership check).
- Existing CLI flows (`--daemon`, `--settings`, `--quit`, `--toggle-hud`) behave as before.
- `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` pass.
