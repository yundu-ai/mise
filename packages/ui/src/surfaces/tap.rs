//! [`Pressable`]: internal tap/keyboard activation wrapper used by surface controls.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, PointerButton, PointerEventKind,
    WidgetNode, WidgetSemantics,
};
use ironside_core::geometry::Transform;
use ironside_core::style::{CursorShape, StateStyle, Style, StyleTransition, TransitionEasing};

/// Minimum touch target edge (Apple HIG 44pt).
pub(crate) const TOUCH_MIN: f32 = 44.0;

/// Short press feedback transition.
pub(crate) const PRESS_TRANSITION: StyleTransition =
    StyleTransition::new(120, TransitionEasing::EaseOut);

/// Focusable container that fires `on_tap` on left-pointer down, Enter or Space.
pub(crate) struct Pressable {
    child: Rc<dyn Fn() -> WidgetNode>,
    on_tap: Rc<dyn Fn()>,
    style: Style,
    semantics: Option<WidgetSemantics>,
}

impl Pressable {
    pub(crate) fn new(
        child: Rc<dyn Fn() -> WidgetNode>,
        on_tap: Rc<dyn Fn()>,
        style: Style,
    ) -> Self {
        Self {
            child,
            on_tap,
            style,
            semantics: None,
        }
    }

    pub(crate) fn semantics(mut self, semantics: Option<WidgetSemantics>) -> Self {
        self.semantics = semantics;
        self
    }
}

/// Returns `true` for events that should activate a pressable control.
pub(crate) fn is_activation(event: &Event) -> bool {
    match event {
        Event::Pointer(p) => p.kind == PointerEventKind::Down && p.button == PointerButton::Left,
        Event::Keyboard(k) => {
            matches!(k.key, Key::Enter | Key::Space)
                || matches!(&k.key, Key::Character(c) if c == " ")
        }
        _ => false,
    }
}

impl Component for Pressable {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let on_tap = Rc::clone(&self.on_tap);
        ctx.on_event(move |event| {
            if is_activation(event) {
                on_tap();
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            }
        });
        let style = Style {
            cursor: Some(CursorShape::Pointer),
            transition: self.style.transition.or(Some(PRESS_TRANSITION)),
            states: Some(Box::new(StateStyle {
                pressed: Style {
                    transform: Some(Transform::scale(0.97, 0.97)),
                    opacity: Some(0.85),
                    ..Style::empty()
                },
                ..StateStyle::default()
            })),
            ..self.style.clone()
        };
        let node = WidgetNode::container(vec![(self.child)()]).with_style(style);
        match &self.semantics {
            Some(s) => node.semantics(s.clone()),
            None => node,
        }
    }
}
