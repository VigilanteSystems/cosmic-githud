//! Process entry for `cosmic-applet-git-hud`.

#![forbid(unsafe_code)]

use cosmic_applet_git_hud::ui::GitHudApp;

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<GitHudApp>(())
}
