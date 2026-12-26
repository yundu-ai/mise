//! Private colour / layout helpers shared by the chart controls.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{
    Color, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, Position, Style,
};

/// Linear RGBA interpolation between `a` and `b` (`t` clamped to `0..=1`).
pub(crate) fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let ch = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color::rgba(ch(a.r, b.r), ch(a.g, b.g), ch(a.b, b.b), ch(a.a, b.a))
}

/// Samples a multi-stop gradient at `t` (`0..=1`); empty stops fall back to `fallback`.
pub(crate) fn sample(stops: &[Color], t: f32, fallback: Color) -> Color {
    match stops {
        [] => fallback,
        [only] => *only,
        _ => {
            let t = if t.is_finite() {
                t.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let pos = t * (stops.len() - 1) as f32;
            let i = (pos.floor() as usize).min(stops.len() - 2);
            mix(stops[i], stops[i + 1], pos - i as f32)
        }
    }
}

/// Absolutely positioned box at `(x, y)` with the given size.
pub(crate) fn placed(x: f32, y: f32, w: f32, h: f32) -> Style {
    Style {
        position: Some(Position::Absolute),
        inset: Some(Insets::new(Some(y), None, None, Some(x))),
        width: Some(w.max(0.0)),
        height: Some(h.max(0.0)),
        ..Style::empty()
    }
}

/// Single line of text with size, weight and colour.
pub(crate) fn label(text: &str, size: f32, weight: FontWeight, color: Color) -> WidgetNode {
    WidgetNode::text(text.to_owned()).with_style(Style {
        font_size: Some(size),
        font_weight: Some(weight),
        color: Some(color),
        ..Style::empty()
    })
}

/// Flex layout with the given direction / alignment and gap.
pub(crate) fn flex(direction: FlexDirection, main: FlexAlign, gap: f32) -> Option<LayoutMode> {
    Some(LayoutMode::Flex(FlexLayout {
        direction,
        main_align: main,
        cross_align: FlexAlign::Center,
        gap,
    }))
}
