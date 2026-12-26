//! Isometric projection primitives and vector scene builder for popup-book spreads.

use ironside_core::semantic::{
    StrokeLineCap, StrokeLineJoin, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::Color;

use crate::theme::{mix_color, with_alpha};

use super::PopupScene;

const ISO_COS: f32 = 0.866_025_4;
const ISO_SIN: f32 = 0.5;
const BOOK_HALF_SPAN: f32 = 92.0;
const BOOK_DEPTH: f32 = 86.0;
const WALL_HEIGHT: f32 = 88.0;

pub(super) fn clamp_fold(angle: f32) -> f32 {
    if angle.is_finite() {
        angle.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

struct IsoProj {
    cx: f32,
    cy: f32,
}

impl IsoProj {
    fn pt(&self, x: f32, y: f32, z: f32) -> [f32; 2] {
        [self.cx + (x - y) * ISO_COS, self.cy + (x + y) * ISO_SIN - z]
    }

    fn quad(
        &self,
        corners: [[f32; 3]; 4],
        fill: Color,
        stroke: Option<(Color, f32)>,
        label: &str,
    ) -> VectorPrimitive {
        let (sc, sw) = match stroke {
            Some((c, w)) => (Some(VectorColor::fixed(c)), Some(w)),
            None => (None, None),
        };
        VectorPrimitive::Polygon {
            points: corners
                .into_iter()
                .map(|[x, y, z]| self.pt(x, y, z))
                .collect(),
            fill: Some(VectorColor::fixed(fill)),
            stroke: sc,
            stroke_width: sw,
            stroke_linecap: None,
            stroke_linejoin: Some(StrokeLineJoin::Round),
            label: Some(label.into()),
        }
    }

    fn line(
        &self,
        a: [f32; 3],
        b: [f32; 3],
        color: Color,
        width: f32,
        label: &str,
    ) -> VectorPrimitive {
        let [x1, y1] = self.pt(a[0], a[1], a[2]);
        let [x2, y2] = self.pt(b[0], b[1], b[2]);
        VectorPrimitive::Line {
            x1,
            y1,
            x2,
            y2,
            stroke: Some(VectorColor::fixed(color)),
            stroke_width: Some(width),
            stroke_linecap: Some(StrokeLineCap::Round),
            stroke_linejoin: None,
            label: Some(label.into()),
        }
    }

    fn iso_box(
        &self,
        out: &mut Vec<VectorPrimitive>,
        min: [f32; 3],
        max: [f32; 3],
        base: Color,
        label: &str,
    ) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let edge = Some((
            with_alpha(mix_color(base, Color::rgb(0, 0, 0), 0.45), 90),
            0.9,
        ));
        let left = mix_color(base, Color::rgb(0, 0, 0), 0.08);
        let right = mix_color(base, Color::rgb(0, 0, 0), 0.22);
        let top = mix_color(base, Color::white(), 0.24);
        out.push(self.quad(
            [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]],
            left,
            edge,
            label,
        ));
        out.push(self.quad(
            [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
            right,
            edge,
            label,
        ));
        out.push(self.quad(
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
            top,
            edge,
            label,
        ));
    }
}

/// Builds the isometric `VectorGraphicData` scene respecting `fold_angle`.
pub(super) fn build_scene_vector(
    scene: &PopupScene,
    fold_angle: f32,
    width: f32,
    height: f32,
) -> VectorGraphicData {
    let open = clamp_fold(fold_angle);
    let p = IsoProj {
        cx: width * 0.5,
        cy: height * 0.52,
    };
    let s = (width / 520.0).min(height / 340.0);
    let span = (12.0 + (BOOK_HALF_SPAN - 12.0) * open) * s;
    let depth = (BOOK_DEPTH * (0.45 + 0.55 * open)) * s;
    let wall_h = WALL_HEIGHT * (0.08 + 0.92 * open) * s;
    let thick = 10.0 * s;

    let cover_l = mix_color(scene.wall_left, Color::rgb(35, 32, 30), 0.42);
    let cover_r = mix_color(scene.wall_right, Color::rgb(35, 32, 30), 0.48);
    let page_light = Color::rgb(248, 244, 236);
    let page_edge = Color::rgb(212, 204, 190);
    let shadow = with_alpha(Color::rgb(0, 0, 0), (24.0 + 30.0 * open) as u8);
    let spine = with_alpha(Color::rgb(0, 0, 0), 85);
    let wall_edge = Some((with_alpha(Color::rgb(0, 0, 0), 65), 1.1));
    let floor_edge = Some((
        with_alpha(mix_color(scene.floor, Color::rgb(0, 0, 0), 0.35), 95),
        1.1,
    ));

    let mut prims = vec![
        p.quad(
            [
                [-span - 14.0 * s, -8.0 * s, -thick - 4.0 * s],
                [depth + 12.0 * s, -8.0 * s, -thick - 4.0 * s],
                [depth + 12.0 * s, span + 10.0 * s, -thick - 4.0 * s],
                [-span - 14.0 * s, depth + 12.0 * s, -thick - 4.0 * s],
            ],
            shadow,
            None,
            "book-shadow",
        ),
        p.quad(
            [
                [-span - 6.0 * s, -6.0 * s, -thick],
                [0.0, -6.0 * s, -thick],
                [0.0, depth + 6.0 * s, -thick],
                [-span - 6.0 * s, depth + 6.0 * s, -thick],
            ],
            cover_l,
            Some((spine, 1.0)),
            "cover-left",
        ),
        p.quad(
            [
                [0.0, -6.0 * s, -thick],
                [depth + 6.0 * s, -6.0 * s, -thick],
                [depth + 6.0 * s, span + 6.0 * s, -thick],
                [0.0, span + 6.0 * s, -thick],
            ],
            cover_r,
            Some((spine, 1.0)),
            "cover-right",
        ),
    ];

    // Layered fan of paper pages under the floor plane.
    for layer in 0..3 {
        let f = layer as f32;
        let inset = (f + 1.0) * 3.0 * s;
        let z = -(3.0 - f) * 2.2 * s;
        let fill = mix_color(page_edge, page_light, f / 2.5);
        prims.push(p.quad(
            [
                [-span + inset, 0.0, z],
                [0.0, 0.0, z],
                [0.0, depth - inset * 0.6, z],
                [-span + inset, depth - inset * 0.6, z],
            ],
            fill,
            Some((with_alpha(page_edge, 170), 0.7)),
            "page-fan",
        ));
    }

    prims.push(p.quad(
        [
            [0.0, 0.0, 0.0],
            [depth, 0.0, 0.0],
            [depth, span, 0.0],
            [0.0, span, 0.0],
        ],
        scene.floor,
        floor_edge,
        "room-floor",
    ));
    prims.push(p.quad(
        [
            [0.0, 0.0, 0.0],
            [0.0, span, 0.0],
            [0.0, span, wall_h],
            [0.0, 0.0, wall_h],
        ],
        scene.wall_left,
        wall_edge,
        "wall-left",
    ));
    prims.push(p.quad(
        [
            [0.0, 0.0, 0.0],
            [depth, 0.0, 0.0],
            [depth, 0.0, wall_h],
            [0.0, 0.0, wall_h],
        ],
        scene.wall_right,
        wall_edge,
        "wall-right",
    ));
    prims.push(p.line(
        [0.0, 0.0, 0.0],
        [0.0, 0.0, wall_h],
        spine,
        1.4,
        "spine-crease",
    ));
    prims.push(p.line(
        [-span, depth * 0.5, 0.0],
        [0.0, depth * 0.5, 0.0],
        with_alpha(page_edge, 190),
        0.9,
        "page-rib",
    ));

    if open > 0.2 {
        let rug = mix_color(scene.floor, scene.accent, 0.28);
        prims.push(p.quad(
            [
                [depth * 0.22, span * 0.22, 0.6 * s],
                [depth * 0.78, span * 0.22, 0.6 * s],
                [depth * 0.78, span * 0.76, 0.6 * s],
                [depth * 0.22, span * 0.76, 0.6 * s],
            ],
            rug,
            None,
            "room-rug",
        ));
        let win_fill = mix_color(scene.wall_right, Color::white(), 0.55);
        prims.push(p.quad(
            [
                [depth * 0.30, 0.6 * s, wall_h * 0.36],
                [depth * 0.72, 0.6 * s, wall_h * 0.36],
                [depth * 0.72, 0.6 * s, wall_h * 0.76],
                [depth * 0.30, 0.6 * s, wall_h * 0.76],
            ],
            win_fill,
            Some((with_alpha(scene.accent, 140), 1.0)),
            "wall-window",
        ));
        p.iso_box(
            &mut prims,
            [depth * 0.14, span * 0.20, 0.0],
            [depth * 0.42, span * 0.58, 22.0 * open * s],
            scene.accent,
            "furniture-table",
        );
        p.iso_box(
            &mut prims,
            [depth * 0.56, span * 0.56, 0.0],
            [depth * 0.78, span * 0.76, 16.0 * open * s],
            mix_color(scene.wall_left, scene.accent, 0.5),
            "furniture-block",
        );
    }

    VectorGraphicData {
        title: scene.title.clone(),
        description: Some(format!(
            "Isometric popup book scene: {} ({}% open)",
            scene.title,
            (open * 100.0).round() as i32
        )),
        view_box: [0.0, 0.0, width, height],
        primitives: prims,
    }
}
