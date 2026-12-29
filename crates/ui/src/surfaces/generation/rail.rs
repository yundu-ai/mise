//! Hover / tap revealed vertical action rail for [`super::GenerationCard`].

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, PointerButton, PointerEventKind, PointerType,
    WidgetNode, WidgetSemantics,
};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{Color, FlexAlign, Style};
use ironside_reactivity::Signal;

use super::CardAction;
use crate::surfaces::flex::{column, row};
use crate::surfaces::tap::{Pressable, TOUCH_MIN};

/// Full-size transparent overlay that tracks hover and shows round action buttons on the right.
pub(crate) struct ActionRail {
    pub(crate) actions: Rc<[CardAction]>,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) semantic_key: Option<SemanticKey>,
}

impl Component for ActionRail {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let shown: Signal<bool> = ctx.use_state("rail_shown", || Signal::new(false));
        let sig = shown;
        ctx.on_event(move |event| match event {
            Event::Pointer(p) => match p.kind {
                PointerEventKind::Enter if p.pointer_type != PointerType::Touch => {
                    sig.set_if_changed(true);
                    EventPropagation::Continue
                }
                // Touch has no hover: a finger leaving the card (or the rail appearing under it)
                // must not dismiss a rail that a tap just toggled open.
                PointerEventKind::Leave | PointerEventKind::Cancel
                    if p.pointer_type != PointerType::Touch =>
                {
                    sig.set_if_changed(false);
                    EventPropagation::Continue
                }
                // Touch devices have no hover: a tap on the card toggles the rail.
                PointerEventKind::Down if p.button == PointerButton::Left => {
                    sig.set(!sig.get_untracked());
                    EventPropagation::Continue
                }
                _ => EventPropagation::Continue,
            },
            _ => EventPropagation::Continue,
        });

        let mut children = Vec::new();
        if shown.get() {
            let buttons = self
                .actions
                .iter()
                .enumerate()
                .map(|(i, action)| self.button(i, action))
                .collect();
            children.push(WidgetNode::container(buttons).with_style(Style {
                layout: column(FlexAlign::Center, FlexAlign::Center, 0.0),
                ..Style::empty()
            }));
        }
        WidgetNode::container(children).with_style(Style {
            // Stay a regular Stack child that fills the card: absolutely positioned rail roots
            // drift outside clipped scroll containers on the mobile shells.
            layout: row(FlexAlign::End, FlexAlign::End, 0.0),
            width: Some(self.width),
            height: Some(self.height),
            padding: Some(Insets::new(8.0, 4.0, 8.0, 4.0)),
            ..Style::empty()
        })
    }
}

impl ActionRail {
    fn button(&self, index: usize, action: &CardAction) -> WidgetNode {
        let glyph = action.glyph.clone();
        let child: Rc<dyn Fn() -> WidgetNode> = Rc::new(move || {
            WidgetNode::container(vec![WidgetNode::text(glyph.clone()).with_style(Style {
                font_size: Some(14.0),
                color: Some(Color::white()),
                ..Style::empty()
            })])
            .with_style(Style {
                layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                width: Some(32.0),
                height: Some(32.0),
                corner_radius: Some(16.0),
                background_color: Some(Color::rgba(255, 255, 255, 64)),
                backdrop_blur: Some(12.0),
                ..Style::empty()
            })
        });
        let semantics = self
            .semantic_key
            .as_ref()
            .and_then(|k| SemanticKey::new(format!("{}/action-{index}", k.as_str())).ok())
            .map(|k| {
                WidgetSemantics::new(k, SemanticRole::Button).with_label(action.label.clone())
            });
        WidgetNode::component(
            Pressable::new(
                child,
                Rc::clone(&action.on_tap),
                Style {
                    layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                    width: Some(TOUCH_MIN),
                    height: Some(TOUCH_MIN),
                    ..Style::empty()
                },
            )
            .semantics(semantics),
        )
    }
}
