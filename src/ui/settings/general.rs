//! General settings: HUD screen position and repo display TTL.

#![forbid(unsafe_code)]

use cosmic::widget::{button, column, container, flex_row, row, settings, spin_button, text};
use cosmic::Element;

use crate::model::{split_ttl, BubbleSize, HudPosition};
use crate::ui::{GitHudApp, Message};

/// Repo-row TTL presets: label plus seconds (`None` = always show).
pub const TTL_PRESETS: &[(&str, Option<u64>)] = &[
    ("Off", None),
    ("5min", Some(5 * 60)),
    ("15min", Some(15 * 60)),
    ("30min", Some(30 * 60)),
    ("1h", Some(3_600)),
    ("6h", Some(6 * 3_600)),
    ("12h", Some(12 * 3_600)),
    ("24h", Some(24 * 3_600)),
    ("48h", Some(48 * 3_600)),
    ("7d", Some(7 * 24 * 3_600)),
];

/// Card block with a left-aligned label and a centered control.
fn card_block<'a>(
    label: impl Into<Element<'a, Message>>,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    container(
        column![
            label.into(),
            container(control.into())
                .width(cosmic::iced::Length::Fill)
                .align_x(cosmic::iced::Alignment::Center),
        ]
        .spacing(cosmic::theme::spacing().space_xs)
        .width(cosmic::iced::Length::Fill),
    )
    .width(cosmic::iced::Length::Fill)
    .into()
}

/// Render the HUD screen position and repository display lifetime cards.
pub fn page(app: &GitHudApp) -> Element<'_, Message> {
    let mut content = column![].spacing(16);

    // --- Screen position ---------------------------------------------------
    let current_pos = app.config.position;
    let make_pos_btn = |pos: HudPosition, label: &'static str| {
        let is_selected = current_pos == pos;
        let label = if is_selected {
            format!("● {label}")
        } else {
            label.to_string()
        };

        let content = text(label)
            .size(11)
            .width(cosmic::iced::Length::Fill)
            .center();
        let btn = if is_selected {
            button::custom(content).class(cosmic::theme::Button::Suggested)
        } else {
            button::custom(content).class(cosmic::theme::Button::Standard)
        };
        btn.width(cosmic::iced::Length::Fixed(100.0))
            .padding([2, 6])
            .on_press(Message::SetHudPosition(pos))
    };

    let pos_grid = column![
        row![
            make_pos_btn(HudPosition::TopLeft, "Top Left"),
            make_pos_btn(HudPosition::TopCenter, "Top Center"),
            make_pos_btn(HudPosition::TopRight, "Top Right"),
        ]
        .spacing(6),
        row![
            make_pos_btn(HudPosition::CenterLeft, "Mid Left"),
            make_pos_btn(HudPosition::Center, "Center"),
            make_pos_btn(HudPosition::CenterRight, "Mid Right"),
        ]
        .spacing(6),
        row![
            make_pos_btn(HudPosition::BottomLeft, "Bottom Left"),
            make_pos_btn(HudPosition::BottomCenter, "Bottom Center"),
            make_pos_btn(HudPosition::BottomRight, "Bottom Right"),
        ]
        .spacing(6),
    ]
    .spacing(6);

    let position_label = column![
        text("Select screen position:"),
        text(
            "For multiple display setups, open GitHUD on the display you want and select \
             the wanted screen position. Select it again if it is already selected."
        )
        .size(11),
    ]
    .spacing(4);

    // --- Bubble size + age shrink -----------------------------------------
    let current_size = app.config.bubble_size;
    let mut size_chips: Vec<Element<'_, Message>> = Vec::new();
    for size in [BubbleSize::Small, BubbleSize::Medium, BubbleSize::Large] {
        let is_active = current_size == size;
        let label = if is_active {
            format!("● {}", size.label())
        } else {
            size.label().to_string()
        };
        let btn = if is_active {
            button::custom(text(label).size(11)).class(cosmic::theme::Button::Suggested)
        } else {
            button::custom(text(label).size(11))
                .class(cosmic::theme::Button::Standard)
                .on_press(Message::SetBubbleSize(size))
        };
        size_chips.push(btn.padding([2, 6]).into());
    }

    let shrink_active = app.config.bubble_age_shrink;
    let shrink_btn = if shrink_active {
        button::custom(text("Shrink").size(11))
            .class(cosmic::theme::Button::Suggested)
            .on_press(Message::SetBubbleAgeShrink(false))
    } else {
        button::custom(text("Shrink").size(11))
            .class(cosmic::theme::Button::Standard)
            .on_press(Message::SetBubbleAgeShrink(true))
    };

    let show_repo_active = app.config.hud_show_repo_name;
    let repo_name_btn = if show_repo_active {
        button::custom(text("Repo Name").size(11))
            .class(cosmic::theme::Button::Suggested)
            .on_press(Message::SetHudShowRepoName(false))
    } else {
        button::custom(text("Repo Name").size(11))
            .class(cosmic::theme::Button::Standard)
            .on_press(Message::SetHudShowRepoName(true))
    };

    size_chips.push(shrink_btn.padding([2, 6]).into());
    size_chips.push(repo_name_btn.padding([2, 6]).into());
    let size_row = flex_row(size_chips).spacing(4);

    let autostart_active = app.autostart_enabled;
    let autostart_btn = if autostart_active {
        button::custom(text("● Auto-start on login").size(11))
            .class(cosmic::theme::Button::Suggested)
            .on_press(Message::ToggleAutostart(false))
    } else {
        button::custom(text("Auto-start on login").size(11))
            .class(cosmic::theme::Button::Standard)
            .on_press(Message::ToggleAutostart(true))
    };
    let autostart_row = container(autostart_btn.padding([2, 8]))
        .width(cosmic::iced::Length::Fill)
        .align_x(cosmic::iced::Alignment::Center);

    let position_block = column![
        card_block(position_label, container(pos_grid).padding(4)),
        autostart_row,
    ]
    .spacing(12);

    content = content.push(
        settings::section()
            .title("GitHUD Position")
            .add(position_block),
    );

    content = content.push(
        settings::section().title("Bubble Size").add(
            container(size_row)
                .width(cosmic::iced::Length::Fill)
                .align_x(cosmic::iced::Alignment::Center)
                .padding(4),
        ),
    );

    // --- Repository display lifetime --------------------------------------
    let current_ttl = app.config.hud_repo_ttl_secs;

    let mut ttl_chips: Vec<Element<'_, Message>> = Vec::new();
    for &(label, value) in TTL_PRESETS {
        let is_active = current_ttl == value;
        let btn_label = if is_active {
            format!("● {label}")
        } else {
            label.to_string()
        };
        let btn = if is_active {
            button::custom(text(btn_label).size(11)).class(cosmic::theme::Button::Suggested)
        } else {
            button::custom(text(btn_label).size(11))
                .class(cosmic::theme::Button::Standard)
                .on_press(Message::SetRepoTtl(value))
        };
        ttl_chips.push(btn.padding([2, 6]).into());
    }
    let ttl_row = flex_row(ttl_chips).spacing(4);

    let (ttl_hours, ttl_minutes, ttl_seconds) = split_ttl(current_ttl);

    let custom_row = row![
        spin_button(
            format!("{ttl_hours} h"),
            ttl_hours,
            1,
            0,
            999,
            Message::SetTtlHours,
        ),
        spin_button(
            format!("{ttl_minutes} min"),
            ttl_minutes,
            1,
            0,
            59,
            Message::SetTtlMinutes,
        ),
        spin_button(
            format!("{ttl_seconds} sec"),
            ttl_seconds,
            1,
            0,
            59,
            Message::SetTtlSeconds,
        ),
    ]
    .spacing(8);

    // Custom H/M/S fields above the presets; both rows centered.
    let ttl_control = column![custom_row, ttl_row]
        .spacing(8)
        .align_x(cosmic::iced::Alignment::Center);

    content = content.push(
        settings::section()
            .title("Repository Display Lifetime")
            .add(card_block(
                text("Hide repository lines after inactivity:"),
                ttl_control,
            )),
    );

    content.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_size_presets_are_s_m_l() {
        let presets = [BubbleSize::Small, BubbleSize::Medium, BubbleSize::Large];
        let labels: Vec<&str> = presets.iter().map(|size| size.label()).collect();
        assert_eq!(labels, vec!["Small", "Medium", "Large"]);
        let scales: Vec<f32> = presets.iter().map(|size| size.scale()).collect();
        assert!(scales[0] < scales[1]);
        assert!(scales[1] < scales[2]);
    }

    #[test]
    fn ttl_presets_start_with_off_and_increase() {
        assert_eq!(TTL_PRESETS[0], ("Off", None));
        let mut last = 0u64;
        for &(_, value) in &TTL_PRESETS[1..] {
            let secs = value.expect("non-off preset carries seconds");
            assert!(secs > last, "presets must increase monotonically");
            last = secs;
        }
    }
}
