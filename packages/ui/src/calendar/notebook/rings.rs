//! Metallic spiral binder ring strip geometry along the notebook top edge.

use ironside_core::semantic::{VectorColor, VectorGraphicData, VectorPrimitive};
use ironside_core::style::Color;

pub(super) const RING_STRIP_HEIGHT: f32 = 22.0;

/// Builds the metallic spiral binder ring strip geometry along the notebook top edge.
pub fn build_spiral_rings(
    width: f32,
    count: usize,
    metal: Color,
    hole: Color,
) -> VectorGraphicData {
    let w = if width.is_finite() && width > 0.0 {
        width
    } else {
        0.0
    };
    let mut primitives = Vec::new();
    if count > 0 && w > 0.0 {
        let inset = 18.0_f32.min(w * 0.2);
        let usable = (w - inset * 2.0).max(0.0);
        for i in 0..count {
            let x = inset + usable * (i as f32 + 0.5) / count as f32;
            primitives.push(VectorPrimitive::Circle {
                cx: x,
                cy: RING_STRIP_HEIGHT - 4.0,
                r: 3.0,
                fill: Some(VectorColor::fixed(hole)),
                stroke: None,
                stroke_width: None,
                stroke_linecap: None,
                stroke_linejoin: None,
                label: Some("punch_hole".into()),
            });
            primitives.push(VectorPrimitive::Rect {
                x: x - 2.4,
                y: 1.0,
                width: 4.8,
                height: RING_STRIP_HEIGHT - 4.0,
                rx: Some(2.4),
                ry: Some(2.4),
                fill: Some(VectorColor::fixed(metal)),
                stroke: None,
                stroke_width: None,
                stroke_linecap: None,
                stroke_linejoin: None,
                label: Some("binder_ring".into()),
            });
            primitives.push(VectorPrimitive::Line {
                x1: x - 0.8,
                y1: 3.0,
                x2: x - 0.8,
                y2: RING_STRIP_HEIGHT - 6.0,
                stroke: Some(VectorColor::fixed(Color::rgba(255, 255, 255, 130))),
                stroke_width: Some(1.0),
                stroke_linecap: None,
                stroke_linejoin: None,
                label: Some("ring_highlight".into()),
            });
        }
    }
    VectorGraphicData {
        title: "Spiral notebook binding".into(),
        description: None,
        view_box: [0.0, 0.0, w, RING_STRIP_HEIGHT],
        primitives,
    }
}
