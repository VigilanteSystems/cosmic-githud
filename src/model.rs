//! Shared contracts for the git backend, config, and both window surfaces.
//!
//! `has_uncommitted_changes` stays `false` inside [`crate::git_backend::layout::compute_layout`].
//! The index watcher (Task 2) sets that flag on the layout it already built.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Current wall-clock time as unix seconds.
#[must_use]
pub fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitId(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HudPosition {
    #[default]
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
    CenterLeft,
    CenterRight,
    TopCenter,
    BottomCenter,
    Center,
}

/// Global HUD bubble size preset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BubbleSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl BubbleSize {
    /// Geometry multiplier applied to every HUD bubble.
    #[must_use]
    pub fn scale(self) -> f32 {
        match self {
            Self::Small => 1.0,
            Self::Medium => 1.25,
            Self::Large => 1.45,
        }
    }

    /// Label used by the settings buttons.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GitHudConfig {
    pub repos: Vec<WatchedRepo>,
    /// Commits drawn on the desktop HUD. `0` is the derived default; Task 3
    /// treats that as 8 when creating a fresh config.
    pub max_commits_hud: usize,
    /// Desktop HUD anchor position on screen.
    #[serde(default)]
    pub position: HudPosition,
    /// Whether to color the commit text on the HUD using the repository color.
    #[serde(default)]
    pub color_commit_text: bool,
    /// Whether to draw a backdrop background on HUD commit bubbles.
    #[serde(default)]
    pub hud_bubble_bg: bool,
    /// Custom background tint for HUD commit bubbles in 6-digit hex (e.g., "#14141e").
    /// Legacy 8-digit values are still accepted; alpha is derived via `hud_bg_opacity`.
    #[serde(default)]
    pub hud_bg_color: Option<String>,
    /// Backdrop transparency in `0.0..=1.0`. `None` derives from the hex alpha
    /// (legacy) or falls back to the default `0.85`.
    #[serde(default)]
    pub hud_bg_opacity: Option<f32>,
    /// Global repo-row time-to-live on the HUD, in seconds. `None` = always show.
    #[serde(default)]
    pub hud_repo_ttl_secs: Option<u64>,
    /// Global bubble size preset for all HUD bubbles.
    #[serde(default)]
    pub bubble_size: BubbleSize,
    /// Shrink bubbles as they fade with age.
    #[serde(default = "default_true")]
    pub bubble_age_shrink: bool,
    /// Whether to display the repository name instead of the commit message in HUD bubbles.
    #[serde(default)]
    pub hud_show_repo_name: bool,
}

impl Default for GitHudConfig {
    fn default() -> Self {
        Self {
            repos: Vec::new(),
            max_commits_hud: 0,
            position: HudPosition::default(),
            color_commit_text: false,
            hud_bubble_bg: false,
            hud_bg_color: None,
            hud_bg_opacity: None,
            hud_repo_ttl_secs: None,
            bubble_size: BubbleSize::default(),
            bubble_age_shrink: true,
            hud_show_repo_name: false,
        }
    }
}

/// A named background preset: a tint plus a default opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HudBgPreset {
    pub name: &'static str,
    pub rgb: &'static str,
    pub default_opacity: f32,
}

/// Curated HUD backdrop presets. Glassmorphism presets use a lower default
/// opacity plus the hairline border applied at render time.
pub const HUD_BG_PRESETS: &[HudBgPreset] = &[
    HudBgPreset {
        name: "Glass Dark",
        rgb: "#14141e",
        default_opacity: 0.72,
    },
    HudBgPreset {
        name: "Glass Teal",
        rgb: "#0f2a2a",
        default_opacity: 0.68,
    },
    HudBgPreset {
        name: "Glass Slate",
        rgb: "#1e293b",
        default_opacity: 0.70,
    },
    HudBgPreset {
        name: "Slate",
        rgb: "#1e293b",
        default_opacity: 0.85,
    },
    HudBgPreset {
        name: "Pitch Black",
        rgb: "#050505",
        default_opacity: 0.94,
    },
    HudBgPreset {
        name: "Midnight",
        rgb: "#0f172a",
        default_opacity: 0.94,
    },
    HudBgPreset {
        name: "Charcoal",
        rgb: "#262626",
        default_opacity: 0.90,
    },
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WatchedRepo {
    pub name: String,
    pub path: PathBuf,
    pub show_on_hud: bool,
    /// Custom color hex code assigned to the repository (e.g., "#4ade80").
    #[serde(default)]
    pub color: Option<String>,
    /// Per-repo HUD backdrop tint; `None` falls back to the global tint.
    #[serde(default)]
    pub bg_color: Option<String>,
    /// Per-repo HUD backdrop opacity; `None` falls back to the global opacity.
    #[serde(default)]
    pub bg_opacity: Option<f32>,
}

/// Curated vibrant color presets for repositories.
pub const REPO_COLOR_PRESETS: &[(&str, &str)] = &[
    ("Green", "#4ade80"),
    ("Blue", "#60a5fa"),
    ("Purple", "#c084fc"),
    ("Orange", "#fb923c"),
    ("Red", "#f87171"),
    ("Yellow", "#facc15"),
    ("Cyan", "#22d3ee"),
    ("Pink", "#f472b6"),
];

/// 64 curated color swatches across an 8x8 rainbow spectrum plus neutrals.
pub const SWATCH_GRID_64: &[&str] = &[
    // Row 1: Light Pastel
    "#fca5a5", "#fdba74", "#fde047", "#86efac", "#67e8f9", "#93c5fd", "#c4b5fd", "#f472b6",
    // Row 2: Vibrant Bright
    "#ef4444", "#f97316", "#eab308", "#22c55e", "#06b6d4", "#3b82f6", "#8b5cf6", "#ec4899",
    // Row 3: Rich Primary
    "#dc2626", "#ea580c", "#ca8a04", "#16a34a", "#0891b2", "#2563eb", "#7c3aed", "#db2777",
    // Row 4: Deep Neon
    "#b91c1c", "#c2410c", "#a16207", "#15803d", "#0e7490", "#1d4ed8", "#6d28d9", "#be185d",
    // Row 5: Deep Dark
    "#991b1b", "#9a3412", "#854d0e", "#166534", "#155e75", "#1e40af", "#5b21b6", "#9d174d",
    // Row 6: Earth / Muted
    "#7f1d1d", "#7c2d12", "#713f12", "#14532d", "#164e63", "#1e3a8a", "#4c1d95", "#831843",
    // Row 7: Night Glass
    "#450a0a", "#431407", "#422006", "#052e16", "#083344", "#172554", "#2e1065", "#500724",
    // Row 8: Monochrome Grayscale
    "#ffffff", "#cbd5e1", "#94a3b8", "#64748b", "#475569", "#334155", "#1e293b", "#0f172a",
];

/// Converts HSV (hue 0..=360, saturation 0..=1, value 0..=1) into a color.
#[must_use]
pub fn hsv_to_color(h: f32, s: f32, v: f32) -> cosmic::iced::Color {
    let c = v * s;
    let h_prime = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - ((h_prime % 2.0) - 1.0).abs());
    let m = v - c;

    let (r1, g1, b1) = if h_prime < 1.0 {
        (c, x, 0.0)
    } else if h_prime < 2.0 {
        (x, c, 0.0)
    } else if h_prime < 3.0 {
        (0.0, c, x)
    } else if h_prime < 4.0 {
        (0.0, x, c)
    } else if h_prime < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    cosmic::iced::Color::from_rgb(
        (r1 + m).clamp(0.0, 1.0),
        (g1 + m).clamp(0.0, 1.0),
        (b1 + m).clamp(0.0, 1.0),
    )
}

/// Converts HSV (hue 0..=360, saturation 0..=1, value 0..=1) into a `#RRGGBB` hex string.
#[must_use]
pub fn hsv_to_hex(h: f32, s: f32, v: f32) -> String {
    let c = hsv_to_color(h, s, v);

    format!(
        "#{:02x}{:02x}{:02x}",
        (c.r * 255.0).round() as u8,
        (c.g * 255.0).round() as u8,
        (c.b * 255.0).round() as u8,
    )
}

/// Extracts Hue, Saturation, and Value from a [`cosmic::iced::Color`].
#[must_use]
pub fn color_to_hsv(c: cosmic::iced::Color) -> (f32, f32, f32) {
    let r = c.r;
    let g = c.g;
    let b = c.b;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta <= 0.00001 {
        0.0
    } else if (max - r).abs() < 0.00001 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() < 0.00001 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };

    let s = if max <= 0.00001 { 0.0 } else { delta / max };
    let v = max;

    (h, s, v)
}

/// Convert a [`cosmic::iced::Color`] into a 6-digit `#RRGGBB` hex string.
#[must_use]
pub fn color_to_hex(c: cosmic::iced::Color) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

/// Split a TTL duration in seconds into `(hours, minutes, seconds)`.
#[must_use]
pub fn split_ttl(secs: Option<u64>) -> (u64, u64, u64) {
    let total = secs.unwrap_or(0);
    (total / 3_600, (total % 3_600) / 60, total % 60)
}

/// Parses a 6-digit (`#RRGGBB`) or 8-digit (`#RRGGBBAA`) hex string into [`cosmic::iced::Color`].
#[must_use]
pub fn parse_hex_color(hex: &str) -> Option<cosmic::iced::Color> {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some(cosmic::iced::Color::from_rgb8(r, g, b))
    } else if s.len() == 8 {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        let a = u8::from_str_radix(&s[6..8], 16).ok()? as f32 / 255.0;
        Some(cosmic::iced::Color::from_rgba(
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            a,
        ))
    } else {
        None
    }
}

#[derive(Clone, Debug)]
pub struct RawCommit {
    pub id: CommitId,
    pub parents: Vec<CommitId>,
    pub summary: String,
    pub agent_badge: Option<String>,
    pub timestamp: i64,
    pub branches: Vec<String>,
    pub is_head: bool,
}

#[derive(Clone, Debug)]
pub struct PositionedNode {
    pub commit: RawCommit,
    pub lane: usize,
    pub row: usize,
    pub color_idx: usize,
}

#[derive(Clone, Debug)]
pub enum EdgeType {
    Straight,
    Fork,
    Merge,
}

#[derive(Clone, Debug)]
pub struct GraphEdge {
    pub from_lane: usize,
    pub from_row: usize,
    pub to_lane: usize,
    pub to_row: usize,
    pub color_idx: usize,
    pub edge_type: EdgeType,
}

#[derive(Clone, Debug, Default)]
pub struct DagLayout {
    pub nodes: Vec<PositionedNode>,
    pub edges: Vec<GraphEdge>,
    pub has_uncommitted_changes: bool,
    pub max_lanes: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_size_presets_scale_sanity() {
        assert_eq!(BubbleSize::default(), BubbleSize::Medium);
        assert_eq!(BubbleSize::Small.label(), "Small");
        assert_eq!(BubbleSize::Medium.label(), "Medium");
        assert_eq!(BubbleSize::Large.label(), "Large");
        assert!((BubbleSize::Small.scale() - 1.0).abs() < 0.001);
        assert!((BubbleSize::Medium.scale() - 1.25).abs() < 0.001);
        assert!((BubbleSize::Large.scale() - 1.45).abs() < 0.001);
    }

    #[test]
    fn swatch_grid_has_sixty_four_entries() {
        assert_eq!(SWATCH_GRID_64.len(), 64);
        for hex in SWATCH_GRID_64 {
            assert!(
                parse_hex_color(hex).is_some(),
                "swatch {hex} should parse as valid color"
            );
        }
    }

    #[test]
    fn hud_bg_presets_have_valid_rgb_and_opacity() {
        assert!(!HUD_BG_PRESETS.is_empty());
        for preset in HUD_BG_PRESETS {
            assert!(
                parse_hex_color(preset.rgb).is_some(),
                "preset {} rgb {} should parse",
                preset.name,
                preset.rgb
            );
            assert!(
                (0.0..=1.0).contains(&preset.default_opacity),
                "preset {} opacity should be in 0..=1",
                preset.name
            );
        }
    }

    #[test]
    fn color_to_hex_roundtrips() {
        let color = parse_hex_color("#4ade80").expect("parse");
        assert_eq!(color_to_hex(color), "#4ade80");
        assert_eq!(
            color_to_hex(cosmic::iced::Color::from_rgb8(0, 0, 0)),
            "#000000"
        );
    }

    #[test]
    fn split_ttl_decomposes_seconds() {
        assert_eq!(split_ttl(None), (0, 0, 0));
        assert_eq!(split_ttl(Some(0)), (0, 0, 0));
        assert_eq!(split_ttl(Some(86_400)), (24, 0, 0));
        assert_eq!(split_ttl(Some(3_661)), (1, 1, 1));
        assert_eq!(split_ttl(Some(3_600 * 48 + 60 * 30)), (48, 30, 0));
    }

    #[test]
    fn hsv_conversion_roundtrip() {
        assert_eq!(hsv_to_hex(0.0, 1.0, 1.0), "#ff0000");
        assert_eq!(hsv_to_hex(120.0, 1.0, 1.0), "#00ff00");
        assert_eq!(hsv_to_hex(240.0, 1.0, 1.0), "#0000ff");

        let red = cosmic::iced::Color::from_rgb(1.0, 0.0, 0.0);
        let (h, s, v) = color_to_hsv(red);
        assert!((h - 0.0).abs() < 0.01);
        assert!((s - 1.0).abs() < 0.01);
        assert!((v - 1.0).abs() < 0.01);
    }
}
