//! [`ExpandableStack`]: column of capsule rows where one row at a time expands into a card.

use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole, SemanticState};
use ironside_core::style::{
    BoxShadow, Color, FlexAlign, FontWeight, Style, StyleTransition, TextOverflow, TransitionEasing,
};
use ironside_reactivity::Signal;
use ironside_widget::current_theme_tokens;

use super::flex::{column, positive, row};
use super::tap::{Pressable, TOUCH_MIN};

/// Expand / collapse transition.
const EXPAND_TRANSITION: StyleTransition = StyleTransition::new(260, TransitionEasing::EaseInOut);

/// One row of an [`ExpandableStack`].
#[derive(Clone)]
pub struct StackItem {
    /// Row title.
    pub title: String,
    /// Right-aligned summary shown in the collapsed capsule and expanded header.
    pub summary: String,
    /// Optional leading glyph / icon text.
    pub glyph: Option<String>,
    /// Builds the detail body shown when the row is expanded.
    pub body: Rc<dyn Fn() -> WidgetNode>,
}

impl StackItem {
    /// Row with `title`, `summary` and an expanded `body` builder.
    pub fn new(
        title: impl Into<String>,
        summary: impl Into<String>,
        body: impl Fn() -> WidgetNode + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            summary: summary.into(),
            glyph: None,
            body: Rc::new(body),
        }
    }

    /// Sets the leading glyph.
    pub fn glyph(mut self, glyph: impl Into<String>) -> Self {
        self.glyph = Some(glyph.into());
        self
    }
}

/// Next expanded index after tapping `index`: tapping the open row collapses it.
pub fn toggled(current: Option<usize>, index: usize) -> Option<usize> {
    if current == Some(index) {
        None
    } else {
        Some(index)
    }
}

/// Accordion-like stack of capsules; the expanded one grows into a detail card.
pub struct ExpandableStack {
    items: Vec<StackItem>,
    expanded: Signal<Option<usize>>,
    on_toggle: Option<Rc<dyn Fn(Option<usize>)>>,
    gap: f32,
    collapsed_height: f32,
    semantic_key: Option<SemanticKey>,
}

impl ExpandableStack {
    /// Stack over `items`; `expanded` holds the open row index (if any).
    pub fn new(items: Vec<StackItem>, expanded: Signal<Option<usize>>) -> Self {
        Self {
            items,
            expanded,
            on_toggle: None,
            gap: 8.0,
            collapsed_height: TOUCH_MIN,
            semantic_key: None,
        }
    }

    /// Called with the new expanded index after each toggle.
    pub fn on_toggle(mut self, f: impl Fn(Option<usize>) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    /// Vertical gap between rows.
    pub fn gap(mut self, gap: f32) -> Self {
        if gap.is_finite() {
            self.gap = gap.max(0.0);
        }
        self
    }

    /// Capsule height of collapsed rows (clamped to the 44pt touch minimum).
    pub fn collapsed_height(mut self, height: f32) -> Self {
        self.collapsed_height = positive(height, TOUCH_MIN).max(TOUCH_MIN);
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn header(item: &StackItem, expanded: bool) -> WidgetNode {
        let tokens = current_theme_tokens();
        let mut children = Vec::new();
        if let Some(glyph) = &item.glyph {
            children.push(WidgetNode::text(glyph.clone()).with_style(Style {
                font_size: Some(14.0),
                color: Some(tokens.text_muted),
                ..Style::empty()
            }));
        }
        children.push(WidgetNode::text(item.title.clone()).with_style(Style {
            font_size: Some(if expanded { 15.0 } else { 13.0 }),
            font_weight: Some(FontWeight::SemiBold),
            color: Some(tokens.text_primary),
            flex_grow: Some(1.0),
            text_overflow: Some(TextOverflow::Ellipsis),
            ..Style::empty()
        }));
        children.push(WidgetNode::text(item.summary.clone()).with_style(Style {
            font_size: Some(12.0),
            color: Some(tokens.text_muted),
            text_overflow: Some(TextOverflow::Ellipsis),
            ..Style::empty()
        }));
        WidgetNode::container(children).with_style(Style {
            layout: row(FlexAlign::Start, FlexAlign::Center, 10.0),
            width_percent: Some(100.0),
            ..Style::empty()
        })
    }

    fn row_node(&self, index: usize, item: &StackItem, open: Option<usize>) -> WidgetNode {
        let tokens = current_theme_tokens();
        let expanded = open == Some(index);
        let header_item = item.clone();
        let header: Rc<dyn Fn() -> WidgetNode> =
            Rc::new(move || Self::header(&header_item, expanded));
        let sig = self.expanded.clone();
        let on_toggle = self.on_toggle.clone();
        let on_tap: Rc<dyn Fn()> = Rc::new(move || {
            let next = toggled(sig.get_untracked(), index);
            sig.set(next);
            if let Some(cb) = &on_toggle {
                cb(next);
            }
        });
        let semantics = self
            .semantic_key
            .as_ref()
            .and_then(|k| SemanticKey::new(format!("{}/item-{index}", k.as_str())).ok())
            .map(|k| {
                WidgetSemantics::new(k, SemanticRole::Disclosure)
                    .with_label(item.title.clone())
                    .with_value(item.summary.clone())
                    .with_state(SemanticState {
                        expanded: Some(expanded),
                        ..SemanticState::default()
                    })
            });
        let pressable = Pressable::new(
            header,
            on_tap,
            Style {
                layout: row(FlexAlign::Start, FlexAlign::Center, 0.0),
                min_height: Some(self.collapsed_height),
                width_percent: Some(100.0),
                ..Style::empty()
            },
        )
        .semantics(semantics);
        let header_node = WidgetNode::keyed_component(format!("stack-header-{index}"), pressable);

        let mut children = vec![header_node];
        if expanded {
            children.push((item.body)());
        }
        let radius = if expanded {
            20.0
        } else {
            self.collapsed_height * 0.5
        };
        WidgetNode::container(children).with_style(Style {
            layout: column(
                FlexAlign::Start,
                FlexAlign::Stretch,
                if expanded { 12.0 } else { 0.0 },
            ),
            padding: Some(if expanded {
                Insets::new(6.0, 16.0, 16.0, 16.0)
            } else {
                Insets::new(0.0, 16.0, 0.0, 16.0)
            }),
            background_color: Some(tokens.surface_panel),
            corner_radius: Some(radius),
            box_shadow: Some(BoxShadow {
                offset_x: 0.0,
                offset_y: if expanded { 8.0 } else { 2.0 },
                blur_radius: if expanded { 24.0 } else { 8.0 },
                spread_radius: 0.0,
                color: Color::rgba(0, 0, 0, if expanded { 28 } else { 14 }),
            }),
            transition: Some(EXPAND_TRANSITION),
            ..Style::empty()
        })
    }
}

impl Component for ExpandableStack {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let open = self.expanded.get().filter(|i| *i < self.items.len());
        let rows = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| self.row_node(i, item, open))
            .collect();
        let node = WidgetNode::container(rows).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, self.gap),
            ..Style::empty()
        });
        match &self.semantic_key {
            Some(key) => node.semantics(WidgetSemantics::new(key.clone(), SemanticRole::List)),
            None => node,
        }
    }
}
