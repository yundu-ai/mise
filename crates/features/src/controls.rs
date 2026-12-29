//! Core tactile controls, soft-glass chrome buttons, and subtle hairline dividers shared
//! across Desktop and Mobile shells.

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

use crate::icons::{MiseIcon, mise_icon_node};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, Material, Motion, Radius, Space, Typography,
};

/// Maximum logical pointer drift (in pt) allowed between pointer-down and pointer-up to still
/// count as a deliberate tap instead of a scroll/drag gesture.
const TAP_SLOP_PT: f32 = 10.0;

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

/// Full-width thumb-zone primary CTA button (48pt tall, pill-like large rounded corners + glow).
pub struct PrimaryCta;

impl PrimaryCta {
    pub fn node(
        label: impl Into<String>,
        bg: Color,
        fg: Color,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        let label = label.into();
        let palette = EditorialPalette::from_current_theme();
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
                box_shadow: Some(Elevation::accent_cta(palette)),
                corner_radius: Some(Radius::LG),
                padding: Some(Insets::new(Space::SM, Space::LG, Space::SM, Space::LG)),
                min_height: Some(ControlSize::PRIMARY_CTA_HEIGHT),
                width_percent: Some(100.0),
                states: Some(Box::new(StateStyle {
                    hovered: Style {
                        opacity: Some(0.95),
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
            },
            on_tap,
        )
    }
}

/// Tactile button or filter chip meeting Apple HIG 44pt minimum hit target (48pt in kitchen mode).
pub struct TapPill {
    label: String,
    bg: Color,
    fg: Color,
    border: Option<Color>,
    corner_radius: f32,
    min_height: f32,
    glass: bool,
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
            bg,
            fg,
            border: None,
            corner_radius: Radius::MD,
            min_height: ControlSize::TOUCH_MIN_HEIGHT,
            glass: false,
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
            bg,
            fg,
            border: Some(border),
            corner_radius: Radius::MD,
            min_height: ControlSize::TOUCH_MIN_HEIGHT,
            glass: false,
            on_tap: Rc::new(on_tap),
        })
    }

    /// Pill-shaped filter chip reserved for selection toggles.
    pub fn chip(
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
            corner_radius: Radius::PILL,
            min_height: ControlSize::TOUCH_MIN_HEIGHT,
            glass: false,
            on_tap: Rc::new(on_tap),
        })
    }

    /// Translucent frosted-glass pill for filter chips and floating photo overlays.
    pub fn chip_outlined(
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
            corner_radius: Radius::PILL,
            min_height: ControlSize::TOUCH_MIN_HEIGHT,
            glass: true,
            on_tap: Rc::new(on_tap),
        })
    }

    /// Smoked dark glass action pill floating directly over dish photography.
    pub fn photo_glass(
        label: impl Into<String>,
        palette: EditorialPalette,
        on_tap: impl Fn() + 'static,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            label: label.into(),
            bg: palette.surface_glass_dark,
            fg: palette.photo_ink,
            border: Some(palette.glass_border),
            corner_radius: Radius::PILL,
            min_height: ControlSize::TOUCH_MIN_HEIGHT,
            glass: true,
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
            bg,
            fg,
            border: None,
            corner_radius: Radius::LG,
            min_height: ControlSize::COOK_ACTION_HEIGHT,
            glass: false,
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
            backdrop_blur: self.glass.then_some(Material::BLUR_GLASS),
            corner_radius: Some(self.corner_radius),
            padding: Some(ControlSize::PILL_PADDING),
            min_height: Some(self.min_height),
            flex_shrink: Some(0.0),
            cursor: Some(CursorShape::Pointer),
            transition: Some(Motion::PRESS_FEEDBACK),
            states: Some(Box::new(StateStyle {
                hovered: Style {
                    opacity: Some(0.92),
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

/// Circular 44pt frosted-glass icon button shared by Desktop toolbar and Mobile header.
pub fn icon_circle_button(
    icon: MiseIcon,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    TapBox::node(
        move || mise_icon_node(icon, 18.0, palette.ink_primary),
        Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 0.0,
            })),
            background_color: Some(palette.surface_glass),
            border: Some(Material::glass_border(palette)),
            inset_shadow: Some(Material::glass_highlight(palette)),
            box_shadow: Some(Elevation::card(palette)),
            backdrop_blur: Some(Material::BLUR_GLASS),
            corner_radius: Some(Radius::PILL),
            width: Some(ControlSize::TOUCH_MIN_HEIGHT),
            height: Some(ControlSize::TOUCH_MIN_HEIGHT),
            flex_shrink: Some(0.0),
            ..Style::empty()
        },
        on_tap,
    )
}

/// Non-interactive frosted dark glass metadata badge for overlaying on dish photography.
pub fn photo_glass_badge(label: impl Into<String>, palette: EditorialPalette) -> WidgetNode {
    WidgetNode::container(vec![
        WidgetNode::text(label.into())
            .with_style(Typography::CAPTION.with_color(palette.photo_ink)),
    ])
    .with_style(Style {
        background_color: Some(palette.surface_glass_dark),
        border: Some(Material::glass_border(palette)),
        backdrop_blur: Some(Material::BLUR_GLASS),
        corner_radius: Some(Radius::PILL),
        padding: Some(Insets::new(Space::XXS, Space::SM, Space::XXS, Space::SM)),
        flex_shrink: Some(0.0),
        ..Style::empty()
    })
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
