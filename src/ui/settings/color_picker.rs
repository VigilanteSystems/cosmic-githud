//! Shared color picker used by appearance (HUD backdrop) and repositories (repo color).

#![forbid(unsafe_code)]

use cosmic::iced::Length;
use cosmic::widget::{button, column, container, row, settings, slider, text, text_input};
use cosmic::Element;

use crate::model::{parse_hex_color, SWATCH_GRID_64};
use crate::ui::{ColorTarget, GitHudApp, Message};

/// Build the color picker section, or `None` when no picker is open.
pub fn build(app: &GitHudApp) -> Option<Element<'_, Message>> {
    let target = app.active_color_target?;

    let (target_title, current_hex) = match target {
        ColorTarget::Repo(idx) => {
            let name = app
                .config
                .repos
                .get(idx)
                .map(|r| r.name.as_str())
                .unwrap_or("Repository");
            let hex = app
                .config
                .repos
                .get(idx)
                .and_then(|r| r.color.clone())
                .unwrap_or_else(|| "#4ade80".to_string());
            (format!("Color Picker: {name}"), hex)
        }
        ColorTarget::HudBg => {
            let hex = app
                .config
                .hud_bg_color
                .clone()
                .unwrap_or_else(|| "#14141e".to_string());
            ("Color Picker: HUD Bubble Backdrop".to_string(), hex)
        }
    };

    let current_color =
        parse_hex_color(&current_hex).unwrap_or(cosmic::iced::Color::from_rgb(0.4, 0.75, 1.0));

    let preview_badge = row![
        text("●").size(24).class(current_color),
        text(current_hex.clone()).size(14),
    ]
    .spacing(8)
    .align_y(cosmic::iced::Alignment::Center);

    let hex_input = text_input("#RRGGBB", &app.color_hex_input)
        .on_input(Message::SetColorHexInput)
        .width(Length::Fixed(120.0));

    let reset_btn = button::standard("Default").on_press(Message::ResetTargetColor);
    let done_btn = button::suggested("Done").on_press(Message::CloseColorPicker);

    let top_controls = row![
        preview_badge,
        cosmic::widget::space::horizontal(),
        hex_input,
        reset_btn,
        done_btn,
    ]
    .spacing(8)
    .align_y(cosmic::iced::Alignment::Center);

    // Rainbow Hue Slider (0.0 ..= 360.0)
    let hue_slider = slider(0.0..=360.0, app.color_hue, Message::SetColorHue)
        .step(1.0)
        .width(Length::Fill);

    let rainbow_row = column![
        text(format!(
            "Rainbow Strip Hue Slider ({:.0}° - drag to sweep full spectrum):",
            app.color_hue
        ))
        .size(12),
        hue_slider,
    ]
    .spacing(6);

    // 64-Swatch Grid (8 columns x 8 rows)
    let mut swatch_col = column![].spacing(3);
    for chunk in SWATCH_GRID_64.chunks(8) {
        let mut swatch_row = row![].spacing(3);
        for &hex in chunk {
            let is_active = current_hex.eq_ignore_ascii_case(hex);
            let swatch_color = parse_hex_color(hex).unwrap_or(cosmic::iced::Color::WHITE);

            let swatch_content = text("●").size(15).class(swatch_color);
            let chip = if is_active {
                button::custom(swatch_content)
                    .class(cosmic::theme::Button::Suggested)
                    .padding([2, 6])
                    .on_press(Message::SelectColorSwatch(hex.to_string()))
            } else {
                button::custom(swatch_content)
                    .class(cosmic::theme::Button::Standard)
                    .padding([2, 6])
                    .on_press(Message::SelectColorSwatch(hex.to_string()))
            };
            swatch_row = swatch_row.push(chip);
        }
        swatch_col = swatch_col.push(swatch_row);
    }

    let swatches_block = column![
        text("64 Color Swatches (8x8 palette grid - click to select):").size(12),
        swatch_col,
    ]
    .spacing(6);

    let picker_section = settings::section()
        .title(target_title)
        .add(settings::item(
            "Current Color & Custom Hex:",
            container(top_controls).padding(4),
        ))
        .add(settings::item(
            "Rainbow Hue Strip:",
            container(rainbow_row).padding(4),
        ))
        .add(settings::item(
            "Palette Swatches:",
            container(swatches_block).padding(4),
        ));

    Some(picker_section.into())
}
