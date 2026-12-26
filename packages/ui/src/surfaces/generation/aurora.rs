//! Deterministic aurora band + star field geometry for [`super::GenerationCard`].

use std::f32::consts::TAU;

use ironside_core::semantic::{StrokeLineCap, VectorColor, VectorGraphicData, VectorPrimitive};
use ironside_core::style::Color;

use crate::vector::dot;

/// Default aurora hues (magenta, violet, blue, teal, amber).
pub const AURORA_PALETTE: [Color; 5] = [
    Color::rgb(236, 72, 200),
    Color::rgb(139, 92, 246),
    Color::rgb(59, 130, 246),
    Color::rgb(45, 212, 191),
    Color::rgb(245, 180, 60),
];

/// Wraps an animation phase into `0.0..1.0`, mapping non-finite input to `0.0`.
pub fn wrap_phase(phase: f32) -> f32 {
    if phase.is_finite() {
        phase.rem_euclid(1.0)
    } else {
        0.0
    }
}

/// Gradient stops `(offset, colour)` for `phase`, sorted by offset in `0.0..1.0`.
///
/// Each palette hue is spaced evenly and rotated by `phase`, so feeding a looping clock value
/// makes the bands drift continuously.
pub fn aurora_stops(phase: f32) -> Vec<(f32, Color)> {
    let p = wrap_phase(phase);
    let n = AURORA_PALETTE.len() as f32;
    let mut stops: Vec<(f32, Color)> = AURORA_PALETTE
        .iter()
        .enumerate()
        .map(|(i, c)| ((i as f32 / n + p).rem_euclid(1.0), *c))
        .collect();
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    stops
}

/// Deterministic star positions `[x, y, radius]` inside a `w × h` box (64-bit LCG).
pub fn star_field(seed: u64, count: usize, w: f32, h: f32) -> Vec<[f32; 3]> {
    let (w, h) = (w.max(0.0), h.max(0.0));
    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) as f32 / (1u64 << 24) as f32
    };
    (0..count)
        .map(|_| [next() * w, next() * h, 0.4 + next() * 0.8])
        .collect()
}

fn with_alpha(c: Color, a: f32) -> Color {
    Color::rgba(c.r, c.g, c.b, (a.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Full aurora layer: soft drifting colour bands plus a star field, scaled by `intensity`.
pub fn aurora_vector(
    phase: f32,
    w: f32,
    h: f32,
    intensity: f32,
    star_seed: u64,
    star_count: usize,
) -> VectorGraphicData {
    let p = wrap_phase(phase);
    let k = crate::vector::unit(intensity);
    let mut prims = Vec::new();
    if k > 0.0 {
        for (i, (offset, color)) in aurora_stops(p).into_iter().enumerate() {
            let y = h * (0.1 + 0.8 * offset);
            let amp = h * 0.14;
            let sway = (TAU * (p + i as f32 * 0.2)).sin();
            let d = format!(
                "M {:.2} {:.2} C {:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
                -0.1 * w,
                y + amp * 0.5,
                0.35 * w,
                y - amp * sway,
                0.65 * w,
                y + amp * sway,
                1.1 * w,
                y - amp * 0.5
            );
            // Three nested strokes fake a soft, blurred band.
            for (width, alpha) in [(0.34, 0.12), (0.2, 0.2), (0.08, 0.32)] {
                prims.push(VectorPrimitive::Path {
                    d: d.clone(),
                    fill: None,
                    stroke: Some(VectorColor::fixed(with_alpha(color, alpha * k))),
                    stroke_width: Some(h * width),
                    stroke_linecap: Some(StrokeLineCap::Round),
                    stroke_linejoin: None,
                    label: Some("aurora-band".into()),
                });
            }
        }
    }
    for (i, [x, y, r]) in star_field(star_seed, star_count, w, h)
        .into_iter()
        .enumerate()
    {
        let twinkle = 0.35 + 0.5 * (TAU * (p + i as f32 * 0.137)).sin().abs();
        prims.push(dot(x, y, r, with_alpha(Color::white(), twinkle), "star"));
    }
    VectorGraphicData {
        title: "Aurora".into(),
        description: None,
        view_box: [0.0, 0.0, w, h],
        primitives: prims,
    }
}
