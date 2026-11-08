//! Appearance settings: HUD color text, backdrop presets, opacity, and color picker.

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{button, column, container, row, settings, slider, text, toggler};
use cosmic::Element;

use crate::model::{parse_hex_color, HUD_BG_PRESETS};
use crate::ui::hud_view::resolve_hud_background;
use crate::ui::settings::color_picker;
use crate::ui::{ColorTarget, GitHudApp, Message};

/// Render the Appearance settings page.
pub fn page(app: &GitHudApp) -> Element<'_, Message> {
    let mut content = column![].spacing(16);

    let color_text_toggle =
        toggler(app.config.color_commit_text).on_toggle(Message::ToggleColorCommitText);

    let hud_bg_toggle = toggler(app.config.hud_bubble_bg).on_toggle(Message::ToggleHudBubbleBg);

    let section = settings::section()
        .title("HUD Appearance & Colors")
        .add(settings::item(
            "Color commit text on HUD using repository color:",
            container(color_text_toggle),
        ))
        .add(settings::item(
            "Enable HUD commit bubble backdrop background:",
            container(hud_bg_toggle),
        ));
    content = content.push(section);

    if app.config.hud_bubble_bg {
        content = content.push(background_section(app));
    }

    if app.active_color_target == Some(ColorTarget::HudBg) {
        if let Some(picker) = color_picker::build(app) {
            content = content.push(picker);
        }
    }

    content.into()
}

/// Presets, opacity, custom tint, and a live HUD preview.
fn background_section(app: &GitHudApp) -> Element<'_, Message> {
    let current_bg = app.config.hud_bg_color.as_deref().unwrap_or("#14141e");
    let current_opacity = app.config.hud_bg_opacity.unwrap_or(0.85);

    // Preset grid: 3 chips per row.
    let mut preset_col = column![].spacing(6);
    for chunk in HUD_BG_PRESETS.chunks(3) {
        let mut preset_row = row![].spacing(8);
        for preset in chunk {
            let is_selected = current_bg.eq_ignore_ascii_case(preset.rgb)
                && (current_opacity - preset.default_opacity).abs() < 0.01;
            let swatch_color = parse_hex_color(preset.rgb).unwrap_or(cosmic::iced::Color::WHITE);
            let label = if is_selected {
                format!("● {}", preset.name)
            } else {
                preset.name.to_string()
            };
            let chip_content =
                row![text("●").size(12).class(swatch_color), text(label).size(12),].spacing(4);

            let chip = if is_selected {
                button::custom(chip_content)
                    .class(cosmic::theme::Button::Suggested)
                    .padding([2, 8])
                    .on_press(Message::SelectHudBgPreset(
                        preset.rgb.to_string(),
                        preset.default_opacity,
                    ))
            } else {
                button::custom(chip_content)
                    .class(cosmic::theme::Button::Standard)
                    .padding([2, 8])
                    .on_press(Message::SelectHudBgPreset(
                        preset.rgb.to_string(),
                        preset.default_opacity,
                    ))
            };
            preset_row = preset_row.push(chip);
        }
        preset_col = preset_col.push(preset_row);
    }

    // Opacity slider.
    let opacity_slider = slider(0.0..=1.0, current_opacity, Message::SetHudBgOpacity)
        .step(0.01)
        .width(Length::Fill);
    let opacity_block = column![
        text(format!("Backdrop Opacity: {:.0}%", current_opacity * 100.0)).size(12),
        opacity_slider,
    ]
    .spacing(6);

    // Custom tint trigger.
    let bg_color = parse_hex_color(current_bg)
        .unwrap_or(cosmic::iced::Color::from_rgba(0.08, 0.08, 0.12, 0.85));
    let is_picker_open = app.active_color_target == Some(ColorTarget::HudBg);
    let bg_btn_content = row![
        text("●").size(14).class(bg_color),
        text(" Custom Tint").size(12)
    ]
    .spacing(6);
    let bg_color_btn = if is_picker_open {
        button::custom(bg_btn_content)
            .class(cosmic::theme::Button::Suggested)
            .on_press(Message::CloseColorPicker)
    } else {
        button::custom(bg_btn_content)
            .class(cosmic::theme::Button::Standard)
            .on_press(Message::OpenColorPicker(ColorTarget::HudBg))
    };

    // Live preview of the resolved backdrop.
    let (rgb, alpha) = resolve_hud_background(&app.config);
    let preview_bg = cosmic::iced::Color::from_rgba(rgb.r, rgb.g, rgb.b, alpha);
    let border_color = cosmic::iced::Color::from_rgba(1.0, 1.0, 1.0, 0.08);
    let dot_color = cosmic::iced::Color::from_rgb(0.4, 0.75, 1.0);

    let preview = container(
        row![
            text("●").size(11).class(dot_color),
            text("abc1234").size(10),
            text("[Claude]").size(11),
            text("Glassmorphic HUD preview").size(11),
            text("now").size(10),
        ]
        .spacing(6),
    )
    .padding([6, 10])
    .class(cosmic::theme::Container::custom(move |_| {
        cosmic::iced::widget::container::Style {
            background: Some(cosmic::iced::Background::Color(preview_bg)),
            border: cosmic::iced::Border {
                radius: 8.0.into(),
                color: border_color,
                width: 1.0,
            },
            ..Default::default()
        }
    }));

    settings::section()
        .title("Backdrop & Transparency")
        .add(settings::item(
            "Preset (glassmorphism and solid tints):",
            container(preset_col).padding(4),
        ))
        .add(settings::item(
            "Transparency:",
            container(opacity_block).padding(4),
        ))
        .add(settings::item(
            "Custom backdrop tint:",
            container(bg_color_btn).padding(4),
        ))
        .add(settings::item(
            "Live preview:",
            container(preview).padding(4),
        ))
        .into()
}
