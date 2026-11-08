//! Process entry for `cosmic-applet-git-hud`.
//!
//! Enforces single-instance execution per user session via Unix domain socket IPC.
//! Secondary launches forward commands to the running instance and exit immediately.

#![forbid(unsafe_code)]

use cosmic_applet_git_hud::ipc::{cleanup_socket, send_command, try_bind_primary, IpcCommand};
use cosmic_applet_git_hud::ui::{terminate_all_instances, AppFlags, GitHudApp};

fn main() -> cosmic::iced::Result {
    let args: Vec<String> = std::env::args().collect();

    // 1. Process CLI arguments first
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("cosmic-applet-githud - GitHUD ambient overlay and manager\n");
        println!("USAGE:");
        println!("    cosmic-applet-git-hud [OPTIONS]\n");
        println!("OPTIONS:");
        println!("    --daemon          Run background daemon (silent if already running)");
        println!("    --settings, -s    Open settings window");
        println!("    --toggle-hud      Toggle HUD overlay visibility");
        println!("    --quit, --stop    Stop running GitHUD instance");
        println!("    --help, -h        Print help information");
        std::process::exit(0);
    }

    if args
        .iter()
        .any(|arg| arg == "--quit" || arg == "--stop" || arg == "quit" || arg == "stop")
    {
        match send_command(IpcCommand::Quit) {
            Ok(_) => {
                println!("Stopped running GitHUD instance.");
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
                eprintln!("GitHUD is not running.");
                std::process::exit(1);
            }
        }
    }

    let is_daemon_flag = args.iter().any(|arg| arg == "--daemon");
    let is_settings_requested = args
        .iter()
        .any(|arg| arg == "--settings" || arg == "-s" || arg == "--preferences");

    // 2. Single-instance enforcement:
    // If primary socket binds, this process is the sole GitHUD daemon!
    match try_bind_primary() {
        Ok(listener) => {
            let settings = cosmic::app::Settings::default()
                .exit_on_close(false)
                .is_daemon(true)
                .no_main_window(true);

            cosmic::app::run::<GitHudApp>(
                settings,
                AppFlags {
                    listener: Some(listener),
                    open_settings_on_start: is_settings_requested,
                },
            )
        }
        Err(_) => {
            if is_daemon_flag {
                // Secondary daemon launch from autostart or systemd: already running, exit cleanly.
                std::process::exit(0);
            }
            // Daemon is already running! Forward request and exit immediately.
            let cmd = if is_settings_requested {
                IpcCommand::ShowSettings
            } else {
                IpcCommand::ToggleSettings
            };

            match send_command(cmd) {
                Ok(_) => {
                    println!("Forwarded request to running GitHUD instance.");
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!(
                        "Failed to connect to existing instance: {e}. Cleaning up stale socket..."
                    );
                    cleanup_socket();

                    // Retry once after clearing stale socket
                    if let Ok(listener) = try_bind_primary() {
                        let settings = cosmic::app::Settings::default()
                            .exit_on_close(false)
                            .is_daemon(true)
                            .no_main_window(true);

                        cosmic::app::run::<GitHudApp>(
                            settings,
                            AppFlags {
                                listener: Some(listener),
                                open_settings_on_start: is_settings_requested,
                            },
                        )
                    } else {
                        eprintln!("Could not start GitHUD.");
                        std::process::exit(1);
                    }
                }
            }
        }
    }
}
