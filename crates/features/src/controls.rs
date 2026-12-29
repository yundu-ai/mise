//! Core tactile controls and structural hairline borders shared by Desktop and Mobile shells.

use std::cell::Cell;
use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, PointerButton, PointerEventKind, WidgetNode,
};
use ironside_core::geometry::{Insets, Transform};
use ironside_core::style::{
    Border, BorderSides, BorderStyle, Color, CursorShape, FlexAlign, FlexDirection, FlexLayout,
    LayoutMode, StateStyle, Style,
};

use crate::icons::{MiseIcon, icon_node};
use crate::theme::{ControlSize, EditorialPalette, Motion, Radius, Space, Typography};

/// Maximum logical pointer drift (in pt) allowed between pointer-down and pointer-up to still
/// count as a deliberate tap instead of a scroll/drag gesture.
const TAP_SLOP_PT: f32 = 10.0;

/// Attaches a scroll-safe tap handler: arms on `Down`, disarms on `Cancel`/`Leave` or drift
/// exceeding `TAP_SLOP_PT`, and fires `on_tap` ONLY on `Up` so mobile scrolling never misfires.
fn attach_tap_handler(ctx: &mut BuildContext, on_tap: Rc<dyn Fn()>) {
    let down_pos: Rc<Cell<Option<(f32, f32)>>> = Rc::new(Cell::new(None));
    ctx.on_event(move |ev: &Event| {
        let Event::Pointer(p) = ev else {
            return EventPropagation::Continue;
        };
        match p.kind {
            PointerEventKind::Down if p.button == PointerButton::Left => {
                down_pos.set(Some(p.position));
                EventPropagation::Continue
            }
            PointerEventKind::Move => {
                if let Some((sx, sy)) = down_pos.get() {
                    let dx = p.position.0 - sx;
                    let dy = p.position.1 - sy;
                    if dx * dx + dy * dy > TAP_SLOP_PT * TAP_SLOP_PT {
                        down_pos.set(None);
                    }
                }
                EventPropagation::Continue
            }
            PointerEventKind::Cancel | PointerEventKind::Leave => {
                down_pos.set(None);
                EventPropagation::Continue
            }
            PointerEventKind::Up if p.button == PointerButton::Left => {
                if let Some((sx, sy)) = down_pos.take() {
                    let dx = p.position.0 - sx;
                    let dy = p.position.1 - sy;
                    if dx * dx + dy * dy <= TAP_SLOP_PT * TAP_SLOP_PT {
                        on_tap();
                        return EventPropagation::Stop;
                    }
                }
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    });
}

/// Interactive wrapper providing scroll-safe tap detection and Apple Fluid press feedback.
pub struct TapBox {
    build_child: Rc<dyn Fn() -> WidgetNode>,
    style: Style,
    on_tap: Rc<dyn Fn()>,
}

impl TapBox {
    pub fn node(
        build_child: impl Fn() -> WidgetNode + 'static,
        style: Style,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            build_child: Rc::new(build_child),
            style,
            on_tap: Rc::new(on_tap),
        })
    }
}

impl Component for TapBox {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        attach_tap_handler(ctx, Rc::clone(&self.on_tap));
        let mut merged = self.style.clone();
        if merged.cursor.is_none() {
            merged.cursor = Some(CursorShape::Pointer);
        }
        if merged.transition.is_none() {
            merged.transition = Some(Motion::PRESS_FEEDBACK);
        }
        if merged.states.is_none() {
            merged.states = Some(Box::new(StateStyle {
                pressed: Style {
                    opacity: Some(Motion::PRESS_OPACITY),
                    ..Style::empty()
                },
                ..StateStyle::default()
            }));
        }
        WidgetNode::container(vec![(self.build_child)()]).with_style(merged)
    }
}

/// Full-width thumb-zone primary CTA button (50pt tall, large rounded corners).
pub struct PrimaryCta;

impl PrimaryCta {
    pub fn node(
        label: impl Into<String>,
        bg: Color,
        fg: Color,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        let label = label.into();
        TapBox::node(
            move || WidgetNode::text(label.clone()).with_style(Typography::TITLE_SM.with_color(fg)),
            Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::Center,
                    cross_align: FlexAlign::Center,
                    gap: Space::XS,
                })),
                background_color: Some(bg),
                corner_radius: Some(Radius::LG),
                padding: Some(Insets::new(Space::SM, Space::LG, Space::SM, Space::LG)),
                min_height: Some(ControlSize::PRIMARY_CTA_HEIGHT),
                width_percent: Some(100.0),
                states: Some(Box::new(StateStyle {
                    pressed: Style {
                        transform: Some(Transform::scale(Motion::PRESS_SCALE, Motion::PRESS_SCALE)),
                        opacity: Some(Motion::PRESS_OPACITY),
                        ..Style::empty()
                    },
                    ..StateStyle::default()
                })),
                ..Style::empty()
            },
            on_tap,
        )
    }
}

/// Tactile pill button meeting Apple HIG 44pt minimum hit target (48pt in kitchen focus mode).
pub struct TapPill {
    label: String,
    icon: Option<MiseIcon>,
    bg: Color,
    fg: Color,
    border: Option<Color>,
    min_height: f32,
    on_tap: Rc<dyn Fn()>,
}

impl TapPill {
    pub fn node(
        label: impl Into<String>,
        bg: Color,
        fg: Color,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            label: label.into(),
            icon: None,
            bg,
            fg,
            border: None,
            min_height: ControlSize::TOUCH_MIN_HEIGHT,
            on_tap: Rc::new(on_tap),
        })
    }

    pub fn outlined(
        label: impl Into<String>,
        bg: Color,
        fg: Color,
        border: Color,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            label: label.into(),
            icon: None,
            bg,
            fg,
            border: Some(border),
            min_height: ControlSize::TOUCH_MIN_HEIGHT,
            on_tap: Rc::new(on_tap),
        })
    }

    pub fn cook_action(
        label: impl Into<String>,
        bg: Color,
        fg: Color,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            label: label.into(),
            icon: None,
            bg,
            fg,
            border: None,
            min_height: ControlSize::COOK_ACTION_HEIGHT,
            on_tap: Rc::new(on_tap),
        })
    }

    /// Outlined pill with a vector icon leading the label (font-independent on every platform).
    pub fn outlined_with_icon(
        icon: MiseIcon,
        label: impl Into<String>,
        bg: Color,
        fg: Color,
        border: Color,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            label: label.into(),
            icon: Some(icon),
            bg,
            fg,
            border: Some(border),
            min_height: ControlSize::TOUCH_MIN_HEIGHT,
            on_tap: Rc::new(on_tap),
        })
    }

    /// Tall kitchen-mode action pill with a vector icon leading the label.
    pub fn cook_action_with_icon(
        icon: MiseIcon,
        label: impl Into<String>,
        bg: Color,
        fg: Color,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            label: label.into(),
            icon: Some(icon),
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
        attach_tap_handler(ctx, Rc::clone(&self.on_tap));
        let border = self.border.map(|color| Border {
            width: ControlSize::DIVIDER_THICKNESS,
            color,
            style: BorderStyle::Solid,
        });
        let mut children = Vec::with_capacity(2);
        if let Some(icon) = self.icon {
            children.push(icon_node(icon, self.fg, 18.0));
        }
        children.push(
            WidgetNode::text(self.label.clone())
                .with_style(Typography::CALLOUT_STRONG.with_color(self.fg)),
        );
        WidgetNode::container(children).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: if self.icon.is_some() { Space::XS } else { 0.0 },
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

/// Circular 44pt icon button shared by Desktop toolbar and Mobile Large Title header.
pub fn icon_circle_button(
    icon: MiseIcon,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    TapBox::node(
        move || icon_node(icon, palette.ink_primary, 20.0),
        Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 0.0,
            })),
            background_color: Some(palette.surface_muted),
            corner_radius: Some(Radius::PILL),
            width: Some(ControlSize::TOUCH_MIN_HEIGHT),
            height: Some(ControlSize::TOUCH_MIN_HEIGHT),
            flex_shrink: Some(0.0),
            ..Style::empty()
        },
        on_tap,
    )
}

/// Subtle 1pt card border aligned with the active light/dark palette.
pub fn card_border(palette: EditorialPalette) -> Border {
    Border {
        width: ControlSize::DIVIDER_THICKNESS,
        color: palette.divider,
        style: BorderStyle::Solid,
    }
}

/// Bottom-only 1pt hairline border for grouped list rows and top toolbars.
pub fn hairline_bottom(palette: EditorialPalette) -> BorderSides {
    BorderSides {
        top: None,
        right: None,
        bottom: Some(card_border(palette)),
        left: None,
    }
}

/// Top-only 1pt hairline border for fixed bottom bars and sticky footers.
pub fn hairline_top(palette: EditorialPalette) -> BorderSides {
    BorderSides {
        top: Some(card_border(palette)),
        right: None,
        bottom: None,
        left: None,
    }
}

/// Right-only 1pt hairline border separating Desktop sidebars and Master-Detail panes.
pub fn hairline_right(palette: EditorialPalette) -> BorderSides {
    BorderSides {
        top: None,
        right: Some(card_border(palette)),
        bottom: None,
        left: None,
    }
}
