//! `cosmic-applet-git-hud` library surface.
//!
//! The binary in `main.rs` becomes a COSMIC applet in Task 3. Layout,
//! config, and UI modules live here so unit tests can reach them.

#![forbid(unsafe_code)]

pub mod autostart;
pub mod config;
pub mod git_backend;
pub mod ipc;
pub mod model;
pub mod tray;
pub mod ui;
