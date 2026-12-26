//! High-craft domain-agnostic card controls for mobile and desktop surfaces.
//!
//! Includes document scan/extract cards, AI generation reveal cards, vertical rolodex decks,
//! six reusable micro-widgets sharing [`MicroWidgetCard`], and dark catalog item cards with
//! expanding quantity steppers and filter pill bars.

pub mod catalog_item;
pub mod generation_reveal;
pub mod micro_widgets;
pub mod rolodex_deck;
pub mod scan_extract;

#[cfg(test)]
mod tests;

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, PointerButton, PointerEventKind,
    WidgetNode, WidgetSemantics,
};
use ironside_core::geometry::Transform;
use ironside_core::semantic::{SemanticKey, StrokeLineCap, VectorColor, VectorPrimitive};
use ironside_core::style::{
    Border, Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode,
    StateStyle, Style, TextOverflow,
};

use crate::theme::{Motion, Radius, pad_xy};

pub use catalog_item::{CatalogItemCard, FilterPillBar, QuantityStepper};
pub use generation_reveal::{
    AURORA_STOPS, GenerationRevealCard, RevealPhase, build_aurora_vector, build_dissolve_vector,
    build_ring_vector,
};
pub use micro_widgets::{
    DateStepperWidget, HabitHeatmapWidget, LedgerRow, MicroWidgetCard, QuickLedgerWidget,
    StickyNoteWidget, TimelineBlock, TimelineStripWidget, TrackerBarWidget,
};
pub use rolodex_deck::{RolodexCardDeck, RolodexEntry, rolodex_key_next, rolodex_step};
pub use scan_extract::{ExtractedField, ExtractedLineItem, ScanExtractCard, ScanMode};

/// Minimum recommended interactive touch target edge in logical points (Apple HIG 44pt).
pub(super) const TOUCH_MIN: f32 = 44.0;

/// Clamps `v` into `0.0..=1.0`, mapping non-finite values to `0.0`.
pub(super) fn unit(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Returns `v` when finite and strictly positive, otherwise `fallback`.
pub(super) fn positive(v: f32, fallback: f32) -> f32 {
    if v.is_finite() && v > 0.0 {
        v
    } else {
        fallback
    }
}

/// Horizontal flex layout shorthand.
pub(super) fn row(main: FlexAlign, cross: FlexAlign, gap: f32) -> Option<LayoutMode> {
    Some(LayoutMode::Flex(FlexLayout {
        direction: FlexDirection::Row,
        main_align: main,
        cross_align: cross,
        gap,
    }))
}

/// Vertical flex layout shorthand.
pub(super) fn column(main: FlexAlign, cross: FlexAlign, gap: f32) -> Option<LayoutMode> {
    Some(LayoutMode::Flex(FlexLayout {
        direction: FlexDirection::Column,
        main_align: main,
        cross_align: cross,
        gap,
    }))
}

/// Derives a `parent/suffix` child semantic key when valid.
pub(super) fn child_key(
    parent: &SemanticKey,
    suffix: impl std::fmt::Display,
) -> Option<SemanticKey> {
    SemanticKey::new(format!("{}/{suffix}", parent.as_str())).ok()
}

/// Single-line text node with consistent typography and ellipsis overflow.
pub(super) fn text_node(
    content: impl Into<String>,
    size: f32,
    weight: FontWeight,
    color: Color,
) -> WidgetNode {
    WidgetNode::text(content).with_style(Style {
        font_size: Some(size),
        font_weight: Some(weight),
        color: Some(color),
        text_overflow: Some(TextOverflow::Ellipsis),
        ..Style::empty()
    })
}

/// Point on a circle; `angle` in radians, `0` = 12 o'clock, clockwise positive.
pub(super) fn polar(cx: f32, cy: f32, r: f32, angle: f32) -> [f32; 2] {
    [cx + r * angle.sin(), cy - r * angle.cos()]
}

/// SVG arc command from `start` to `end` (radians, clockwise from 12 o'clock).
pub(super) fn arc_path(cx: f32, cy: f32, r: f32, start: f32, end: f32) -> String {
    let [sx, sy] = polar(cx, cy, r, start);
    let [ex, ey] = polar(cx, cy, r, end);
    let large = u8::from((end - start).abs() > std::f32::consts::PI);
    format!("M {sx:.3} {sy:.3} A {r:.3} {r:.3} 0 {large} 1 {ex:.3} {ey:.3}")
}

/// Stroked path vector primitive with round caps.
pub(super) fn stroke_path(d: String, color: Color, width: f32, label: &str) -> VectorPrimitive {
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

/// Filled circle vector primitive.
pub(super) fn dot(cx: f32, cy: f32, r: f32, color: Color, label: &str) -> VectorPrimitive {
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

/// Rounded rectangle vector primitive.
#[allow(clippy::too_many_arguments)]
pub(super) fn rect_prim(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    rx: f32,
    fill: Option<Color>,
    stroke: Option<(Color, f32)>,
    label: &str,
) -> VectorPrimitive {
    VectorPrimitive::Rect {
        x,
        y,
        width,
        height,
        rx: (rx > 0.0).then_some(rx),
        ry: (rx > 0.0).then_some(rx),
        fill: fill.map(VectorColor::fixed),
        stroke: stroke.map(|(c, _)| VectorColor::fixed(c)),
        stroke_width: stroke.map(|(_, w)| w),
        stroke_linecap: None,
        stroke_linejoin: None,
        label: Some(label.into()),
    }
}

/// Returns `true` for pointer left-press or keyboard Enter/Space activation.
pub(super) fn is_activation(event: &Event) -> bool {
    match event {
        Event::Pointer(p) => p.kind == PointerEventKind::Down && p.button == PointerButton::Left,
        Event::Keyboard(k) => {
            matches!(k.key, Key::Enter | Key::Space)
                || matches!(&k.key, Key::Character(c) if c == " ")
        }
        _ => false,
    }
}

/// Internal interactive wrapper firing `on_tap` on left pointer-down (and optionally Enter/Space).
pub(super) struct Tap {
    child: Rc<dyn Fn() -> WidgetNode>,
    on_tap: Option<Rc<dyn Fn()>>,
    style: Style,
    semantics: Option<WidgetSemantics>,
    focusable: bool,
}

impl Tap {
    pub(super) fn new(
        child: impl Fn() -> WidgetNode + 'static,
        on_tap: Option<Rc<dyn Fn()>>,
        style: Style,
    ) -> Self {
        Self {
            child: Rc::new(child),
            on_tap,
            style,
            semantics: None,
            focusable: false,
        }
    }

    pub(super) fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    pub(super) fn semantics(mut self, semantics: Option<WidgetSemantics>) -> Self {
        self.semantics = semantics;
        self
    }
}

impl Component for Tap {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let enabled = self.on_tap.is_some();
        if self.focusable && enabled {
            ctx.set_focusable(true);
        }
        let on_tap = self.on_tap.clone();
        let focusable = self.focusable;
        ctx.on_event(move |event| {
            let Some(cb) = &on_tap else {
                return EventPropagation::Continue;
            };
            let triggered = if focusable {
                is_activation(event)
            } else {
                matches!(
                    event,
                    Event::Pointer(p)
                        if p.kind == PointerEventKind::Down && p.button == PointerButton::Left
                )
            };
            if triggered {
                cb();
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            }
        });
        let states = enabled.then(|| {
            Box::new(StateStyle {
                pressed: Style {
                    transform: Some(Transform::scale(Motion::PRESS_SCALE, Motion::PRESS_SCALE)),
                    opacity: Some(0.82),
                    ..Style::empty()
                },
                ..StateStyle::default()
            })
        });
        let style = Style {
            cursor: Some(if enabled {
                CursorShape::Pointer
            } else {
                CursorShape::NotAllowed
            }),
            transition: self.style.transition.or(Some(Motion::PRESS)),
            states: self.style.states.clone().or(states),
            ..self.style.clone()
        };
        let node = WidgetNode::container(vec![(self.child)()]).with_style(style);
        match &self.semantics {
            Some(sem) => node.semantics(sem.clone()),
            None => node,
        }
    }
}

/// Compact pill-shaped action button shared by cards.
pub(super) fn pill_button(
    label: String,
    bg: Color,
    fg: Color,
    border: Option<Border>,
    on_tap: Option<Rc<dyn Fn()>>,
    semantics: Option<WidgetSemantics>,
) -> WidgetNode {
    let fg_text = if on_tap.is_some() {
        fg
    } else {
        crate::theme::with_alpha(fg, 120)
    };
    let tap = Tap::new(
        move || text_node(label.clone(), 13.0, FontWeight::SemiBold, fg_text),
        on_tap,
        Style {
            layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
            min_height: Some(36.0),
            padding: Some(pad_xy(14.0, 8.0)),
            background_color: Some(bg),
            border,
            corner_radius: Some(Radius::PILL),
            flex_shrink: Some(0.0),
            ..Style::empty()
        },
    )
    .focusable(true)
    .semantics(semantics);
    WidgetNode::component(tap)
}
