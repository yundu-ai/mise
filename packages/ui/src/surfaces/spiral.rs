//! [`SpiralBinder`]: "spiral notebook" container with a row of binder rings above its content.

use std::sync::Arc;

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::{VectorColor, VectorGraphicData, VectorPrimitive};
use ironside_core::style::{BoxShadow, Color, FlexAlign, LayoutMode, Position, StackLayout, Style};
use ironside_widget::current_theme_tokens;

use super::flex::{column, positive};
use crate::vector::dot;

/// Height of the ring strip drawn above the paper.
const STRIP_HEIGHT: f32 = 20.0;
/// Horizontal inset of the first / last ring.
const RING_INSET: f32 = 16.0;

/// Centre x of each of `count` rings evenly spread across `width` (with side insets).
pub fn ring_positions(width: f32, count: usize) -> Vec<f32> {
    let width = positive(width, 0.0);
    if count == 0 || width <= 0.0 {
        return Vec::new();
    }
    let inset = RING_INSET.min(width * 0.25);
    let usable = width - 2.0 * inset;
    (0..count)
        .map(|i| inset + usable * (i as f32 + 0.5) / count as f32)
        .collect()
}

/// Paper card with spiral binder rings along its top edge; wraps any content.
///
/// Consumed into a [`WidgetNode`] via [`SpiralBinder::into_node`] (or `WidgetNode::from`).
pub struct SpiralBinder {
    content: WidgetNode,
    rings: usize,
    ring_color: Option<Color>,
    paper_color: Option<Color>,
    width: f32,
}

impl SpiralBinder {
    /// Binder around `content` (12 rings, 320pt wide by default).
    pub fn new(content: WidgetNode) -> Self {
        Self {
            content,
            rings: 12,
            ring_color: None,
            paper_color: None,
            width: 320.0,
        }
    }

    /// Number of binder rings.
    pub fn rings(mut self, count: usize) -> Self {
        self.rings = count;
        self
    }

    /// Ring (wire) colour; defaults to a neutral metal grey.
    pub fn ring_color(mut self, color: Color) -> Self {
        self.ring_color = Some(color);
        self
    }

    /// Paper colour; defaults to the theme's panel surface.
    pub fn paper_color(mut self, color: Color) -> Self {
        self.paper_color = Some(color);
        self
    }

    /// Total width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = positive(width, self.width);
        self
    }

    /// Ring strip geometry: per ring one punched hole and one rounded wire loop.
    pub fn build_ring_data(&self, ring: Color, hole: Color) -> VectorGraphicData {
        let mut prims = Vec::new();
        for x in ring_positions(self.width, self.rings) {
            prims.push(dot(x, STRIP_HEIGHT - 4.0, 2.5, hole, "hole"));
            prims.push(VectorPrimitive::Rect {
                x: x - 2.0,
                y: 0.0,
                width: 4.0,
                height: STRIP_HEIGHT - 3.0,
                rx: Some(2.0),
                ry: Some(2.0),
                fill: Some(VectorColor::fixed(ring)),
                stroke: None,
                stroke_width: None,
                stroke_linecap: None,
                stroke_linejoin: None,
                label: Some("ring".into()),
            });
        }
        VectorGraphicData {
            title: "Binder rings".into(),
            description: None,
            view_box: [0.0, 0.0, self.width, STRIP_HEIGHT],
            primitives: prims,
        }
    }

    /// Consumes the binder into a widget tree.
    pub fn into_node(self) -> WidgetNode {
        let t = current_theme_tokens();
        let ring = self.ring_color.unwrap_or(Color::rgb(150, 150, 156));
        let rings = WidgetNode::vector_graphic(Arc::new(
            self.build_ring_data(ring, Color::rgba(0, 0, 0, 70)),
        ))
        .with_style(Style {
            position: Some(Position::Absolute),
            width: Some(self.width),
            height: Some(STRIP_HEIGHT),
            z_index: Some(1),
            ..Style::empty()
        });
        let paper = WidgetNode::container(vec![self.content]).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, 0.0),
            width: Some(self.width),
            margin: Some(Insets::new(STRIP_HEIGHT * 0.5, 0.0, 0.0, 0.0)),
            padding: Some(Insets::new(STRIP_HEIGHT * 0.5 + 8.0, 16.0, 16.0, 16.0)),
            corner_radius: Some(18.0),
            background_color: Some(self.paper_color.unwrap_or(t.surface_panel)),
            box_shadow: Some(BoxShadow {
                offset_x: 0.0,
                offset_y: 6.0,
                blur_radius: 18.0,
                spread_radius: 0.0,
                color: Color::rgba(0, 0, 0, 24),
            }),
            ..Style::empty()
        });
        WidgetNode::container(vec![paper, rings]).with_style(Style {
            layout: Some(LayoutMode::Stack(StackLayout::default())),
            width: Some(self.width),
            flex_shrink: Some(0.0),
            ..Style::empty()
        })
    }
}

impl From<SpiralBinder> for WidgetNode {
    fn from(binder: SpiralBinder) -> Self {
        binder.into_node()
    }
}
