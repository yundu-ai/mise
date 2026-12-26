//! Reusable tactile pill buttons and hairline dividers for Mise views.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, PointerButton, PointerEventKind, WidgetNode,
};
use ironside_core::geometry::Transform;
use ironside_core::style::{
    Border, BorderStyle, Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, LayoutMode,
    StateStyle, Style,
};

use crate::theme::{ControlSize, EditorialPalette, Motion, Radius, Typography};

pub(crate) struct TapPill {
    label: String,
    bg: Color,
    fg: Color,
    border: Option<Color>,
    min_height: f32,
    on_tap: Rc<dyn Fn()>,
}

impl TapPill {
    /// Standard interactive pill button meeting Apple HIG 44pt minimum touch target.
    pub(crate) fn node(
        label: impl Into<String>,
        bg: Color,
        fg: Color,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            label: label.into(),
            bg,
            fg,
            border: None,
            min_height: ControlSize::TOUCH_MIN_HEIGHT,
            on_tap: Rc::new(on_tap),
        })
    }

    /// Outlined secondary pill button for low-emphasis actions (e.g. Discard, Theme Toggle).
    pub(crate) fn outlined(
        label: impl Into<String>,
        bg: Color,
        fg: Color,
        border: Color,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            label: label.into(),
            bg,
            fg,
            border: Some(border),
            min_height: ControlSize::TOUCH_MIN_HEIGHT,
            on_tap: Rc::new(on_tap),
        })
    }

    /// Enlarged 48pt primary action button for kitchen / cooking ergonomics (HIG + M3 48dp).
    pub(crate) fn cook_action(
        label: impl Into<String>,
        bg: Color,
        fg: Color,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            label: label.into(),
            bg,
            fg,
            border: None,
            min_height: ControlSize::COOK_ACTION_HEIGHT,
            on_tap: Rc::new(on_tap),
        })
    }
}

impl Component for TapPill {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let on_tap = Rc::clone(&self.on_tap);
        ctx.on_event(move |ev: &Event| {
            if matches!(
                ev,
                Event::Pointer(p)
                    if p.kind == PointerEventKind::Down && p.button == PointerButton::Left
            ) {
                on_tap();
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            }
        });
        let border = self.border.map(|color| Border {
            width: ControlSize::DIVIDER_THICKNESS,
            color,
            style: BorderStyle::Solid,
        });
        WidgetNode::container(vec![
            WidgetNode::text(self.label.clone())
                .with_style(Typography::CALLOUT_STRONG.with_color(self.fg)),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 0.0,
            })),
            background_color: Some(self.bg),
            border,
            corner_radius: Some(Radius::PILL),
            padding: Some(ControlSize::PILL_PADDING),
            min_height: Some(self.min_height),
            flex_shrink: Some(0.0),
            cursor: Some(CursorShape::Pointer),
            transition: Some(Motion::PRESS_FEEDBACK),
            states: Some(Box::new(StateStyle {
                hovered: Style {
                    opacity: Some(0.94),
                    ..Style::empty()
                },
                pressed: Style {
                    transform: Some(Transform::scale(Motion::PRESS_SCALE, Motion::PRESS_SCALE)),
                    opacity: Some(Motion::PRESS_OPACITY),
                    ..Style::empty()
                },
                ..StateStyle::default()
            })),
            ..Style::empty()
        })
    }
}

/// Subtle 1pt card border aligned with the active light/dark palette.
pub(crate) fn card_border(palette: EditorialPalette) -> Border {
    Border {
        width: ControlSize::DIVIDER_THICKNESS,
        color: palette.divider,
        style: BorderStyle::Solid,
    }
}
