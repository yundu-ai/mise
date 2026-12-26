//! Private styling helpers shared by the overlay controls.

use ironside_core::style::{BoxShadow, Color, FlexAlign, FlexDirection, FlexLayout, LayoutMode};

/// Returns `color` with its alpha channel replaced by `alpha`.
pub(crate) fn with_alpha(color: Color, alpha: u8) -> Color {
    Color { a: alpha, ..color }
}

/// Centred flex layout in `direction` with `gap`.
pub(crate) fn centered(direction: FlexDirection, gap: f32) -> LayoutMode {
    LayoutMode::Flex(FlexLayout {
        direction,
        main_align: FlexAlign::Center,
        cross_align: FlexAlign::Center,
        gap,
    })
}

/// Soft drop shadow with black at `alpha`.
pub(crate) fn soft_shadow(offset_y: f32, blur: f32, alpha: u8) -> BoxShadow {
    BoxShadow {
        offset_x: 0.0,
        offset_y,
        blur_radius: blur,
        spread_radius: 0.0,
        color: Color::rgba(0, 0, 0, alpha),
    }
}
