//! Freedesktop StatusNotifierItem (SNI) implementation.
//!
//! Exposes `org.kde.StatusNotifierItem` over D-Bus session bus.
//! Supported natively by COSMIC `cosmic-applet-status-area` across all connected
//! monitors, as well as KDE Plasma, GNOME (AppIndicator), Swaybar, Waybar, etc.

#![forbid(unsafe_code)]

use std::sync::OnceLock;

use ksni::menu::{MenuItem, StandardItem};
use ksni::TrayMethods;

use crate::ipc::{send_command, IpcCommand};
use crate::ui::terminate_all_instances;

static TRAY_ICON_16: &[u8] =
    include_bytes!("../resources/icons/transparent/16x16/de.vigilantesystems.cosmic-githud.png");
static TRAY_ICON_22: &[u8] =
    include_bytes!("../resources/icons/transparent/22x22/de.vigilantesystems.cosmic-githud.png");
static TRAY_ICON_24: &[u8] =
    include_bytes!("../resources/icons/transparent/24x24/de.vigilantesystems.cosmic-githud.png");
static TRAY_ICON_32: &[u8] =
    include_bytes!("../resources/icons/transparent/32x32/de.vigilantesystems.cosmic-githud.png");
static TRAY_ICON_48: &[u8] =
    include_bytes!("../resources/icons/transparent/48x48/de.vigilantesystems.cosmic-githud.png");

fn decode_png_to_ksni_icon(png_bytes: &[u8]) -> Option<ksni::Icon> {
    let img = image::load_from_memory(png_bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    let mut data = img.into_vec();
    for pixel in data.chunks_exact_mut(4) {
        pixel.rotate_right(1); // RGBA to ARGB network byte order
    }
    Some(ksni::Icon {
        width: width as i32,
        height: height as i32,
        data,
    })
}

#[derive(Debug, Default, Clone, Copy)]
pub struct GitHudTray;

impl ksni::Tray for GitHudTray {
    fn id(&self) -> String {
        "de.vigilantesystems.cosmic-githud".into()
    }

    fn icon_name(&self) -> String {
        // Transparent emblem is delivered through `icon_pixmap`; no themed name.
        String::new()
    }

    fn icon_theme_path(&self) -> String {
        let base = std::env::var("XDG_DATA_HOME").unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/home/vigilante".into());
            format!("{home}/.local/share")
        });
        format!("{base}/icons")
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        static ICONS: OnceLock<Vec<ksni::Icon>> = OnceLock::new();
        ICONS
            .get_or_init(|| {
                let mut icons = Vec::with_capacity(5);
                for bytes in [
                    TRAY_ICON_16,
                    TRAY_ICON_22,
                    TRAY_ICON_24,
                    TRAY_ICON_32,
                    TRAY_ICON_48,
                ] {
                    if let Some(icon) = decode_png_to_ksni_icon(bytes) {
                        icons.push(icon);
                    }
                }
                icons
            })
            .clone()
    }

    fn title(&self) -> String {
        "Cosmic GitHUD".into()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = send_command(IpcCommand::ToggleSettings);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Cosmic GitHUD".into(),
                activate: Box::new(|_| {
                    let _ = send_command(IpcCommand::ShowSettings);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|_| {
                    terminate_all_instances();
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// Spawns the StatusNotifierItem tray on a dedicated thread with resilient reconnection loop.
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
            loop {
                let tray = GitHudTray;
                match tray.assume_sni_available(true).spawn().await {
                    Ok(handle) => {
                        eprintln!("StatusNotifierItem tray successfully registered on D-Bus.");
                        while !handle.is_closed() {
                            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                        }
                        eprintln!("StatusNotifierItem tray connection ended. Reconnecting...");
                    }
                    Err(err) => {
                        eprintln!("Failed to register StatusNotifierItem tray on D-Bus ({err}). Retrying in 2s...");
                    }
                }
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
            }
        });
    });
}
