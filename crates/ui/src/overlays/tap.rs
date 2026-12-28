//! Private tappable wrapper shared by the overlay controls (pointer + Enter/Space).

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, PointerButton, PointerEventKind,
    WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};

pub(crate) type Callback = Rc<dyn Fn()>;

/// Focusable button-like wrapper: `build_child` renders the visual, `on_tap` fires on
/// primary pointer down or Enter / Space.
pub(crate) struct Tap {
    build_child: Rc<dyn Fn() -> WidgetNode>,
    on_tap: Callback,
    enabled: bool,
    label: String,
    semantic_key: Option<SemanticKey>,
    selected: bool,
}

impl Tap {
    pub(crate) fn node(
        label: impl Into<String>,
        build_child: impl Fn() -> WidgetNode + 'static,
        on_tap: Callback,
    ) -> Self {
        Self {
            build_child: Rc::new(build_child),
            on_tap,
            enabled: true,
            label: label.into(),
            semantic_key: None,
            selected: false,
        }
    }

    pub(crate) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub(crate) fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub(crate) fn key(mut self, key: Option<SemanticKey>) -> Self {
        self.semantic_key = key;
        self
    }

    pub(crate) fn into_node(self) -> WidgetNode {
        WidgetNode::component(self)
    }
}

impl Component for Tap {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(self.enabled);
        let on_tap = Rc::clone(&self.on_tap);
        let enabled = self.enabled;
        ctx.on_event(move |event| {
            if !enabled {
                return EventPropagation::Continue;
            }
            let fire = match event {
                Event::Pointer(p) => {
                    p.kind == PointerEventKind::Down && p.button == PointerButton::Left
                }
                Event::Keyboard(k) => {
                    matches!(k.key, Key::Enter | Key::Space)
                        || matches!(&k.key, Key::Character(c) if c == " ")
                }
                _ => false,
            };
            if fire {
                on_tap();
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            }
        });
        let node = (self.build_child)();
        match &self.semantic_key {
            Some(key) => node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Button)
                    .with_label(self.label.clone())
                    .with_state(SemanticState {
                        disabled: !self.enabled,
                        selected: self.selected,
                        ..SemanticState::default()
                    }),
            ),
            None => node,
        }
    }
}

/// Derives `"{base}/{suffix}"` from an optional base key.
pub(crate) fn child_key(base: Option<&SemanticKey>, suffix: &str) -> Option<SemanticKey> {
    base.and_then(|b| SemanticKey::new(format!("{}/{suffix}", b.as_str())).ok())
}
