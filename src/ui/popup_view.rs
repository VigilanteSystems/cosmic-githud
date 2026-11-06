//! Applet popup & desktop application settings interface.
//!
//! Crafted to COSMIC Desktop design system standards with structured sections,
//! visual status badges, 3x3 HUD positioning grid, and external Git client selector.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{
    button, column, container, row, scrollable, settings, text, text_input, toggler,
};
use cosmic::Element;

use crate::model::{parse_hex_color, HudPosition, HUD_BG_PRESETS, REPO_COLOR_PRESETS};
use crate::ui::graph_canvas::view_graph;
use crate::ui::{GitHudApp, Message};

/// Build the full settings interface content.
#[allow(clippy::too_many_lines)]
pub fn build_settings_content(app: &GitHudApp, is_window: bool) -> Element<'_, Message> {
    let mut sections = column![].spacing(16);

    // 1. Error Banner (if git client or process failed)
    if let Some(err_msg) = &app.client_error {
        let alert_box = container(
            column![
                row![
                    text("Git Client Launch Error")
                        .size(14)
                        .font(cosmic::font::semibold()),
                    cosmic::iced::widget::space::horizontal(),
                    button::destructive("Dismiss").on_press(Message::ClearClientError),
                ]
                .align_y(cosmic::iced::Alignment::Center),
                text(err_msg).size(12),
            ]
            .spacing(6),
        )
        .padding(12);

        sections = sections.push(alert_box);
    }

    // 2. HUD Positioning Section
    let current_pos = app.config.position;
    let make_pos_btn = |pos: HudPosition, label: &'static str| {
        let is_selected = current_pos == pos;
        let btn_label = if is_selected {
            format!("● {label}")
        } else {
            label.to_string()
        };

        if is_selected {
            button::suggested(btn_label).on_press(Message::SetHudPosition(pos))
        } else {
            button::standard(btn_label).on_press(Message::SetHudPosition(pos))
        }
    };

    let pos_grid = column![
        row![
            make_pos_btn(HudPosition::TopLeft, "Top Left"),
            make_pos_btn(HudPosition::TopCenter, "Top Center"),
            make_pos_btn(HudPosition::TopRight, "Top Right"),
        ]
        .spacing(8),
        row![
            make_pos_btn(HudPosition::CenterLeft, "Mid Left"),
            make_pos_btn(HudPosition::Center, "Center"),
            make_pos_btn(HudPosition::CenterRight, "Mid Right"),
        ]
        .spacing(8),
        row![
            make_pos_btn(HudPosition::BottomLeft, "Bottom Left"),
            make_pos_btn(HudPosition::BottomCenter, "Bottom Center"),
            make_pos_btn(HudPosition::BottomRight, "Bottom Right"),
        ]
        .spacing(8),
    ]
    .spacing(8);

    let hud_section = settings::section()
        .title("HUD Screen Position")
        .add(settings::item(
            "Select screen anchor for transparent desktop HUD:",
            container(pos_grid).padding(4),
        ));
    sections = sections.push(hud_section);

    // 3. HUD Appearance & Colors Section
    let color_text_toggle = toggler(app.config.color_commit_text)
        .on_toggle(Message::ToggleColorCommitText);

    let hud_bg_toggle = toggler(app.config.hud_bubble_bg)
        .on_toggle(Message::ToggleHudBubbleBg);

    let mut hud_appearance = settings::section()
        .title("HUD Appearance & Colors")
        .add(settings::item(
            "Color commit text on HUD using repository color:",
            container(color_text_toggle),
        ))
        .add(settings::item(
            "Enable HUD commit bubble backdrop background:",
            container(hud_bg_toggle),
        ));

    if app.config.hud_bubble_bg {
        let current_bg = app.config.hud_bg_color.as_deref().unwrap_or("#14141ed9");
        let mut bg_chips = row![].spacing(8);

        for &(name, hex) in HUD_BG_PRESETS {
            let is_selected = current_bg == hex;
            let label = if is_selected {
                format!("● {name}")
            } else {
                name.to_string()
            };

            let chip = if is_selected {
                button::suggested(label).on_press(Message::SetHudBgColor(hex.to_string()))
            } else {
                button::standard(label).on_press(Message::SetHudBgColor(hex.to_string()))
            };
            bg_chips = bg_chips.push(chip);
        }

        hud_appearance = hud_appearance.add(settings::item(
            "Backdrop Color Tint:",
            container(bg_chips).padding(4),
        ));
    }
    sections = sections.push(hud_appearance);

    // 4. External Git Client Section
    let detected_clients = crate::launcher::detect_git_clients();
    let current_client_cmd = app.config.git_client_cmd.as_deref().unwrap_or("");

    let mut client_chips = row![].spacing(8);
    for candidate in &detected_clients {
        let is_active = if current_client_cmd.is_empty() {
            candidate.id == "gitbutler" && candidate.is_available
        } else {
            current_client_cmd == candidate.command || current_client_cmd == candidate.id
        };

        let chip = if candidate.is_available {
            let label = if is_active {
                format!("● {}", candidate.name)
            } else {
                candidate.name.to_string()
            };
            if is_active {
                button::suggested(label)
            } else {
                button::standard(label)
                    .on_press(Message::SetGitClientCandidate(candidate.command.clone()))
            }
        } else {
            button::text(format!("{} (missing)", candidate.name))
        };
        client_chips = client_chips.push(chip);
    }

    let custom_cmd_input = text_input(
        "e.g. flatpak run com.gitbutler.gitbutler, lazygit, code",
        current_client_cmd,
    )
    .on_input(Message::SetGitClientCmd);

    let mut client_section = settings::section()
        .title("External Git Client")
        .add(settings::item(
            "Quick Select Detected Client:",
            container(client_chips).padding(4),
        ))
        .add(settings::item(
            "Custom Launch Command:",
            container(custom_cmd_input).padding(4),
        ));

    if let Some(active_repo) = app.config.repos.get(app.active_repo_idx) {
        let test_launch_btn = button::standard("Test Launch Client for Active Repo")
            .on_press(Message::LaunchExternalClient(active_repo.path.clone()));
        client_section = client_section.add(settings::item(
            format!("Target: {}", active_repo.name),
            container(test_launch_btn),
        ));
    }

    sections = sections.push(client_section);

    // 4. Watched Repositories Section
    let mut repo_section = settings::section().title("Watched Repositories");

    if app.config.repos.is_empty() {
        repo_section = repo_section.add(settings::item(
            "No repositories monitored yet.",
            button::suggested("+ Add Repository Folder").on_press(Message::PickFolder),
        ));
    } else {
        for (idx, repo) in app.config.repos.iter().enumerate() {
            let repo_layout = app.repos_data.get(&repo.path);
            let has_uncommitted = repo_layout.is_some_and(|l| l.has_uncommitted_changes);

            let status_badge = if has_uncommitted {
                text("● dirty").size(12)
            } else {
                text("○ clean").size(12)
            };

            let repo_color = repo
                .color
                .as_deref()
                .and_then(parse_hex_color)
                .unwrap_or(cosmic::iced::Color::from_rgb(0.4, 0.75, 1.0));

            let color_preview = text("●").size(14).class(repo_color);

            let mut color_chips = row![].spacing(4).align_y(cosmic::iced::Alignment::Center);
            for &(name, hex) in REPO_COLOR_PRESETS {
                let is_selected = repo.color.as_deref() == Some(hex);
                let label = if is_selected {
                    format!("● {name}")
                } else {
                    name.to_string()
                };
                let btn = if is_selected {
                    button::suggested(label)
                        .on_press(Message::SetRepoColor(idx, Some(hex.to_string())))
                } else {
                    button::standard(label)
                        .on_press(Message::SetRepoColor(idx, Some(hex.to_string())))
                };
                color_chips = color_chips.push(btn);
            }

            let hud_toggle = toggler(repo.show_on_hud)
                .on_toggle(move |enabled| Message::ToggleHud(idx, enabled));

            let open_btn =
                button::standard("Open").on_press(Message::LaunchExternalClient(repo.path.clone()));

            let remove_btn = button::destructive("✕").on_press(Message::RemoveRepo(idx));

            let controls = row![
                color_preview,
                color_chips,
                status_badge,
                text("HUD:").size(12),
                hud_toggle,
                open_btn,
                remove_btn,
            ]
            .spacing(6)
            .align_y(cosmic::iced::Alignment::Center);

            let item_row = settings::item::builder(&repo.name)
                .description(repo.path.to_string_lossy().to_string())
                .control(container(controls));

            repo_section = repo_section.add(item_row);
        }

        repo_section = repo_section.add(settings::item(
            "Add another folder to watch:",
            button::suggested("+ Add Repository Folder").on_press(Message::PickFolder),
        ));
    }
    sections = sections.push(repo_section);

    // 5. Active Repo Commit Graph Section
    if let Some(active_repo) = app.config.repos.get(app.active_repo_idx) {
        let mut graph_section =
            settings::section().title(format!("Activity Graph: {}", active_repo.name));

        if let Some(layout) = app.repos_data.get(&active_repo.path) {
            graph_section =
                graph_section.add(container(view_graph(layout.clone(), 1.0)).padding(8));
        } else {
            graph_section = graph_section.add(
                container(text("Scanning git repository commit history...").size(12)).padding(8),
            );
        }
        sections = sections.push(graph_section);
    }

    if is_window {
        let subtitle = text("Calm peripheral Git activity monitor for COSMIC Desktop").size(13);

        let footer = row![
            cosmic::iced::widget::space::horizontal(),
            button::destructive("Stop Git HUD").on_press(Message::QuitApp),
        ];

        column![subtitle, sections, footer]
            .spacing(16)
            .width(Length::Fill)
            .into()
    } else {
        let footer = row![
            cosmic::iced::widget::space::horizontal(),
            button::destructive("Stop Git HUD").on_press(Message::QuitApp),
        ];
        column![sections, footer]
            .spacing(12)
            .width(Length::Fixed(440.0))
            .into()
    }
}

/// Render desktop application window content when launched standalone.
pub fn view_settings_window(app: &GitHudApp) -> Element<'_, Message> {
    let content = build_settings_content(app, true);
    scrollable(container(content).padding(20).width(Length::Fill)).into()
}

/// Render applet popup when triggered from panel tray.
pub fn view_popup(app: &GitHudApp) -> Element<'_, cosmic::Action<Message>> {
    let content = build_settings_content(app, false);
    let scroll = scrollable(content).height(Length::Shrink);
    Element::from(app.core.applet.popup_container(scroll)).map(cosmic::Action::App)
}
