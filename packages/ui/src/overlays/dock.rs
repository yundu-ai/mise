//! [`FloatingDock`]: capsule bottom bar with a raised circular primary action.

use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::geometry::{Insets, Transform};
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{
    Border, BorderStyle, Color, CursorShape, FlexDirection, FontWeight, StateStyle, Style,
    StyleTransition, TransitionEasing,
};
use ironside_reactivity::Signal;
use ironside_widget::current_theme_tokens;

use super::paint::{centered, soft_shadow, with_alpha};
use super::tap::{Callback, Tap, child_key};

/// Side item size (px) — meets the 44pt minimum touch target.
const ITEM_SIZE: f32 = 44.0;
/// Primary button diameter (px).
const PRIMARY_SIZE: f32 = 58.0;

/// One button of a [`FloatingDock`].
#[derive(Clone)]
pub struct DockItem {
    /// Icon glyph (e.g. `"+"`, `"☰"`).
    pub glyph: String,
    /// Accessible label.
    pub label: String,
    /// Invoked when the item is activated.
    pub on_tap: Rc<dyn Fn()>,
}

impl DockItem {
    /// Creates a dock item.
    pub fn new(
        glyph: impl Into<String>,
        label: impl Into<String>,
        on_tap: impl Fn() + 'static,
    ) -> Self {
        Self {
            glyph: glyph.into(),
            label: label.into(),
            on_tap: Rc::new(on_tap),
        }
    }
}

/// Floating capsule bar: `leading` icons, a raised round `primary` button, `trailing` icons.
///
/// Items are indexed left to right (`leading`, then `primary`, then `trailing`) for
/// [`FloatingDock::selected`].
pub struct FloatingDock {
    leading: Vec<DockItem>,
    primary: DockItem,
    trailing: Vec<DockItem>,
    selected: Option<Signal<Option<usize>>>,
    background: Option<Color>,
    primary_color: Option<Color>,
    icon_color: Option<Color>,
    selected_color: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

impl FloatingDock {
    /// Dock with `leading` items, a central `primary` action and `trailing` items.
    pub fn new(leading: Vec<DockItem>, primary: DockItem, trailing: Vec<DockItem>) -> Self {
        Self {
            leading,
            primary,
            trailing,
            selected: None,
            background: None,
            primary_color: None,
            icon_color: None,
            selected_color: None,
            semantic_key: None,
        }
    }

    /// Tracks / highlights the selected item index (updated on tap).
    pub fn selected(mut self, selected: Signal<Option<usize>>) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Capsule background (default translucent popup surface).
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Primary button fill (default theme accent).
    pub fn primary_color(mut self, color: Color) -> Self {
        self.primary_color = Some(color);
        self
    }

    /// Side icon colour (default muted text).
    pub fn icon_color(mut self, color: Color) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// Selected side icon colour (default primary text).
    pub fn selected_color(mut self, color: Color) -> Self {
        self.selected_color = Some(color);
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Total number of items including the primary button.
    pub fn len(&self) -> usize {
        self.leading.len() + 1 + self.trailing.len()
    }

    /// Always `false`: a dock has at least its primary button.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// Index of the primary button in the left-to-right order.
    pub fn primary_index(&self) -> usize {
        self.leading.len()
    }

    fn tap_for(&self, index: usize, item: &DockItem) -> Callback {
        let selected = self.selected.clone();
        let user = Rc::clone(&item.on_tap);
        Rc::new(move || {
            if let Some(sel) = &selected {
                sel.set(Some(index));
            }
            user();
        })
    }

    fn side(&self, index: usize, item: &DockItem, is_selected: bool) -> WidgetNode {
        let tokens = current_theme_tokens();
        let color = if is_selected {
            self.selected_color.unwrap_or(tokens.text_primary)
        } else {
            self.icon_color.unwrap_or(tokens.text_muted)
        };
        let pill = if is_selected {
            with_alpha(tokens.text_primary, 20)
        } else {
            Color::transparent()
        };
        let glyph = item.glyph.clone();
        Tap::node(
            item.label.clone(),
            move || {
                WidgetNode::container(vec![WidgetNode::text(glyph.clone()).with_style(Style {
                    font_size: Some(20.0),
                    color: Some(color),
                    ..Style::empty()
                })])
                .with_style(Style {
                    layout: Some(centered(FlexDirection::Row, 0.0)),
                    width: Some(ITEM_SIZE),
                    height: Some(ITEM_SIZE),
                    corner_radius: Some(ITEM_SIZE * 0.5),
                    background_color: Some(pill),
                    cursor: Some(CursorShape::Pointer),
                    transition: Some(StyleTransition::new(160, TransitionEasing::EaseOut)),
                    states: Some(Box::new(StateStyle {
                        pressed: Style {
                            transform: Some(Transform::scale(0.92, 0.92)),
                            ..Style::empty()
                        },
                        ..StateStyle::default()
                    })),
                    ..Style::empty()
                })
            },
            self.tap_for(index, item),
        )
        .selected(is_selected)
        .key(child_key(
            self.semantic_key.as_ref(),
            &format!("item-{index}"),
        ))
        .into_node()
    }

    fn primary_button(&self) -> WidgetNode {
        let tokens = current_theme_tokens();
        let fill = self.primary_color.unwrap_or(tokens.accent_primary);
        let fg = tokens.text_on_accent;
        let glyph = self.primary.glyph.clone();
        let index = self.primary_index();
        Tap::node(
            self.primary.label.clone(),
            move || {
                WidgetNode::container(vec![WidgetNode::text(glyph.clone()).with_style(Style {
                    font_size: Some(28.0),
                    font_weight: Some(FontWeight::Medium),
                    color: Some(fg),
                    ..Style::empty()
                })])
                .with_style(Style {
                    layout: Some(centered(FlexDirection::Row, 0.0)),
                    width: Some(PRIMARY_SIZE),
                    height: Some(PRIMARY_SIZE),
                    corner_radius: Some(PRIMARY_SIZE * 0.5),
                    background_color: Some(fill),
                    margin: Some(Insets::new(-10.0, 4.0, -10.0, 4.0)),
                    box_shadow: Some(soft_shadow(6.0, 16.0, 70)),
                    cursor: Some(CursorShape::Pointer),
                    transition: Some(StyleTransition::new(160, TransitionEasing::EaseOut)),
                    states: Some(Box::new(StateStyle {
                        hovered: Style {
                            transform: Some(Transform::scale(1.04, 1.04)),
                            ..Style::empty()
                        },
                        pressed: Style {
                            transform: Some(Transform::scale(0.94, 0.94)),
                            ..Style::empty()
                        },
                        ..StateStyle::default()
                    })),
                    ..Style::empty()
                })
            },
            self.tap_for(index, &self.primary),
        )
        .key(child_key(self.semantic_key.as_ref(), "primary"))
        .into_node()
    }
}

impl Component for FloatingDock {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let tokens = current_theme_tokens();
        let current = self.selected.as_ref().and_then(Signal::get);
        let mut children = Vec::with_capacity(self.len());
        for (i, item) in self.leading.iter().enumerate() {
            children.push(self.side(i, item, current == Some(i)));
        }
        children.push(self.primary_button());
        let offset = self.primary_index() + 1;
        for (i, item) in self.trailing.iter().enumerate() {
            children.push(self.side(offset + i, item, current == Some(offset + i)));
        }
        let bg = self
            .background
            .unwrap_or_else(|| with_alpha(tokens.surface_popup, 215));
        let mut node = WidgetNode::container(children).with_style(Style {
            layout: Some(centered(FlexDirection::Row, 14.0)),
            padding: Some(Insets::new(6.0, 14.0, 6.0, 14.0)),
            min_height: Some(ITEM_SIZE + 12.0),
            corner_radius: Some((ITEM_SIZE + 12.0) * 0.5),
            background_color: Some(bg),
            backdrop_blur: Some(20.0),
            border: Some(Border {
                width: 1.0,
                color: with_alpha(tokens.border_normal, 120),
                style: BorderStyle::Solid,
            }),
            box_shadow: Some(soft_shadow(10.0, 30.0, 45)),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            node = node.semantics(WidgetSemantics::new(key.clone(), SemanticRole::Nav));
        }
        node
    }
}
