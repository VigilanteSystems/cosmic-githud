//! Custom color picker panel: saturation/value square, rainbow hue strip,
//! hex field, 64-swatch palette, and Save/Cancel. No Hex/RGB tabs.

#![forbid(unsafe_code)]

use std::rc::Rc;

use cosmic::iced::mouse;
use cosmic::iced::widget::canvas::{Frame, Path, Program, Stroke};
use cosmic::iced::{Color, Point, Rectangle, Size};
use cosmic::widget::{button, canvas, column, container, row, slider, text, text_input};
use cosmic::Element;

use crate::model::{hsv_to_color, parse_hex_color, SWATCH_GRID_64};
use crate::ui::{ColorTarget, GitHudApp, Message};

/// Canvas state: whether the pointer is dragging inside the SV square.
#[derive(Default)]
pub struct SvState {
    dragging: bool,
}

/// Saturation/value square at a fixed hue.
pub struct SvSquare {
    pub hue: f32,
    pub sat: f32,
    pub val: f32,
}

impl SvSquare {
    fn msg_from_point(&self, point: Point, bounds: Rectangle) -> Message {
        let s = (point.x / bounds.width).clamp(0.0, 1.0);
        let v = (1.0 - point.y / bounds.height).clamp(0.0, 1.0);
        Message::SetPickerSv(s, v)
    }
}

impl Program<Message, cosmic::Theme, cosmic::Renderer> for SvSquare {
    type State = SvState;

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        _theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let step = 2.0;
        let mut y = 0.0;
        while y < bounds.height {
            let value = 1.0 - y / bounds.height;
            let mut x = 0.0;
            while x < bounds.width {
                let saturation = x / bounds.width;
                frame.fill_rectangle(
                    Point::new(x, y),
                    Size::new(step, step),
                    hsv_to_color(self.hue, saturation, value),
                );
                x += step;
            }
            y += step;
        }

        // Selection handle.
        let handle = Point::new(self.sat * bounds.width, (1.0 - self.val) * bounds.height);
        frame.fill(
            &Path::circle(handle, 6.0),
            Color::from_rgba(1.0, 1.0, 1.0, 0.9),
        );
        frame.stroke(
            &Path::circle(handle, 6.0),
            Stroke::default().with_color(Color::from_rgba(0.0, 0.0, 0.0, 0.6)),
        );

        vec![frame.into_geometry()]
    }

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(point) = cursor.position_in(bounds) {
                    state.dragging = true;
                    return Some(canvas::Action::publish(self.msg_from_point(point, bounds)));
                }
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) if state.dragging => {
                if let Some(point) = cursor.position_in(bounds) {
                    return Some(canvas::Action::publish(self.msg_from_point(point, bounds)));
                }
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.dragging = false;
            }
            _ => {}
        }
        None
    }
}

/// Rainbow-gradient slider class for the hue strip.
fn rainbow_slider_class() -> cosmic::theme::iced::Slider {
    fn make() -> Rc<dyn Fn(&cosmic::Theme) -> cosmic::widget::slider::Style> {
        Rc::new(|theme: &cosmic::Theme| {
            let mut style = cosmic::widget::slider::Catalog::style(
                theme,
                &cosmic::theme::iced::Slider::default(),
                cosmic::widget::slider::Status::Active,
            );

            let gradient = cosmic::iced::Background::Gradient(cosmic::iced::Gradient::Linear(
                cosmic::iced::gradient::Linear::new(cosmic::iced::Radians(90.0)).add_stops(
                    (0..=7).map(|i| {
                        let hue = i as f32 * 360.0 / 7.0;
                        cosmic::iced::gradient::ColorStop {
                            color: hsv_to_color(hue, 1.0, 1.0),
                            offset: i as f32 / 7.0,
                        }
                    }),
                ),
            ));

            style.rail.backgrounds = (gradient, gradient);
            style.rail.width = 10.0;
            style
        })
    }

    cosmic::theme::iced::Slider::Custom {
        active: make(),
        hovered: make(),
        dragging: make(),
    }
}

/// 8x8 palette grid, highlighting the current hex.
fn swatch_grid(current_hex: &str) -> Element<'_, Message> {
    let mut grid = column![].spacing(2);
    for chunk in SWATCH_GRID_64.chunks(8) {
        let mut line = row![].spacing(2);
        for &hex in chunk {
            let color = parse_hex_color(hex).unwrap_or(Color::WHITE);
            let is_active = current_hex.eq_ignore_ascii_case(hex);
            let btn = if is_active {
                button::custom(text("●").size(24).class(color))
                    .class(cosmic::theme::Button::Suggested)
                    .padding([0, 1])
            } else {
                button::custom(text("●").size(24).class(color))
                    .class(cosmic::theme::Button::Standard)
                    .padding([0, 1])
            };
            line = line.push(btn.on_press(Message::SelectPickerSwatch(hex.to_string())));
        }
        grid = grid.push(line);
    }
    grid.into()
}

/// The full color picker panel, shown while a picker is open.
pub fn color_panel(app: &GitHudApp) -> Option<Element<'_, Message>> {
    app.active_color_target?;

    let current = parse_hex_color(&app.picker_hex).unwrap_or(Color::WHITE);

    let square = canvas(SvSquare {
        hue: app.picker_hue,
        sat: app.picker_sat,
        val: app.picker_val,
    })
    .width(cosmic::iced::Length::Fixed(300.0))
    .height(cosmic::iced::Length::Fixed(200.0));

    let rainbow = slider(0.0..=360.0, app.picker_hue, Message::SetPickerHue)
        .step(1.0)
        .width(cosmic::iced::Length::Fixed(300.0))
        .class(rainbow_slider_class());

    let hex_row = row![
        text("●").size(18).class(current),
        text_input("#RRGGBB", &app.picker_hex)
            .on_input(Message::SetPickerHex)
            .width(cosmic::iced::Length::Fixed(120.0)),
    ]
    .spacing(8)
    .align_y(cosmic::iced::Alignment::Center);

    // Backdrop targets also expose their opacity in the picker.
    let backdrop_opacity = match app.active_color_target {
        Some(ColorTarget::HudBg) => Some(app.config.hud_bg_opacity.unwrap_or(0.85)),
        Some(ColorTarget::RepoBg(idx)) => Some(
            app.config
                .repos
                .get(idx)
                .and_then(|r| r.bg_opacity)
                .or(app.config.hud_bg_opacity)
                .unwrap_or(0.85),
        ),
        _ => None,
    };

    let mut left = column![square, rainbow, hex_row].spacing(8);
    if let Some(opacity) = backdrop_opacity {
        left = left.push(
            column![
                text(format!("Opacity: {:.0}%", opacity * 100.0)).size(11),
                slider(0.0..=1.0, opacity, Message::SetPickerOpacity)
                    .step(0.01)
                    .width(cosmic::iced::Length::Fixed(300.0)),
            ]
            .spacing(4),
        );
    }

    let buttons = container(
        row![
            button::standard("Cancel").on_press(Message::CloseColorPicker),
            button::suggested("Save").on_press(Message::ApplyPicker),
        ]
        .spacing(8),
    )
    .width(cosmic::iced::Length::Fill)
    .align_x(cosmic::iced::Alignment::Center);

    let right = swatch_grid(&app.picker_hex);

    Some(
        container(column![row![left, right].spacing(16), buttons].spacing(8))
            .padding(12)
            .class(cosmic::theme::Container::Dialog(true))
            .into(),
    )
}
