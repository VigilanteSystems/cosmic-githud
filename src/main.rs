//! Process entry for `cosmic-applet-git-hud`.
//!
//! Enforces single-instance execution per user session via Unix domain socket IPC.
//! Secondary launches forward commands to the running instance and exit immediately.

#![forbid(unsafe_code)]

use cosmic_applet_git_hud::ipc::{
    send_command, send_settings_command, try_bind_primary, try_bind_settings, IpcCommand,
};
use cosmic_applet_git_hud::ui::{terminate_all_instances, AppFlags, GitHudApp};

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
                terminate_all_instances();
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

    // 2. Settings window launch (explicit or fallback)
    let is_settings_requested = args
        .iter()
        .any(|arg| arg == "--settings" || arg == "-s" || arg == "--preferences");

    // 3. Determine if running as COSMIC panel applet
    let is_applet = !is_settings_requested
        && (args.iter().any(|arg| arg == "--applet")
            || (std::env::var("WAYLAND_SOCKET").is_ok()
                && std::env::var("X_PRIVILEGED_WAYLAND_SOCKET").is_ok())
            || is_spawned_by_cosmic_panel());

    if is_applet {
        let (listener, is_primary) = match try_bind_primary() {
            Ok(l) => (Some(l), true),
            Err(_) => (None, false),
        };
        return cosmic::applet::run::<GitHudApp>(AppFlags {
            listener,
            is_primary,
            is_settings_window: false,
        });
    }

    // 4. Run standalone Settings Window
    // First, check if a settings window is already running. If so, focus it and exit!
    if send_settings_command(IpcCommand::ShowSettings).is_ok() {
        println!("Git HUD Preferences window is already open. Brought to focus.");
        std::process::exit(0);
    }

    let settings_listener = match try_bind_settings() {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to bind settings socket: {e}");
            std::process::exit(1);
        }
    };

    let settings = cosmic::app::Settings::default()
        .exit_on_close(true)
        .is_daemon(false)
        .size(cosmic::iced::Size::new(680.0, 720.0));

    cosmic::app::run::<GitHudApp>(
        settings,
        AppFlags {
            listener: Some(settings_listener),
            is_primary: false,
            is_settings_window: true,
        },
    )
}
