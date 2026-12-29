//! Engine-drawn vector icons shared by Desktop and Mobile shells.
//!
//! Symbol-font glyphs (`☾`, `◷`, `☑`, …) are not guaranteed to exist in every platform's system
//! fonts, so navigation and action icons are emitted as `VectorGraphicData` primitives that the
//! renderer draws itself instead of depending on text-font fallback.

use std::sync::Arc;

use ironside_core::component::WidgetNode;
use ironside_core::semantic::{
    StrokeLineCap, StrokeLineJoin, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{Color, Style};

const VIEW_BOX: f32 = 24.0;
const STROKE_WIDTH: f32 = 1.9;

/// Icon glyphs used by Mise chrome, navigation tabs, and action pills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiseIcon {
    Moon,
    Sun,
    Contrast,
    Plus,
    Clock,
    Basket,
    Book,
    Inbox,
    Home,
    Sparkle,
    Terminal,
    Close,
}

/// Builds a fixed-size vector icon node tinted with `color`.
pub fn icon_node(icon: MiseIcon, color: Color, size: f32) -> WidgetNode {
    WidgetNode::vector_graphic(Arc::new(icon_graphic(icon, color))).with_style(Style {
        width: Some(size),
        height: Some(size),
        flex_shrink: Some(0.0),
        ..Style::empty()
    })
}

fn icon_graphic(icon: MiseIcon, color: Color) -> VectorGraphicData {
    VectorGraphicData {
        title: icon.title().to_string(),
        description: None,
        view_box: [0.0, 0.0, VIEW_BOX, VIEW_BOX],
        primitives: icon.primitives(color),
    }
}

impl MiseIcon {
    fn title(self) -> &'static str {
        match self {
            Self::Moon => "Moon",
            Self::Sun => "Sun",
            Self::Contrast => "Contrast",
            Self::Plus => "Plus",
            Self::Clock => "Clock",
            Self::Basket => "Basket",
            Self::Book => "Book",
            Self::Inbox => "Inbox",
            Self::Home => "Home",
            Self::Sparkle => "Sparkle",
            Self::Terminal => "Terminal",
            Self::Close => "Close",
        }
    }

    fn primitives(self, color: Color) -> Vec<VectorPrimitive> {
        match self {
            Self::Moon => vec![filled_polygon(crescent_points(), color)],
            Self::Sun => {
                let mut p = vec![circle(12.0, 12.0, 4.0, color, false)];
                for (x1, y1, x2, y2) in [
                    (12.0, 2.6, 12.0, 5.2),
                    (12.0, 18.8, 12.0, 21.4),
                    (2.6, 12.0, 5.2, 12.0),
                    (18.8, 12.0, 21.4, 12.0),
                    (4.9, 4.9, 6.7, 6.7),
                    (17.3, 17.3, 19.1, 19.1),
                    (19.1, 4.9, 17.3, 6.7),
                    (6.7, 17.3, 4.9, 19.1),
                ] {
                    p.push(line(x1, y1, x2, y2, color));
                }
                p
            }
            Self::Contrast => vec![
                circle(12.0, 12.0, 8.2, color, false),
                filled_polygon(ArcPoints::half_disc(), color),
            ],
            Self::Plus => vec![
                line(12.0, 5.0, 12.0, 19.0, color),
                line(5.0, 12.0, 19.0, 12.0, color),
            ],
            Self::Clock => vec![
                circle(12.0, 12.0, 8.2, color, false),
                polyline(&[(12.0, 6.8), (12.0, 12.0), (15.8, 14.3)], color),
            ],
            Self::Basket => vec![
                closed(&[(4.2, 9.6), (19.8, 9.6), (18.4, 19.0), (5.6, 19.0)], color),
                polyline(&[(8.6, 9.6), (10.1, 4.6)], color),
                polyline(&[(15.4, 9.6), (13.9, 4.6)], color),
                line(9.4, 12.8, 9.9, 16.0, color),
                line(14.6, 12.8, 14.1, 16.0, color),
            ],
            Self::Book => vec![
                polyline(&[(12.0, 6.6), (12.0, 19.4)], color),
                polyline(
                    &[
                        (12.0, 6.6),
                        (9.0, 5.4),
                        (4.2, 5.4),
                        (4.2, 18.2),
                        (9.0, 18.2),
                        (12.0, 19.4),
                    ],
                    color,
                ),
                polyline(
                    &[
                        (12.0, 6.6),
                        (15.0, 5.4),
                        (19.8, 5.4),
                        (19.8, 18.2),
                        (15.0, 18.2),
                        (12.0, 19.4),
                    ],
                    color,
                ),
            ],
            Self::Inbox => vec![
                closed(&[(4.0, 5.6), (20.0, 5.6), (20.0, 18.4), (4.0, 18.4)], color),
                polyline(
                    &[
                        (4.0, 13.4),
                        (8.6, 13.4),
                        (10.0, 15.6),
                        (14.0, 15.6),
                        (15.4, 13.4),
                        (20.0, 13.4),
                    ],
                    color,
                ),
            ],
            Self::Home => vec![
                polyline(&[(3.4, 10.9), (12.0, 3.6), (20.6, 10.9)], color),
                polyline(&[(5.8, 9.2), (5.8, 20.2), (18.2, 20.2), (18.2, 9.2)], color),
                polyline(
                    &[(9.6, 20.2), (9.6, 14.0), (14.4, 14.0), (14.4, 20.2)],
                    color,
                ),
            ],
            Self::Sparkle => vec![
                path(
                    "M 12 3.0 L 14.2 8.6 L 19.8 10.9 L 14.2 13.2 L 12 18.8 L 9.8 13.2 L 4.2 10.9 L 9.8 8.6 Z",
                    color,
                    true,
                ),
                circle(19.0, 18.6, 1.3, color, true),
            ],
            Self::Terminal => vec![
                polyline(&[(5.0, 7.4), (9.8, 12.0), (5.0, 16.6)], color),
                line(12.6, 16.6, 19.0, 16.6, color),
            ],
            Self::Close => vec![
                line(6.2, 6.2, 17.8, 17.8, color),
                line(17.8, 6.2, 6.2, 17.8, color),
            ],
        }
    }
}

fn sk(color: Color) -> Option<VectorColor> {
    Some(VectorColor::fixed(color))
}

fn line(x1: f32, y1: f32, x2: f32, y2: f32, color: Color) -> VectorPrimitive {
    VectorPrimitive::Line {
        x1,
        y1,
        x2,
        y2,
        stroke: sk(color),
        stroke_width: Some(STROKE_WIDTH),
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: Some(StrokeLineJoin::Round),
        label: None,
    }
}

fn circle(cx: f32, cy: f32, r: f32, color: Color, filled: bool) -> VectorPrimitive {
    VectorPrimitive::Circle {
        cx,
        cy,
        r,
        fill: if filled { sk(color) } else { None },
        stroke: if filled { None } else { sk(color) },
        stroke_width: if filled { None } else { Some(STROKE_WIDTH) },
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: Some(StrokeLineJoin::Round),
        label: None,
    }
}

fn polyline(points: &[(f32, f32)], color: Color) -> VectorPrimitive {
    VectorPrimitive::Polyline {
        points: points.iter().map(|&(x, y)| [x, y]).collect(),
        fill: None,
        stroke: sk(color),
        stroke_width: Some(STROKE_WIDTH),
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: Some(StrokeLineJoin::Round),
        label: None,
    }
}

fn closed(points: &[(f32, f32)], color: Color) -> VectorPrimitive {
    VectorPrimitive::Polygon {
        points: points.iter().map(|&(x, y)| [x, y]).collect(),
        fill: None,
        stroke: sk(color),
        stroke_width: Some(STROKE_WIDTH),
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: Some(StrokeLineJoin::Round),
        label: None,
    }
}

fn filled_polygon(points: Vec<[f32; 2]>, color: Color) -> VectorPrimitive {
    VectorPrimitive::Polygon {
        points,
        fill: sk(color),
        stroke: None,
        stroke_width: None,
        stroke_linecap: None,
        stroke_linejoin: None,
        label: None,
    }
}

fn path(d: &str, color: Color, filled: bool) -> VectorPrimitive {
    VectorPrimitive::Path {
        d: d.to_string(),
        fill: if filled { sk(color) } else { None },
        stroke: if filled { None } else { sk(color) },
        stroke_width: if filled { None } else { Some(STROKE_WIDTH) },
        stroke_linecap: if filled {
            None
        } else {
            Some(StrokeLineCap::Round)
        },
        stroke_linejoin: if filled {
            None
        } else {
            Some(StrokeLineJoin::Round)
        },
        label: None,
    }
}

struct ArcPoints;

impl ArcPoints {
    /// Right half of the Contrast disc (top → right → bottom), closed along the diameter.
    fn half_disc() -> Vec<[f32; 2]> {
        let mut pts = Vec::with_capacity(26);
        for i in 0..=24 {
            let deg = -90.0 + 180.0 * (i as f32 / 24.0);
            let rad = deg.to_radians();
            pts.push([12.0 + 8.2 * rad.cos(), 12.0 + 8.2 * rad.sin()]);
        }
        pts
    }
}

/// Filled crescent: outer rim from the lower-right horn around the left side to the upper-right
/// horn, then a concave cubic edge back to the lower horn.
fn crescent_points() -> Vec<[f32; 2]> {
    const R: f32 = 9.0;
    let mut pts = Vec::with_capacity(47);
    for i in 0..=28 {
        let deg = 35.0 + 290.0 * (i as f32 / 28.0);
        let rad = deg.to_radians();
        pts.push([12.0 + R * rad.cos(), 12.0 + R * rad.sin()]);
    }
    let start = pts[pts.len() - 1];
    let end = pts[0];
    let (c1, c2) = ([16.6, 9.6], [16.6, 14.4]);
    for i in 1..=18 {
        let t = i as f32 / 18.0;
        let u = 1.0 - t;
        let x = u * u * u * start[0]
            + 3.0 * u * u * t * c1[0]
            + 3.0 * u * t * t * c2[0]
            + t * t * t * end[0];
        let y = u * u * u * start[1]
            + 3.0 * u * u * t * c1[1]
            + 3.0 * u * t * t * c2[1]
            + t * t * t * end[1];
        pts.push([x, y]);
    }
    pts
}
