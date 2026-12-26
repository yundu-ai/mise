//! Navigation controls: floating capsule dock, cutout visual grid, and quick action fan.

mod cutout_grid;
mod floating_dock;
mod quick_action_fan;

#[cfg(test)]
mod tests;

pub use cutout_grid::{CutoutItem, CutoutItemGrid};
pub use floating_dock::{DockItem, FloatingCapsuleDock};
pub use quick_action_fan::{QuickAction, QuickActionFan};

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, PointerButton, PointerEventKind,
    WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode};

pub(super) type TapFn = Rc<dyn Fn()>;

pub(super) fn centered_flex(direction: FlexDirection, gap: f32) -> LayoutMode {
    LayoutMode::Flex(FlexLayout {
        direction,
        main_align: FlexAlign::Center,
        cross_align: FlexAlign::Center,
        gap,
    })
}

pub(super) fn child_key(base: Option<&SemanticKey>, suffix: &str) -> Option<SemanticKey> {
    base.and_then(|b| SemanticKey::new(format!("{}/{suffix}", b.as_str())).ok())
}

/// Focusable press wrapper handling primary pointer down and Enter/Space keys.
pub(super) struct ActionButton {
    build_child: Rc<dyn Fn() -> WidgetNode>,
    on_tap: TapFn,
    label: String,
    role: SemanticRole,
    selected: bool,
    expanded: Option<bool>,
    semantic_key: Option<SemanticKey>,
}

impl ActionButton {
    pub(super) fn new(
        label: impl Into<String>,
        build_child: impl Fn() -> WidgetNode + 'static,
        on_tap: TapFn,
    ) -> Self {
        Self {
            build_child: Rc::new(build_child),
            on_tap,
            label: label.into(),
            role: SemanticRole::Button,
            selected: false,
            expanded: None,
            semantic_key: None,
        }
    }

    pub(super) fn role(mut self, role: SemanticRole) -> Self {
        self.role = role;
        self
    }

    pub(super) fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub(super) fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub(super) fn key(mut self, key: Option<SemanticKey>) -> Self {
        self.semantic_key = key;
        self
    }

    pub(super) fn into_node(self) -> WidgetNode {
        WidgetNode::component(self)
    }
}

impl Component for ActionButton {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let on_tap = Rc::clone(&self.on_tap);
        ctx.on_event(move |event| {
            let triggered = match event {
                Event::Pointer(p) => {
                    p.kind == PointerEventKind::Down && p.button == PointerButton::Left
                }
                Event::Keyboard(k) => {
                    matches!(k.key, Key::Enter | Key::Space)
                        || matches!(&k.key, Key::Character(c) if c == " ")
                }
                _ => false,
            };
            if triggered {
                on_tap();
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            }
        });
        let node = (self.build_child)();
        match &self.semantic_key {
            Some(key) => node.semantics(
                WidgetSemantics::new(key.clone(), self.role)
                    .with_label(self.label.clone())
                    .with_state(SemanticState {
                        selected: self.selected,
                        expanded: self.expanded,
                        ..SemanticState::default()
                    }),
            ),
            None => node,
        }
    }
}
