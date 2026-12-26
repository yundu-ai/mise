//! [`FloatingCapsuleDock`]: frosted capsule bottom navigation bar with a raised circular primary button.

use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::geometry::{Insets, Transform};
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{Color, CursorShape, FlexDirection, FontWeight, StateStyle, Style};
use ironside_reactivity::Signal;

use super::{ActionButton, TapFn, centered_flex, child_key};
use crate::theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, soft_shadow, with_alpha,
};

/// Minimum side button size (pt) meeting touch-target guidelines.
const SIDE_SIZE: f32 = 44.0;
/// Raised circular primary action diameter (pt).
const PRIMARY_SIZE: f32 = 58.0;

/// Single navigation entry inside a [`FloatingCapsuleDock`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockItem {
    pub id: String,
    pub label: String,
    pub glyph: String,
}

impl DockItem {
    /// Creates a new dock item.
    pub fn new(id: impl Into<String>, label: impl Into<String>, glyph: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            glyph: glyph.into(),
        }
    }
}

/// Floating frosted-glass capsule dock with side navigation buttons and a central raised primary action.
pub struct FloatingCapsuleDock {
    leading: Vec<DockItem>,
    trailing: Vec<DockItem>,
    active: Signal<String>,
    primary_glyph: String,
    primary_label: String,
    on_select: Option<Rc<dyn Fn(String)>>,
    on_primary: Option<TapFn>,
    background: Option<Color>,
    primary_color: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

impl FloatingCapsuleDock {
    /// Creates a dock with `leading` and `trailing` navigation groups bound to `active`.
    pub fn new(leading: Vec<DockItem>, trailing: Vec<DockItem>, active: Signal<String>) -> Self {
        Self {
            leading,
            trailing,
            active,
            primary_glyph: "+".into(),
            primary_label: "Create".into(),
            on_select: None,
            on_primary: None,
            background: None,
            primary_color: None,
            semantic_key: None,
        }
    }

    /// Sets the glyph displayed inside the central primary button.
    pub fn primary_glyph(mut self, glyph: impl Into<String>) -> Self {
        self.primary_glyph = glyph.into();
        self
    }

    /// Sets the accessible label of the central primary button.
    pub fn primary_label(mut self, label: impl Into<String>) -> Self {
        self.primary_label = label.into();
        self
    }

    /// Callback invoked with the selected item's `id` after updating `active`.
    pub fn on_select(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// Callback invoked when the central primary button is activated.
    pub fn on_primary(mut self, f: impl Fn() + 'static) -> Self {
        self.on_primary = Some(Rc::new(f));
        self
    }

    /// Overrides the frosted capsule background color.
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Overrides the central primary button fill color.
    pub fn primary_color(mut self, color: Color) -> Self {
        self.primary_color = Some(color);
        self
    }

    /// Attaches a base semantic key for the dock and its child buttons.
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Total number of buttons including the central primary button.
    pub fn total_items(&self) -> usize {
        self.leading.len() + 1 + self.trailing.len()
    }

    fn side_button(&self, item: &DockItem, is_active: bool) -> WidgetNode {
        let tokens = active_tokens();
        let fg = if is_active {
            tokens.text_primary
        } else {
            tokens.text_muted
        };
        let fill = if is_active {
            with_alpha(tokens.text_primary, 24)
        } else {
            Color::transparent()
        };
        let hover_fill = with_alpha(tokens.text_primary, if is_active { 34 } else { 14 });
        let glyph = item.glyph.clone();
        let id = item.id.clone();
        let active = self.active.clone();
        let on_select = self.on_select.clone();
        let tap: TapFn = Rc::new(move || {
            active.set(id.clone());
            if let Some(cb) = &on_select {
                cb(id.clone());
            }
        });

        ActionButton::new(
            item.label.clone(),
            move || {
                let text = WidgetNode::text(glyph.clone()).with_style(Style {
                    font_size: Some(20.0),
                    font_weight: Some(if is_active {
                        FontWeight::SemiBold
                    } else {
                        FontWeight::Normal
                    }),
                    color: Some(fg),
                    ..Style::empty()
                });
                WidgetNode::container(vec![text]).with_style(Style {
                    layout: Some(centered_flex(FlexDirection::Row, 0.0)),
                    width: Some(SIDE_SIZE),
                    height: Some(SIDE_SIZE),
                    corner_radius: Some(Radius::PILL),
                    background_color: Some(fill),
                    cursor: Some(CursorShape::Pointer),
                    transition: Some(Motion::PRESS),
                    states: Some(Box::new(StateStyle {
                        hovered: Style {
                            background_color: Some(hover_fill),
                            ..Style::empty()
                        },
                        pressed: Style {
                            transform: Some(Transform::scale(0.92, 0.92)),
                            ..Style::empty()
                        },
                        ..StateStyle::default()
                    })),
                    ..Style::empty()
                })
            },
            tap,
        )
        .selected(is_active)
        .key(child_key(
            self.semantic_key.as_ref(),
            &format!("item-{}", item.id),
        ))
        .into_node()
    }

    fn primary_button(&self) -> WidgetNode {
        let tokens = active_tokens();
        let fill = self.primary_color.unwrap_or(tokens.accent_primary);
        let fg = tokens.text_on_accent;
        let glyph = self.primary_glyph.clone();
        let on_primary = self.on_primary.clone();
        let tap: TapFn = Rc::new(move || {
            if let Some(cb) = &on_primary {
                cb();
            }
        });

        ActionButton::new(
            self.primary_label.clone(),
            move || {
                let text = WidgetNode::text(glyph.clone()).with_style(Style {
                    font_size: Some(28.0),
                    font_weight: Some(FontWeight::Medium),
                    color: Some(fg),
                    ..Style::empty()
                });
                WidgetNode::container(vec![text]).with_style(Style {
                    layout: Some(centered_flex(FlexDirection::Row, 0.0)),
                    width: Some(PRIMARY_SIZE),
                    height: Some(PRIMARY_SIZE),
                    corner_radius: Some(Radius::PILL),
                    background_color: Some(fill),
                    margin: Some(Insets::new(-10.0, Spacing::XXS, -10.0, Spacing::XXS)),
                    box_shadow: Some(soft_shadow(8.0, 18.0, 76)),
                    cursor: Some(CursorShape::Pointer),
                    transition: Some(Motion::PRESS),
                    states: Some(Box::new(StateStyle {
                        hovered: Style {
                            transform: Some(Transform::scale(1.04, 1.04)),
                            ..Style::empty()
                        },
                        pressed: Style {
                            transform: Some(Transform::scale(
                                Motion::PRESS_SCALE,
                                Motion::PRESS_SCALE,
                            )),
                            ..Style::empty()
                        },
                        ..StateStyle::default()
                    })),
                    ..Style::empty()
                })
            },
            tap,
        )
        .key(child_key(self.semantic_key.as_ref(), "primary"))
        .into_node()
    }

    fn side_group(&self, items: &[DockItem], current: &str) -> WidgetNode {
        let children: Vec<WidgetNode> = items
            .iter()
            .map(|item| self.side_button(item, item.id == current))
            .collect();
        WidgetNode::container(children).with_style(Style {
            layout: Some(centered_flex(FlexDirection::Row, Spacing::XXS)),
            ..Style::empty()
        })
    }
}

impl Component for FloatingCapsuleDock {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let tokens = active_tokens();
        let current = self.active.get();
        let children = vec![
            self.side_group(&self.leading, &current),
            self.primary_button(),
            self.side_group(&self.trailing, &current),
        ];
        let bg = self
            .background
            .unwrap_or_else(|| with_alpha(tokens.surface_popup, 212));
        let mut node = WidgetNode::container(children).with_style(Style {
            layout: Some(centered_flex(FlexDirection::Row, Spacing::SM)),
            padding: Some(Insets::new(6.0, Spacing::SM, 6.0, Spacing::SM)),
            min_height: Some(SIDE_SIZE + Spacing::SM),
            corner_radius: Some(Radius::PILL),
            background_color: Some(bg),
            backdrop_blur: Some(24.0),
            border: Some(hairline_border(tokens, 115)),
            box_shadow: Some(soft_shadow(10.0, 28.0, 48)),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            node = node.semantics(WidgetSemantics::new(key.clone(), SemanticRole::Nav));
        }
        node
    }
}
