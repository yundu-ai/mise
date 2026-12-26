//! Small shared helpers for building [`VectorPrimitive`] geometry.

use ironside_core::semantic::{StrokeLineCap, VectorColor, VectorPrimitive};
use ironside_core::style::Color;

/// Clamps `v` into `0.0..=1.0`, mapping non-finite input to `0.0`.
pub(crate) fn unit(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Point on a circle; `angle` in radians, `0` = 12 o'clock, clockwise positive.
pub(crate) fn polar(cx: f32, cy: f32, r: f32, angle: f32) -> [f32; 2] {
    [cx + r * angle.sin(), cy - r * angle.cos()]
}

/// SVG arc path from `start` to `end` (radians, clockwise from 12 o'clock).
pub(crate) fn arc_path(cx: f32, cy: f32, r: f32, start: f32, end: f32) -> String {
    let [sx, sy] = polar(cx, cy, r, start);
    let [ex, ey] = polar(cx, cy, r, end);
    let large = u8::from((end - start).abs() > std::f32::consts::PI);
    format!("M {sx:.3} {sy:.3} A {r:.3} {r:.3} 0 {large} 1 {ex:.3} {ey:.3}")
}

/// Stroked open path primitive with round caps.
pub(crate) fn stroke_path(d: String, color: Color, width: f32, label: &str) -> VectorPrimitive {
    VectorPrimitive::Path {
        d,
        fill: None,
        stroke: Some(VectorColor::fixed(color)),
        stroke_width: Some(width),
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: None,
        label: Some(label.into()),
    }
}

/// Filled circle primitive.
pub(crate) fn dot(cx: f32, cy: f32, r: f32, color: Color, label: &str) -> VectorPrimitive {
    VectorPrimitive::Circle {
        cx,
        cy,
        r,
        fill: Some(VectorColor::fixed(color)),
        stroke: None,
        stroke_width: None,
        stroke_linecap: None,
        stroke_linejoin: None,
        label: Some(label.into()),
    }
}

/// Straight stroked segment primitive.
#[allow(dead_code)]
pub(crate) fn line(
    a: [f32; 2],
    b: [f32; 2],
    color: Color,
    width: f32,
    label: &str,
) -> VectorPrimitive {
    VectorPrimitive::Line {
        x1: a[0],
        y1: a[1],
        x2: b[0],
        y2: b[1],
        stroke: Some(VectorColor::fixed(color)),
        stroke_width: Some(width),
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: None,
        label: Some(label.into()),
    }
}
