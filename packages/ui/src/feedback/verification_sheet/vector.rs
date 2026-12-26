//! Vector badges and low-level layout/button primitives for [`super::VerificationSheet`].

use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, PointerButton, PointerEventKind,
    WidgetNode, WidgetSemantics,
};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{
    SemanticKey, SemanticRole, StrokeLineCap, StrokeLineJoin, VectorColor, VectorGraphicData,
    VectorPrimitive,
};
use ironside_core::style::{
    Border, Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, Style,
};

use crate::theme::{Motion, Radius, Spacing, pad_xy};

pub(super) type TapCallback = Rc<dyn Fn()>;

/// Builds a circular vector badge for a verified checkmark or failure cross.
pub fn check_badge_vector(verified: bool, color: Color) -> VectorGraphicData {
    let (d, title, label) = if verified {
        (
            "M 6.8 12.2 L 10.4 15.8 L 17.4 8.6",
            "Verified badge",
            "checkmark",
        )
    } else {
        (
            "M 8.2 8.2 L 15.8 15.8 M 15.8 8.2 L 8.2 15.8",
            "Failed badge",
            "crossmark",
        )
    };
    VectorGraphicData {
        title: title.into(),
        description: None,
        view_box: [0.0, 0.0, 24.0, 24.0],
        primitives: vec![
            VectorPrimitive::Circle {
                cx: 12.0,
                cy: 12.0,
                r: 10.5,
                fill: Some(VectorColor::fixed(color)),
                stroke: None,
                stroke_width: None,
                stroke_linecap: None,
                stroke_linejoin: None,
                label: Some("badge-bg".into()),
            },
            VectorPrimitive::Path {
                d: d.into(),
                fill: None,
                stroke: Some(VectorColor::fixed(Color::white())),
                stroke_width: Some(2.3),
                stroke_linecap: Some(StrokeLineCap::Round),
                stroke_linejoin: Some(StrokeLineJoin::Round),
                label: Some(label.into()),
            },
        ],
    }
}

pub(super) fn txt(
    text: impl Into<String>,
    size: f32,
    weight: FontWeight,
    color: Color,
) -> WidgetNode {
    WidgetNode::text(text).with_style(Style {
        font_size: Some(size),
        font_weight: Some(weight),
        color: Some(color),
        ..Style::empty()
    })
}

pub(super) fn col(main: FlexAlign, cross: FlexAlign, gap: f32) -> Option<LayoutMode> {
    flex(FlexDirection::Column, main, cross, gap)
}

pub(super) fn row(main: FlexAlign, cross: FlexAlign, gap: f32) -> Option<LayoutMode> {
    flex(FlexDirection::Row, main, cross, gap)
}

fn flex(
    direction: FlexDirection,
    main: FlexAlign,
    cross: FlexAlign,
    gap: f32,
) -> Option<LayoutMode> {
    Some(LayoutMode::Flex(FlexLayout {
        direction,
        main_align: main,
        cross_align: cross,
        gap,
    }))
}

pub(super) fn child_key(base: Option<&SemanticKey>, suffix: &str) -> Option<SemanticKey> {
    base.and_then(|b| SemanticKey::new(format!("{}/{suffix}", b.as_str())).ok())
}

pub(super) fn badge_node(verified: bool, color: Color, size: f32) -> WidgetNode {
    WidgetNode::vector_graphic(Arc::new(check_badge_vector(verified, color))).with_style(Style {
        width: Some(size),
        height: Some(size),
        flex_shrink: Some(0.0),
        ..Style::empty()
    })
}

pub(super) fn dot_node(color: Color) -> WidgetNode {
    WidgetNode::container(Vec::new()).with_style(Style {
        width: Some(10.0),
        height: Some(10.0),
        margin: Some(Insets::all(5.0)),
        corner_radius: Some(Radius::PILL),
        background_color: Some(color),
        ..Style::empty()
    })
}

pub(super) fn pill_button(
    text: &'static str,
    fg: Color,
    bg: Color,
    border: Option<Border>,
    on_tap: TapCallback,
    key: Option<SemanticKey>,
) -> WidgetNode {
    MiniButton::node(
        text,
        move || {
            WidgetNode::container(vec![txt(text, 12.0, FontWeight::Medium, fg)]).with_style(Style {
                padding: Some(pad_xy(Spacing::SM, 5.0)),
                corner_radius: Some(Radius::PILL),
                background_color: Some(bg),
                border,
                cursor: Some(CursorShape::Pointer),
                transition: Some(Motion::PRESS),
                ..Style::empty()
            })
        },
        on_tap,
        key,
    )
}

pub(super) struct MiniButton {
    label: String,
    node_fn: Rc<dyn Fn() -> WidgetNode>,
    on_tap: TapCallback,
    key: Option<SemanticKey>,
}

impl MiniButton {
    pub(super) fn node(
        label: impl Into<String>,
        node_fn: impl Fn() -> WidgetNode + 'static,
        on_tap: TapCallback,
        key: Option<SemanticKey>,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            label: label.into(),
            node_fn: Rc::new(node_fn),
            on_tap,
            key,
        })
    }
}

impl Component for MiniButton {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let on_tap = Rc::clone(&self.on_tap);
        ctx.on_event(move |event| {
            let fire = match event {
                Event::Pointer(p) => {
                    p.kind == PointerEventKind::Down && p.button == PointerButton::Left
                }
                Event::Keyboard(k) => matches!(k.key, Key::Enter | Key::Space),
                _ => false,
            };
            if fire {
                on_tap();
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            }
        });
        let node = (self.node_fn)();
        match &self.key {
            Some(key) => node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Button)
                    .with_label(self.label.clone()),
            ),
            None => node,
        }
    }
}
