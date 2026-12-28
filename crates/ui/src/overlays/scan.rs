//! [`ScanFrame`]: viewfinder with L-shaped corner marks, a status pill and a rainbow scan band.

use std::sync::Arc;

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole, VectorGraphicData};
use ironside_core::style::{
    Color, FlexDirection, FontWeight, LayoutMode, LinearGradient, Position, StackLayout, Style,
};
use ironside_widget::current_theme_tokens;

use super::paint::{centered, with_alpha};
use crate::vector::{dot, stroke_path, unit};

/// Height (px) of the rainbow scan band.
const BAND_HEIGHT: f32 = 18.0;
/// Rainbow stops of the scan band, left to right (outer stops fade to transparent).
const RAINBOW: [Color; 7] = [
    Color::rgba(255, 80, 120, 0),
    Color::rgba(255, 80, 120, 220),
    Color::rgba(255, 170, 60, 230),
    Color::rgba(120, 220, 140, 230),
    Color::rgba(80, 170, 255, 230),
    Color::rgba(170, 100, 255, 220),
    Color::rgba(170, 100, 255, 0),
];

/// SVG paths of the four L-shaped corner marks (top-left, top-right, bottom-right, bottom-left)
/// of a `w × h` frame, each arm `len` long, inset by `inset` from the edges.
pub fn corner_paths(w: f32, h: f32, len: f32, inset: f32) -> [String; 4] {
    let fin = |v: f32| if v.is_finite() { v.max(0.0) } else { 0.0 };
    let (w, h, inset) = (fin(w), fin(h), fin(inset));
    let (l, r) = (inset, (w - inset).max(inset));
    let (t, b) = (inset, (h - inset).max(inset));
    let len = fin(len).min((r - l) * 0.5).min((b - t) * 0.5);
    [
        format!(
            "M {l:.2} {:.2} L {l:.2} {t:.2} L {:.2} {t:.2}",
            t + len,
            l + len
        ),
        format!(
            "M {:.2} {t:.2} L {r:.2} {t:.2} L {r:.2} {:.2}",
            r - len,
            t + len
        ),
        format!(
            "M {r:.2} {:.2} L {r:.2} {b:.2} L {:.2} {b:.2}",
            b - len,
            r - len
        ),
        format!(
            "M {:.2} {b:.2} L {l:.2} {b:.2} L {l:.2} {:.2}",
            l + len,
            b - len
        ),
    ]
}

/// Top edge (px) of a `band`-tall scan band centred at `progress` of a `height`-tall frame,
/// clamped so the band stays inside the frame.
pub fn scan_band_top(height: f32, progress: f32, band: f32) -> f32 {
    let height = if height.is_finite() {
        height.max(0.0)
    } else {
        0.0
    };
    let band = if band.is_finite() {
        band.clamp(0.0, height)
    } else {
        0.0
    };
    (unit(progress) * height - band * 0.5).clamp(0.0, height - band)
}

/// Camera / document viewfinder framing arbitrary `content` with corner marks, an optional
/// status pill (e.g. "Receipt detected") and an optional moving rainbow scan band.
pub struct ScanFrame {
    content: WidgetNode,
    status: Option<String>,
    corner_color: Option<Color>,
    corner_length: f32,
    corner_inset: f32,
    stroke_width: f32,
    scan_progress: Option<f32>,
    size: (f32, f32),
    semantic_key: Option<SemanticKey>,
}

impl ScanFrame {
    /// Frames `content` (stretched to the frame size).
    pub fn new(content: WidgetNode) -> Self {
        Self {
            content,
            status: None,
            corner_color: None,
            corner_length: 28.0,
            corner_inset: 2.0,
            stroke_width: 3.0,
            scan_progress: None,
            size: (280.0, 380.0),
            semantic_key: None,
        }
    }

    /// Status pill text shown centred above the content.
    pub fn status(mut self, text: impl Into<String>) -> Self {
        self.status = Some(text.into());
        self
    }

    /// Corner mark colour (default white).
    pub fn corner_color(mut self, color: Color) -> Self {
        self.corner_color = Some(color);
        self
    }

    /// Arm length of each corner mark in px (default `28`).
    pub fn corner_length(mut self, len: f32) -> Self {
        if len.is_finite() {
            self.corner_length = len.max(4.0);
        }
        self
    }

    /// Corner stroke width in px (default `3`).
    pub fn stroke_width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.stroke_width = width;
        }
        self
    }

    /// `Some(p)` draws the scan band at `p` (`0.0` top → `1.0` bottom); `None` hides it.
    pub fn scan_progress(mut self, progress: Option<f32>) -> Self {
        self.scan_progress = progress.map(unit);
        self
    }

    /// Frame size in px (default `280 × 380`, min `64 × 64`).
    pub fn size(mut self, width: f32, height: f32) -> Self {
        let fin = |v: f32, d: f32| if v.is_finite() { v.max(64.0) } else { d };
        self.size = (fin(width, self.size.0), fin(height, self.size.1));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Corner marks as vector geometry for a frame of the configured size.
    pub fn build_vector_data(&self, color: Color) -> VectorGraphicData {
        let (w, h) = self.size;
        let paths = corner_paths(w, h, self.corner_length, self.corner_inset);
        let names = ["corner-tl", "corner-tr", "corner-br", "corner-bl"];
        VectorGraphicData {
            title: self.status.clone().unwrap_or_else(|| "Scan frame".into()),
            description: None,
            view_box: [0.0, 0.0, w, h],
            primitives: paths
                .into_iter()
                .zip(names)
                .map(|(d, name)| stroke_path(d, color, self.stroke_width, name))
                .collect(),
        }
    }

    fn pill(text: String, width: f32) -> WidgetNode {
        let tokens = current_theme_tokens();
        let marker = Arc::new(VectorGraphicData {
            title: "status".into(),
            description: None,
            view_box: [0.0, 0.0, 8.0, 8.0],
            primitives: vec![dot(4.0, 4.0, 3.5, tokens.status_success, "status-dot")],
        });
        let pill = WidgetNode::container(vec![
            WidgetNode::vector_graphic(marker).with_style(Style {
                width: Some(8.0),
                height: Some(8.0),
                ..Style::empty()
            }),
            WidgetNode::text(text).with_style(Style {
                font_size: Some(11.0),
                font_weight: Some(FontWeight::Medium),
                color: Some(Color::white()),
                ..Style::empty()
            }),
        ])
        .with_style(Style {
            layout: Some(centered(FlexDirection::Row, 6.0)),
            padding: Some(Insets::new(5.0, 10.0, 5.0, 10.0)),
            corner_radius: Some(999.0),
            background_color: Some(with_alpha(Color::black(), 140)),
            backdrop_blur: Some(12.0),
            ..Style::empty()
        });
        WidgetNode::container(vec![pill]).with_style(Style {
            layout: Some(centered(FlexDirection::Row, 0.0)),
            position: Some(Position::Absolute),
            inset: Some(Insets::new(Some(12.0), None, None, Some(0.0))),
            width: Some(width),
            ..Style::empty()
        })
    }

    /// Builds the frame node.
    pub fn into_node(self) -> WidgetNode {
        let (w, h) = self.size;
        let color = self.corner_color.unwrap_or(Color::white());
        let corners = Arc::new(self.build_vector_data(color));
        let fill = |node: WidgetNode| {
            node.with_style(Style {
                position: Some(Position::Absolute),
                inset: Some(Insets::new(Some(0.0), None, None, Some(0.0))),
                width: Some(w),
                height: Some(h),
                ..Style::empty()
            })
        };
        let mut children = vec![
            WidgetNode::container(vec![self.content]).with_style(Style {
                layout: Some(centered(FlexDirection::Column, 0.0)),
                width: Some(w),
                height: Some(h),
                ..Style::empty()
            }),
            fill(WidgetNode::vector_graphic(corners)),
        ];
        if let Some(p) = self.scan_progress {
            children.push(band(self.size, p));
        }
        if let Some(text) = self.status.clone() {
            children.push(Self::pill(text, w));
        }
        let mut node = WidgetNode::container(children).with_style(Style {
            layout: Some(LayoutMode::Stack(StackLayout::default())),
            width: Some(w),
            height: Some(h),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        if let Some(key) = self.semantic_key {
            let mut sem = WidgetSemantics::new(key, SemanticRole::Figure)
                .with_label(self.status.unwrap_or_else(|| "Scan frame".into()));
            if let Some(p) = self.scan_progress {
                sem = sem.with_value(format!("{:.0}%", p * 100.0));
            }
            node = node.semantics(sem);
        }
        node
    }
}

/// Rainbow scan band positioned at `progress` inside a frame of `(w, h)`.
fn band((w, h): (f32, f32), progress: f32) -> WidgetNode {
    let segments = RAINBOW
        .windows(2)
        .map(|pair| {
            WidgetNode::container(Vec::new()).with_style(Style {
                flex_grow: Some(1.0),
                height: Some(BAND_HEIGHT),
                background_gradient: Some(LinearGradient {
                    angle_deg: 90.0,
                    start: pair[0],
                    end: pair[1],
                }),
                ..Style::empty()
            })
        })
        .collect();
    WidgetNode::container(segments).with_style(Style {
        layout: Some(centered(FlexDirection::Row, 0.0)),
        position: Some(Position::Absolute),
        inset: Some(Insets::new(
            Some(scan_band_top(h, progress, BAND_HEIGHT)),
            None,
            None,
            Some(0.0),
        )),
        width: Some(w),
        height: Some(BAND_HEIGHT),
        corner_radius: Some(BAND_HEIGHT * 0.5),
        opacity: Some(0.82),
        ..Style::empty()
    })
}

impl From<ScanFrame> for WidgetNode {
    fn from(frame: ScanFrame) -> Self {
        frame.into_node()
    }
}
