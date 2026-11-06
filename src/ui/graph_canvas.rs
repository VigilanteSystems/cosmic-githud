//! Iced canvas renderer for a [`crate::model::DagLayout`].
//!
//! Task 4: circles, cubic Bézier edges, a dashed ghost node when
//! `has_uncommitted_changes` is set, and a `canvas::Cache` cleared only
//! after a git-backend update.

#![forbid(unsafe_code)]

use cosmic::iced::mouse;
use cosmic::iced::widget::canvas::{Cache, Geometry, Path, Program, Stroke, Text};
use cosmic::iced::{Color, Pixels, Point, Rectangle};
use cosmic::widget::canvas;
use cosmic::Element;

use crate::model::DagLayout;

pub const DEFAULT_PALETTE: [Color; 8] = [
    Color::from_rgb(0.28, 0.72, 0.78), // Cyan / Teal
    Color::from_rgb(0.96, 0.47, 0.21), // Orange
    Color::from_rgb(0.61, 0.35, 0.71), // Purple
    Color::from_rgb(0.18, 0.80, 0.44), // Green
    Color::from_rgb(0.95, 0.77, 0.06), // Yellow
    Color::from_rgb(0.91, 0.30, 0.24), // Red
    Color::from_rgb(0.20, 0.60, 0.86), // Blue
    Color::from_rgb(0.90, 0.49, 0.13), // Amber
];

#[derive(Clone, Debug)]
pub struct CanvasConfig {
    pub origin_x: f32,
    pub origin_y: f32,
    pub lane_width: f32,
    pub row_height: f32,
    pub node_radius: f32,
}

impl Default for CanvasConfig {
    fn default() -> Self {
        Self {
            origin_x: 20.0,
            origin_y: 28.0,
            lane_width: 16.0,
            row_height: 24.0,
            node_radius: 4.5,
        }
    }
}

/// Calculate the canvas position of a node at `(lane, row)`.
#[must_use]
pub fn node_position(config: &CanvasConfig, lane: usize, row: usize) -> Point {
    Point::new(
        config.origin_x + lane as f32 * config.lane_width,
        config.origin_y + row as f32 * config.row_height,
    )
}

/// Calculate the canvas position of the dirty ghost node at row -1.
#[must_use]
pub fn ghost_node_position(config: &CanvasConfig, head_lane: usize) -> Point {
    Point::new(
        config.origin_x + head_lane as f32 * config.lane_width,
        config.origin_y - config.row_height * 0.75,
    )
}

/// Calculate cubic Bézier control points for transitions between lanes.
#[must_use]
pub fn bezier_control_points(start: Point, end: Point) -> (Point, Point) {
    let dy = end.y - start.y;
    let cp1 = Point::new(start.x, start.y + dy * 0.5);
    let cp2 = Point::new(end.x, start.y + dy * 0.5);
    (cp1, cp2)
}

pub struct DagGraphCanvas {
    layout: DagLayout,
    config: CanvasConfig,
    cache: Cache,
    opacity: f32,
}

impl DagGraphCanvas {
    #[must_use]
    pub fn new(layout: DagLayout) -> Self {
        Self {
            layout,
            config: CanvasConfig::default(),
            cache: Cache::new(),
            opacity: 1.0,
        }
    }

    #[must_use]
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// Clear cache to trigger re-render on git update.
    pub fn invalidate(&mut self) {
        self.cache.clear();
    }

    /// Calculate the minimum required height to display all nodes.
    #[must_use]
    pub fn min_height(&self) -> f32 {
        let count = self.layout.nodes.len().max(1);
        self.config.origin_y + (count + 1) as f32 * self.config.row_height
    }
}

impl<Message> Program<Message, cosmic::Theme, cosmic::Renderer> for DagGraphCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        _theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let content = self.cache.draw(renderer, bounds.size(), |frame| {
            let config = &self.config;

            // Draw edges
            for edge in &self.layout.edges {
                let from_pos = node_position(config, edge.from_lane, edge.from_row);
                let to_pos = node_position(config, edge.to_lane, edge.to_row);
                let mut stroke_color = DEFAULT_PALETTE[edge.color_idx % DEFAULT_PALETTE.len()];
                stroke_color.a *= self.opacity;

                let stroke = Stroke::default()
                    .with_color(stroke_color)
                    .with_width(2.0);

                if edge.from_lane == edge.to_lane {
                    let path = Path::line(from_pos, to_pos);
                    frame.stroke(&path, stroke);
                } else {
                    let (cp1, cp2) = bezier_control_points(from_pos, to_pos);
                    let path = Path::new(|builder| {
                        builder.move_to(from_pos);
                        builder.bezier_curve_to(cp1, cp2, to_pos);
                    });
                    frame.stroke(&path, stroke);
                }
            }

            let mut head_lane = 0;

            // Draw nodes
            for node in &self.layout.nodes {
                let pos = node_position(config, node.lane, node.row);
                if node.commit.is_head {
                    head_lane = node.lane;
                }

                let mut node_color = DEFAULT_PALETTE[node.color_idx % DEFAULT_PALETTE.len()];
                node_color.a *= self.opacity;

                // Fill circle
                let circle = Path::circle(pos, config.node_radius);
                frame.fill(&circle, node_color);

                // If HEAD, draw outer ring
                if node.commit.is_head {
                    let mut ring_color = Color::WHITE;
                    ring_color.a *= self.opacity;
                    let ring = Path::circle(pos, config.node_radius + 2.0);
                    frame.stroke(
                        &ring,
                        Stroke::default().with_color(ring_color).with_width(1.5),
                    );
                }

                // Draw commit text
                let text_x = config.origin_x + (self.layout.max_lanes + 1) as f32 * config.lane_width + 8.0;
                let short_hash = if node.commit.id.0.len() >= 7 {
                    &node.commit.id.0[..7]
                } else {
                    &node.commit.id.0
                };

                let mut text_color = Color::from_rgb(0.9, 0.9, 0.9);
                text_color.a *= self.opacity;

                let mut label_str = format!("{short_hash} {}", node.commit.summary);
                if let Some(ref badge) = node.commit.agent_badge {
                    label_str.push_str(&format!(" [{badge}]"));
                }
                if !node.commit.branches.is_empty() {
                    label_str.push_str(&format!(" ({})", node.commit.branches.join(", ")));
                }

                frame.fill_text(Text {
                    content: label_str,
                    position: Point::new(text_x, pos.y - 7.0),
                    color: text_color,
                    size: Pixels(11.0),
                    ..Default::default()
                });
            }

            // Draw ghost node if uncommitted changes exist
            if self.layout.has_uncommitted_changes {
                let ghost_pos = ghost_node_position(config, head_lane);
                let head_pos = node_position(config, head_lane, 0);

                let mut ghost_color = Color::from_rgb(0.98, 0.65, 0.22);
                ghost_color.a *= self.opacity;

                // Dashed connecting line
                let line_path = Path::line(ghost_pos, head_pos);
                frame.stroke(
                    &line_path,
                    Stroke::default()
                        .with_color(ghost_color)
                        .with_width(1.5),
                );

                // Ghost node circle with outline
                let circle = Path::circle(ghost_pos, config.node_radius);
                frame.stroke(
                    &circle,
                    Stroke::default()
                        .with_color(ghost_color)
                        .with_width(2.0),
                );

                let text_x = config.origin_x + (self.layout.max_lanes + 1) as f32 * config.lane_width + 8.0;
                frame.fill_text(Text {
                    content: "* Working tree changes (uncommitted)".to_string(),
                    position: Point::new(text_x, ghost_pos.y - 7.0),
                    color: ghost_color,
                    size: Pixels(11.0),
                    ..Default::default()
                });
            }
        });

        vec![content]
    }
}

/// Helper function to create an iced canvas Element for a DAG layout.
#[must_use]
pub fn view_graph<'a, Message: 'static>(
    layout: DagLayout,
    opacity: f32,
) -> Element<'a, Message> {
    let min_h = {
        let count = layout.nodes.len().max(1);
        28.0 + (count + 1) as f32 * 24.0
    };
    canvas(DagGraphCanvas::new(layout).with_opacity(opacity))
        .width(cosmic::iced::Length::Fill)
        .height(cosmic::iced::Length::Fixed(min_h))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_node_positions_linearly() {
        let config = CanvasConfig::default();
        let p0 = node_position(&config, 0, 0);
        let p1 = node_position(&config, 1, 1);

        assert_eq!(p0.x, config.origin_x);
        assert_eq!(p0.y, config.origin_y);
        assert_eq!(p1.x, config.origin_x + config.lane_width);
        assert_eq!(p1.y, config.origin_y + config.row_height);
    }

    #[test]
    fn calculates_ghost_node_above_head() {
        let config = CanvasConfig::default();
        let head_p = node_position(&config, 0, 0);
        let ghost_p = ghost_node_position(&config, 0);

        assert_eq!(ghost_p.x, head_p.x);
        assert!(ghost_p.y < head_p.y, "ghost node must be above row 0");
    }

    #[test]
    fn calculates_smooth_bezier_control_points() {
        let start = Point::new(20.0, 20.0);
        let end = Point::new(40.0, 60.0);
        let (cp1, cp2) = bezier_control_points(start, end);

        assert_eq!(cp1.x, start.x);
        assert_eq!(cp2.x, end.x);
        assert_eq!(cp1.y, 40.0);
        assert_eq!(cp2.y, 40.0);
    }
}
