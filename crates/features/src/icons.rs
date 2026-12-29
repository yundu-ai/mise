//! Unified monochrome geometric line icons (`24x24` viewBox, `1.75` stroke, round caps/joins)
//! with crisp Apple SF-inspired proportions across Mobile and Desktop shells.

use std::sync::Arc;

use ironside_core::component::WidgetNode;
use ironside_core::semantic::{
    StrokeLineCap, StrokeLineJoin, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{Color, Style};

const STROKE_WIDTH: f32 = 1.75;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiseIcon {
    Today,
    Shopping,
    Recipes,
    Inbox,
    Drafts,
    Plus,
    Moon,
    Sun,
    SystemTheme,
    Timer,
    Sparkles,
    Globe,
    ChevronLeft,
    ChevronRight,
    Check,
    Flame,
    SplitPane,
    Grid,
}

fn stroke_line(x1: f32, y1: f32, x2: f32, y2: f32) -> VectorPrimitive {
    VectorPrimitive::Line {
        x1,
        y1,
        x2,
        y2,
        stroke: Some(VectorColor::current_color()),
        stroke_width: Some(STROKE_WIDTH),
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: Some(StrokeLineJoin::Round),
        label: None,
    }
}

fn stroke_circle(cx: f32, cy: f32, r: f32) -> VectorPrimitive {
    VectorPrimitive::Circle {
        cx,
        cy,
        r,
        fill: None,
        stroke: Some(VectorColor::current_color()),
        stroke_width: Some(STROKE_WIDTH),
        stroke_linecap: None,
        stroke_linejoin: None,
        label: None,
    }
}

fn stroke_rect(x: f32, y: f32, width: f32, height: f32, rx: f32) -> VectorPrimitive {
    VectorPrimitive::Rect {
        x,
        y,
        width,
        height,
        rx: Some(rx),
        ry: Some(rx),
        fill: None,
        stroke: Some(VectorColor::current_color()),
        stroke_width: Some(STROKE_WIDTH),
        stroke_linecap: None,
        stroke_linejoin: None,
        label: None,
    }
}

fn stroke_polyline(points: &[[f32; 2]]) -> VectorPrimitive {
    VectorPrimitive::Polyline {
        points: points.to_vec(),
        fill: None,
        stroke: Some(VectorColor::current_color()),
        stroke_width: Some(STROKE_WIDTH),
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: Some(StrokeLineJoin::Round),
        label: None,
    }
}

fn stroke_path(d: &str) -> VectorPrimitive {
    VectorPrimitive::Path {
        d: d.to_string(),
        fill: None,
        stroke: Some(VectorColor::current_color()),
        stroke_width: Some(STROKE_WIDTH),
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: Some(StrokeLineJoin::Round),
        label: None,
    }
}

fn icon_data(icon: MiseIcon) -> Arc<VectorGraphicData> {
    let (title, primitives) = match icon {
        MiseIcon::Today => (
            "today",
            vec![
                stroke_circle(12.0, 12.0, 8.5),
                stroke_polyline(&[[12.0, 7.5], [12.0, 12.0], [15.5, 14.0]]),
            ],
        ),
        MiseIcon::Shopping => (
            "shopping",
            vec![
                stroke_rect(4.5, 4.5, 15.0, 15.0, 3.5),
                stroke_polyline(&[[8.5, 12.0], [11.0, 14.5], [15.8, 9.5]]),
            ],
        ),
        MiseIcon::Recipes => (
            "recipes",
            vec![
                stroke_rect(4.5, 4.0, 15.0, 16.0, 3.0),
                stroke_line(8.5, 9.0, 15.5, 9.0),
                stroke_line(8.5, 12.5, 15.5, 12.5),
                stroke_line(8.5, 16.0, 13.0, 16.0),
            ],
        ),
        MiseIcon::Inbox => (
            "inbox",
            vec![
                stroke_polyline(&[[4.5, 14.0], [4.5, 19.0], [19.5, 19.0], [19.5, 14.0]]),
                stroke_line(12.0, 4.5, 12.0, 14.0),
                stroke_polyline(&[[8.5, 10.5], [12.0, 14.0], [15.5, 10.5]]),
            ],
        ),
        MiseIcon::Drafts => (
            "drafts",
            vec![
                stroke_rect(5.0, 4.0, 14.0, 16.0, 3.0),
                stroke_line(8.5, 9.5, 15.5, 9.5),
                stroke_line(8.5, 13.5, 13.5, 13.5),
            ],
        ),
        MiseIcon::Plus => (
            "add",
            vec![
                stroke_line(12.0, 5.5, 12.0, 18.5),
                stroke_line(5.5, 12.0, 18.5, 12.0),
            ],
        ),
        MiseIcon::Moon => (
            "dark-mode",
            vec![stroke_path(
                "M 19.2 14.4 A 7.5 7.5 0 1 1 9.6 4.8 A 6.0 6.0 0 0 0 19.2 14.4 Z",
            )],
        ),
        MiseIcon::Sun => (
            "light-mode",
            vec![
                stroke_circle(12.0, 12.0, 4.0),
                stroke_line(12.0, 3.0, 12.0, 5.0),
                stroke_line(12.0, 19.0, 12.0, 21.0),
                stroke_line(3.0, 12.0, 5.0, 12.0),
                stroke_line(19.0, 12.0, 21.0, 12.0),
                stroke_line(5.6, 5.6, 7.0, 7.0),
                stroke_line(17.0, 17.0, 18.4, 18.4),
                stroke_line(18.4, 5.6, 17.0, 7.0),
                stroke_line(7.0, 17.0, 5.6, 18.4),
            ],
        ),
        MiseIcon::SystemTheme => (
            "system-theme",
            vec![
                stroke_circle(12.0, 12.0, 8.0),
                stroke_line(12.0, 4.0, 12.0, 20.0),
                VectorPrimitive::Path {
                    d: "M 12 4 A 8 8 0 0 1 12 20 Z".to_string(),
                    fill: Some(VectorColor::current_color()),
                    stroke: None,
                    stroke_width: None,
                    stroke_linecap: None,
                    stroke_linejoin: None,
                    label: None,
                },
            ],
        ),
        MiseIcon::Timer => (
            "timer",
            vec![
                stroke_circle(12.0, 13.0, 7.5),
                stroke_line(9.5, 3.5, 14.5, 3.5),
                stroke_line(12.0, 3.5, 12.0, 5.5),
                stroke_line(12.0, 13.0, 15.0, 10.5),
            ],
        ),
        MiseIcon::Sparkles => (
            "pro",
            vec![
                stroke_path(
                    "M 12 3 L 14.1 9.9 L 21 12 L 14.1 14.1 L 12 21 L 9.9 14.1 L 3 12 L 9.9 9.9 Z",
                ),
                stroke_line(18.5, 4.5, 18.5, 7.5),
                stroke_line(17.0, 6.0, 20.0, 6.0),
            ],
        ),
        MiseIcon::Globe => (
            "language",
            vec![
                stroke_circle(12.0, 12.0, 8.5),
                stroke_line(3.5, 12.0, 20.5, 12.0),
                stroke_path("M 12 3.5 C 14.8 6.5 14.8 17.5 12 20.5"),
                stroke_path("M 12 3.5 C 9.2 6.5 9.2 17.5 12 20.5"),
            ],
        ),
        MiseIcon::ChevronLeft => (
            "back",
            vec![stroke_polyline(&[[14.5, 6.0], [8.5, 12.0], [14.5, 18.0]])],
        ),
        MiseIcon::ChevronRight => (
            "forward",
            vec![stroke_polyline(&[[9.5, 6.0], [15.5, 12.0], [9.5, 18.0]])],
        ),
        MiseIcon::Check => (
            "check",
            vec![stroke_polyline(&[[5.5, 12.5], [10.0, 17.0], [18.5, 7.5]])],
        ),
        MiseIcon::Flame => (
            "cook",
            vec![stroke_path(
                "M 12 3.5 C 15.5 7.0 18.0 10.2 18.0 14.0 A 6.0 6.0 0 1 1 6.0 14.0 C 6.0 11.4 7.5 9.2 9.0 7.6 C 9.1 9.6 10.4 10.6 11.4 10.4 C 10.8 8.2 11.1 5.6 12 3.5 Z",
            )],
        ),
        MiseIcon::SplitPane => (
            "split-view",
            vec![
                stroke_rect(3.5, 4.5, 17.0, 15.0, 3.0),
                stroke_line(10.0, 4.5, 10.0, 19.5),
            ],
        ),
        MiseIcon::Grid => (
            "grid-view",
            vec![
                stroke_rect(4.0, 4.0, 6.5, 6.5, 2.0),
                stroke_rect(13.5, 4.0, 6.5, 6.5, 2.0),
                stroke_rect(4.0, 13.5, 6.5, 6.5, 2.0),
                stroke_rect(13.5, 13.5, 6.5, 6.5, 2.0),
            ],
        ),
    };
    Arc::new(VectorGraphicData {
        title: title.to_string(),
        description: None,
        view_box: [0.0, 0.0, 24.0, 24.0],
        primitives,
    })
}

/// Renders a monochrome geometric line icon sized to `size` logical points in `color`.
pub fn mise_icon_node(icon: MiseIcon, size: f32, color: Color) -> WidgetNode {
    WidgetNode::vector_graphic(icon_data(icon)).with_style(Style {
        color: Some(color),
        width: Some(size),
        height: Some(size),
        flex_shrink: Some(0.0),
        ..Style::empty()
    })
}
