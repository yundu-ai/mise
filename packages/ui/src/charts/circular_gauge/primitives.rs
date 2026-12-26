//! Angle math and low-level vector primitive builders for [`super::CircularGauge`].

use ironside_core::semantic::{StrokeLineCap, StrokeLineJoin, VectorColor, VectorPrimitive};
use ironside_core::style::Color;

pub(super) fn clamp_unit(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub(super) fn sanitize_deg(deg: f32) -> f32 {
    if deg.is_finite() {
        deg.rem_euclid(360.0)
    } else {
        0.0
    }
}

/// Clockwise polar coordinate where `0.0` radians is 12 o'clock.
pub(super) fn polar(c: f32, r: f32, angle: f32) -> [f32; 2] {
    [c + r * angle.sin(), c - r * angle.cos()]
}

pub(super) fn circle(
    cx: f32,
    cy: f32,
    r: f32,
    fill: Option<Color>,
    stroke: Option<Color>,
    stroke_width: f32,
    label: &str,
) -> VectorPrimitive {
    VectorPrimitive::Circle {
        cx,
        cy,
        r,
        fill: fill.map(VectorColor::fixed),
        stroke: stroke.map(VectorColor::fixed),
        stroke_width: stroke.map(|_| stroke_width),
        stroke_linecap: None,
        stroke_linejoin: None,
        label: Some(label.to_string()),
    }
}

pub(super) fn line(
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
        label: Some(label.to_string()),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn polyline_arc(
    c: f32,
    r: f32,
    start: f32,
    end: f32,
    steps: usize,
    color: Color,
    width: f32,
    label: &str,
) -> VectorPrimitive {
    let n = steps.max(2);
    let points = (0..=n)
        .map(|i| polar(c, r, start + (end - start) * (i as f32 / n as f32)))
        .collect();
    VectorPrimitive::Polyline {
        points,
        fill: None,
        stroke: Some(VectorColor::fixed(color)),
        stroke_width: Some(width),
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: Some(StrokeLineJoin::Round),
        label: Some(label.to_string()),
    }
}

pub(super) fn polygon(
    points: Vec<[f32; 2]>,
    fill: Option<Color>,
    stroke: Option<Color>,
    stroke_width: f32,
    label: &str,
) -> VectorPrimitive {
    VectorPrimitive::Polygon {
        points,
        fill: fill.map(VectorColor::fixed),
        stroke: stroke.map(VectorColor::fixed),
        stroke_width: stroke.map(|_| stroke_width),
        stroke_linecap: None,
        stroke_linejoin: Some(StrokeLineJoin::Round),
        label: Some(label.to_string()),
    }
}
