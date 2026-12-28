//! Crate-private interaction helpers shared by the input controls.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, PointerButton, PointerEventKind, WidgetNode,
};
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{Color, CursorShape, StateStyle, Style};
use ironside_reactivity::Signal;

/// Minimum touch target edge (Apple HIG 44pt).
pub(crate) const TOUCH_MIN: f32 = 44.0;

/// Writes `next` into `sig` and notifies `cb` only when the value actually changed.
pub(crate) fn commit<T: PartialEq + Clone + 'static>(
    sig: &Signal<T>,
    cb: Option<&Rc<dyn Fn(T)>>,
    next: T,
) {
    if sig.set_if_changed(next.clone())
        && let Some(cb) = cb
    {
        cb(next);
    }
}

/// Derives `parent/suffix` child semantic keys; `None` when the result is invalid.
pub(crate) fn child_key(
    parent: &SemanticKey,
    suffix: impl std::fmt::Display,
) -> Option<SemanticKey> {
    SemanticKey::new(format!("{}/{suffix}", parent.as_str())).ok()
}

/// Same colour with its alpha multiplied by `factor` (`0.0..=1.0`).
pub(crate) fn fade(color: Color, factor: f32) -> Color {
    let f = if factor.is_finite() {
        factor.clamp(0.0, 1.0)
    } else {
        0.0
    };
    Color::rgba(
        color.r,
        color.g,
        color.b,
        (f32::from(color.a) * f).round() as u8,
    )
}

/// Cursor for an enabled / disabled tap target.
pub(crate) fn cursor(enabled: bool) -> Option<CursorShape> {
    Some(if enabled {
        CursorShape::Pointer
    } else {
        CursorShape::NotAllowed
    })
}

/// Pressed-state feedback shared by tappable surfaces.
pub(crate) fn press_states() -> Option<Box<StateStyle>> {
    Some(Box::new(StateStyle {
        pressed: Style {
            opacity: Some(0.72),
            ..Style::empty()
        },
        ..StateStyle::default()
    }))
}

/// Pointer-tap wrapper: renders `child` and runs `on_tap` on a primary press.
pub(crate) struct Tap {
    child: Rc<dyn Fn() -> WidgetNode>,
    on_tap: Option<Rc<dyn Fn()>>,
}

impl Tap {
    /// Wraps a child builder; `on_tap = None` renders an inert (disabled) target.
    pub(crate) fn node(
        child: impl Fn() -> WidgetNode + 'static,
        on_tap: Option<Rc<dyn Fn()>>,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            child: Rc::new(child),
            on_tap,
        })
    }
}

impl Component for Tap {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let on_tap = self.on_tap.clone();
        ctx.on_event(move |ev: &Event| match (ev, &on_tap) {
            (Event::Pointer(p), Some(cb))
                if p.kind == PointerEventKind::Down && p.button == PointerButton::Left =>
            {
                cb();
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        });
        (self.child)()
    }
}
