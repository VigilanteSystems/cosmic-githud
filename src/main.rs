//! Process entry for `cosmic-applet-git-hud`.

#![forbid(unsafe_code)]

use cosmic_applet_git_hud::ui::GitHudApp;

fn main() -> cosmic::iced::Result {
    let is_applet = std::env::var("X_PRIVILEGED_WAYLAND_SOCKET").is_ok()
        || std::env::args().any(|arg| arg == "--applet");

    if is_applet {
        cosmic::applet::run::<GitHudApp>(())
    } else {
        let settings = cosmic::app::Settings::default()
            .exit_on_close(false)
            .is_daemon(true)
            .size(cosmic::iced::Size::new(640.0, 720.0));
        cosmic::app::run::<GitHudApp>(settings, ())
    }
}
