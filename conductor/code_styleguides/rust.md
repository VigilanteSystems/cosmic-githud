# Rust Code Style Guide

## General Rules
- Always enforce `#![forbid(unsafe_code)]` at crate and binary roots.
- Code must pass `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
- Zero idle CPU: never use `std::thread::sleep` or infinite polling loops. Always use event triggers or channel receivers.
- Pure Rust: no C FFI, no GTK, no Tauri, no WebViews.

## Error Handling
- Use structured error types or standard Result/Option patterns with descriptive context.
- Never use `.unwrap()` or `.expect()` in production paths where filesystem or git errors may occur; bubble errors or log them gracefully.

## Concurrency & Async
- Prefer message passing via `tokio::sync::mpsc` channels over shared mutable locks.
- Keep UI thread responsive; heavy git object walks should run on background tasks / blocking threads if necessary.

## Testing Standards
- Every logic module must have unit tests covering typical cases, edge cases, and empty/corrupted states.
- Maintain high coverage on layout algorithms, parser logic, and config serialization.
