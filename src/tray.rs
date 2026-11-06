//! Freedesktop StatusNotifierItem (SNI) implementation.
//!
//! Exposes `org.kde.StatusNotifierItem` over D-Bus session bus.
//! Supported natively by COSMIC `cosmic-applet-status-area` across all connected
//! monitors, as well as KDE Plasma, GNOME (AppIndicator), Swaybar, Waybar, etc.

#![forbid(unsafe_code)]

use ksni::menu::{MenuItem, StandardItem};
use ksni::TrayMethods;

use crate::ipc::{send_command, IpcCommand};
use crate::ui::terminate_all_instances;

#[derive(Debug, Default)]
pub struct GitHudTray;

impl ksni::Tray for GitHudTray {
    fn id(&self) -> String {
        "com.system76.CosmicAppletGitHud".into()
    }

    fn icon_name(&self) -> String {
        "com.system76.CosmicAppletGitHud-symbolic".into()
    }

    fn icon_theme_path(&self) -> String {
        let base = std::env::var("XDG_DATA_HOME").unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/home/vigilante".into());
            format!("{home}/.local/share")
        });
        format!("{base}/icons")
    }

    fn title(&self) -> String {
        "Git HUD".into()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = send_command(IpcCommand::ToggleSettings);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Git HUD Preferences...".into(),
                activate: Box::new(|_| {
                    let _ = send_command(IpcCommand::ShowSettings);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit Git HUD".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|_| {
                    terminate_all_instances();
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// Spawns the StatusNotifierItem tray on a dedicated thread with multi-thread Tokio runtime.
pub fn spawn_tray() {
    std::thread::spawn(|| {
        let rt = match tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                eprintln!("Failed to build runtime for SNI tray: {e}");
                return;
            }
        };

        rt.block_on(async {
            let tray = GitHudTray;
            match tray.spawn().await {
                Ok(_handle) => {
                    eprintln!("StatusNotifierItem tray successfully registered on D-Bus.");
                    std::future::pending::<()>().await;
                }
                Err(err) => {
                    eprintln!("Failed to register StatusNotifierItem tray on D-Bus: {err}");
                }
            }
        });
    });
}
