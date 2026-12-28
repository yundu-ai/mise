//! Tiny layout shorthands shared by the surface controls.

use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode};

/// Horizontal flex layout.
pub(crate) fn row(main: FlexAlign, cross: FlexAlign, gap: f32) -> Option<LayoutMode> {
    Some(LayoutMode::Flex(FlexLayout {
        direction: FlexDirection::Row,
        main_align: main,
        cross_align: cross,
        gap,
    }))
}

/// Vertical flex layout.
pub(crate) fn column(main: FlexAlign, cross: FlexAlign, gap: f32) -> Option<LayoutMode> {
    Some(LayoutMode::Flex(FlexLayout {
        direction: FlexDirection::Column,
        main_align: main,
        cross_align: cross,
        gap,
    }))
}

/// Returns `v` when finite and positive, otherwise `fallback`.
pub(crate) fn positive(v: f32, fallback: f32) -> f32 {
    if v.is_finite() && v > 0.0 {
        v
    } else {
        fallback
    }
}
