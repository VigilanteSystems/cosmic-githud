//! Process entry for `cosmic-applet-git-hud`.
//!
//! Enforces single-instance execution per user session via Unix domain socket IPC.
//! Secondary launches forward commands to the running instance and exit immediately.

#![forbid(unsafe_code)]

use cosmic_applet_git_hud::ipc::{cleanup_socket, send_command, try_bind_primary, IpcCommand};
use cosmic_applet_git_hud::ui::{AppFlags, GitHudApp};

/// Checks if this process was spawned by `cosmic-panel` as a panel plugin.
fn is_spawned_by_cosmic_panel() -> bool {
    let ppid = std::os::unix::process::parent_id();
    if let Ok(comm) = std::fs::read_to_string(format!("/proc/{ppid}/comm")) {
        return comm.trim() == "cosmic-panel";
    }
    false
}

fn main() -> cosmic::iced::Result {
    let args: Vec<String> = std::env::args().collect();

    // 1. Process CLI arguments first
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("cosmic-applet-git-hud - Git HUD overlay and manager\n");
        println!("USAGE:");
        println!("    cosmic-applet-git-hud [OPTIONS]\n");
        println!("OPTIONS:");
        println!("    --settings, -s    Open settings window (default if running)");
        println!("    --toggle-hud      Toggle HUD overlay visibility");
        println!("    --quit, --stop    Stop running Git HUD instance");
        println!("    --applet          Force running as COSMIC panel applet");
        println!("    --help, -h        Print help information");
        std::process::exit(0);
    }

    if args
        .iter()
        .any(|arg| arg == "--quit" || arg == "--stop" || arg == "quit" || arg == "stop")
    {
        match send_command(IpcCommand::Quit) {
            Ok(_) => {
                println!("Stopped running Git HUD instance.");
                std::process::exit(0);
            }
            Err(_) => {
                cleanup_socket();
                println!("Git HUD is not running.");
                std::process::exit(0);
            }
        }
    }

    if args.iter().any(|arg| arg == "--toggle-hud") {
        match send_command(IpcCommand::ToggleHud) {
            Ok(_) => {
                println!("Toggled HUD overlay visibility.");
                std::process::exit(0);
            }
            Err(_) => {
                eprintln!("Git HUD is not running.");
                std::process::exit(1);
            }
        }
    }

    // 2. Determine if running as COSMIC panel applet
    let is_applet = args.iter().any(|arg| arg == "--applet")
        || (std::env::var("WAYLAND_SOCKET").is_ok()
            && std::env::var("X_PRIVILEGED_WAYLAND_SOCKET").is_ok())
        || is_spawned_by_cosmic_panel();

    // 3. Single-instance enforcement: exactly one process allowed on the system
    let listener = match try_bind_primary() {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            // An instance is already running!
            if is_applet {
                // Secondary monitor panel spawn: exit immediately so only ONE instance and ONE systray icon exist
                std::process::exit(0);
            }
            // User launched from app menu or terminal: bring settings window to focus
            match send_command(IpcCommand::ShowSettings) {
                Ok(_) => {
                    println!("Git HUD is already running. Brought settings window to focus.");
                }
                Err(err) => {
                    eprintln!("Failed to communicate with running Git HUD: {err}");
                }
            }
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("Failed to bind single-instance socket: {e}");
            std::process::exit(1);
        }
    };

    let flags = AppFlags {
        listener: Some(listener),
        is_primary: true,
    };

    if is_applet {
        return cosmic::applet::run::<GitHudApp>(flags);
    }

    // 3. Standalone launch
    let settings = cosmic::app::Settings::default()
        .exit_on_close(false)
        .is_daemon(true)
        .size(cosmic::iced::Size::new(660.0, 720.0));
    cosmic::app::run::<GitHudApp>(settings, flags)
}
