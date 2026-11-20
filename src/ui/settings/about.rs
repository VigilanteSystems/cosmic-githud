//! About page: product identity, personal info, support links, and versions.

#![forbid(unsafe_code)]

use std::sync::OnceLock;

use cosmic::widget::{button, column, row, settings, text};
use cosmic::Element;

use crate::ui::{GitHudApp, Message};

const WEBSITE: &str = "https://www.vigilantesystems.de";
const GITHUB: &str = "https://github.com/VigilanteSystems/cosmic-applet-githud";
const BMC: &str = "https://www.buymeacoffee.com/vigilantesystems";
const KOFI: &str = "https://ko-fi.com/vigilantesystems";
const PAYPAL: &str = "https://www.paypal.com/donate/?hosted_button_id=XCEBBRR9CZ8A4";

/// App version from Cargo.toml (SemVer source of truth).
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// `git describe --tags --always --dirty`, embedded by build.rs.
const CODE_VERSION: &str = match option_env!("GITHUD_CODE_VERSION") {
    Some(value) => value,
    None => APP_VERSION,
};

/// Buy Me a Coffee brand mark (symbolic-tinted).
const ICON_BMC: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M20.216 6.415l-.132-.666c-.119-.598-.388-1.163-1.001-1.379-.197-.069-.42-.098-.57-.241-.152-.143-.196-.366-.231-.572-.065-.378-.125-.756-.192-1.133-.057-.325-.102-.69-.25-.987-.195-.4-.597-.634-.996-.788a5.723 5.723 0 00-.626-.194c-1-.263-2.05-.36-3.077-.416a25.834 25.834 0 00-3.7.062c-.915.083-1.88.184-2.75.5-.318.116-.646.256-.888.501-.297.302-.393.77-.177 1.146.154.267.415.456.692.58.36.162.737.284 1.123.366 1.075.238 2.189.331 3.287.37 1.218.05 2.437.01 3.65-.118.299-.033.598-.073.896-.119.352-.054.578-.513.474-.834-.124-.383-.457-.531-.834-.473-.466.074-.96.108-1.382.146-1.177.08-2.358.082-3.536.006a22.228 22.228 0 0 1-1.157-.107c-.086-.01-.18-.025-.258-.036-.243-.036-.484-.08-.724-.13-.111-.027-.111-.185 0-.212h.005c.277-.06.557-.108.838-.147h.002c.131-.009.263-.032.394-.048a25.076 25.076 0 0 1 3.426-.12c.674.019 1.347.067 2.017.144l.228.031c.267.04.533.088.798.145.392.085.895.113 1.07.542.055.137.08.288.111.431l.319 1.484a.237.237 0 0 1-.199.284h-.003c-.037.006-.075.01-.112.015a36.704 36.704 0 0 1-4.743.295 37.059 37.059 0 0 1-4.699-.304c-.14-.017-.293-.042-.417-.06-.326-.048-.649-.108-.973-.161-.393-.065-.768-.032-1.123.161-.29.16-.527.404-.675.701-.154.316-.199.66-.267 1-.069.34-.176.707-.135 1.056.087.753.613 1.365 1.37 1.502a39.69 39.69 0 0 0 11.343.376.483.483 0 0 1 .535.53l-.071.697-1.018 9.907c-.041.41-.047.832-.125 1.237-.122.637-.553 1.028-1.182 1.171-.577.131-1.165.2-1.756.205-.656.004-1.31-.025-1.966-.022-.699.004-1.556-.06-2.095-.58-.475-.458-.54-1.174-.605-1.793l-.731-7.013-.322-3.094c-.037-.351-.286-.695-.678-.678-.336.015-.718.3-.678.679l.228 2.185.949 9.112c.147 1.344 1.174 2.068 2.446 2.272.742.12 1.503.144 2.257.156.966.016 1.942.053 2.892-.122 1.408-.258 2.465-1.198 2.616-2.657.34-3.332.683-6.663 1.024-9.995l.215-2.087a.484.484 0 0 1 .39-.426c.402-.078.787-.212 1.217-.23z"/></svg>"##;

/// Ko-fi brand mark (symbolic-tinted).
const ICON_KOFI: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M6 7.5A1.5 1.5 0 0 1 7.5 6h8.25a.75.75 0 0 1 .75.75v1.5h1.25A2.75 2.75 0 0 1 20.5 11v.5A3.5 3.5 0 0 1 17 15h-.4a2.25 2.25 0 0 1-2.2 1.75H9A3 3 0 0 1 6 13.75V7.5Zm10.5 2.25h1.25a1.25 1.25 0 0 1 1.25 1.25v.5a1.25 1.25 0 0 1-1.25 1.25H16.5v-3Z"/><path fill="#ffffff" d="M11.92 10.15c.6-.7 1.62-.79 2.32-.19.7.6.79 1.62.19 2.32l-2.44 2.87-2.44-2.87c-.6-.7-.51-1.72.19-2.32.7-.6 1.72-.51 2.32.19a1.7 1.7 0 0 1-.14-.34Z"/></svg>"##;

/// PayPal brand mark (symbolic-tinted).
const ICON_PAYPAL: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M20.067 8.478c.492.476.752 1.06.752 1.682 0 1.229-.982 2.228-2.19 2.228h-1.696c-.166 0-.327.127-.367.288l-.625 2.534c-.033.136-.153.228-.293.228H14.01c-.139 0-.251-.112-.251-.251 0-.044.011-.087.031-.125l.441-1.791c.04-.162.202-.288.368-.288h1.583c.773 0 1.4-.632 1.4-1.41 0-.41-.186-.78-.482-1.033l-.066-.051c-.482-.375-1.127-.585-1.884-.585h-3.41c-.166 0-.327.126-.367.287l-.924 3.738c-.01.042-.047.072-.09.072H8.441a.095.095 0 01-.09-.117l.951-3.84c.04-.162.202-.288.368-.288h3.336c1.378 0 2.502-.377 3.321-1.037.844-.68 1.34-1.637 1.34-2.736 0-.246-.024-.486-.07-.718l-.033-.162c-.442-2.14-2.316-3.743-4.57-3.743H7.07c-.43 0-.81.332-.916.75L3.486 21.144a.465.465 0 00.455.578h4.298c.43 0 .81-.332.916-.75L10.36 16.03c.04-.161.202-.288.368-.288h3.045c3.085 0 5.586-2.5 5.586-5.586 0-.613-.505-1.194-1.125-1.57l-.167-.108z"/></svg>"##;

/// GitHub mark (symbolic-tinted).
const ICON_GITHUB: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"/></svg>"##;

fn support_button(
    icon_bytes: &'static [u8],
    label: &'static str,
    url: &'static str,
) -> Element<'static, Message> {
    let icon = cosmic::widget::icon::from_svg_bytes(icon_bytes)
        .symbolic(true)
        .icon()
        .size(16);

    button::custom(
        row![icon, text(label).size(11)]
            .spacing(6)
            .align_y(cosmic::iced::Alignment::Center),
    )
    .padding([4, 10])
    .on_press(Message::OpenUrl(url.to_string()))
    .into()
}

/// Extract the newest AppStream `<release version="...">` from metainfo XML.
fn parse_release_version(xml: &str) -> Option<String> {
    let marker = "<release version=\"";
    let start = xml.find(marker)? + marker.len();
    let rest = &xml[start..];
    let end = rest.find('"')?;
    let version = &rest[..end];
    if version.is_empty() {
        None
    } else {
        Some(version.to_string())
    }
}

/// Flatpak version when running inside a sandbox, read from the installed
/// metainfo release; falls back to the sandbox branch.
fn flatpak_version() -> Option<String> {
    static CACHE: OnceLock<Option<String>> = OnceLock::new();
    CACHE.get_or_init(detect_flatpak_version).clone()
}

fn detect_flatpak_version() -> Option<String> {
    let in_flatpak =
        std::env::var_os("FLATPAK_ID").is_some() || std::path::Path::new("/.flatpak-info").exists();
    if !in_flatpak {
        return None;
    }

    if let Ok(xml) =
        std::fs::read_to_string("/app/share/metainfo/com.system76.CosmicAppletGitHud.metainfo.xml")
    {
        if let Some(version) = parse_release_version(&xml) {
            return Some(version);
        }
    }

    if let Ok(info) = std::fs::read_to_string("/.flatpak-info") {
        for line in info.lines() {
            if let Some(branch) = line.strip_prefix("branch=") {
                let branch = branch.trim();
                if !branch.is_empty() {
                    return Some(branch.to_string());
                }
            }
        }
    }

    Some("unknown".to_string())
}

/// Version card shown at the bottom of the settings page.
pub fn version_card() -> Element<'static, Message> {
    let mut section = settings::section()
        .title("Version")
        .add(settings::item("Version:", text(APP_VERSION)))
        .add(settings::item("Code version:", text(CODE_VERSION)));

    if let Some(flatpak) = flatpak_version() {
        section = section.add(settings::item("Flatpak version:", text(flatpak)));
    }

    section.into()
}

/// About card (top of the settings page).
pub fn about_card(app: &GitHudApp) -> Element<'_, Message> {
    let headline =
        cosmic::widget::text::heading("Calm peripheral Git activity monitor for COSMIC Desktop.")
            .width(cosmic::iced::Length::Fill)
            .center();

    let github = support_button(ICON_GITHUB, "GitHub", GITHUB);

    let byline = row![
        text("Made by"),
        button::link("VigilanteSystems").on_press(Message::OpenUrl(WEBSITE.to_string())),
    ]
    .spacing(6)
    .align_y(cosmic::iced::Alignment::Center);

    let sponsors = row![
        support_button(ICON_BMC, "Buy me a coffee", BMC),
        support_button(ICON_KOFI, "Ko-fi", KOFI),
        support_button(ICON_PAYPAL, "PayPal", PAYPAL),
    ]
    .spacing(8);

    let content = column![
        headline,
        github,
        byline,
        text("If you like, you can buy me a coffee at:"),
        sponsors,
        cosmic::widget::text::heading("Thank you for your support!"),
    ]
    .spacing(10)
    .width(cosmic::iced::Length::Fill)
    .align_x(cosmic::iced::Alignment::Center);

    let autostart_btn = if app.autostart_enabled {
        button::custom(text("● Enabled").size(11))
            .class(cosmic::theme::Button::Suggested)
            .on_press(Message::ToggleAutostart(false))
    } else {
        button::custom(text("Disabled").size(11))
            .class(cosmic::theme::Button::Standard)
            .on_press(Message::ToggleAutostart(true))
    };

    let about = settings::section().add(content).add(settings::item(
        "Auto-start on login",
        autostart_btn.padding([2, 8]),
    ));
    about.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_first_release_version() {
        let xml = r#"<component><releases><release version="1.23.42" date="2026-01-01"/><release version="1.0.0" date="2025-01-01"/></releases></component>"#;
        assert_eq!(parse_release_version(xml).as_deref(), Some("1.23.42"));
    }

    #[test]
    fn returns_none_without_release() {
        assert_eq!(parse_release_version("<component/>"), None);
        assert_eq!(parse_release_version("<release version=\"\"/>"), None);
    }
}
