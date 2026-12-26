//! Six compact informational micro-widgets sharing the unified [`MicroWidgetCard`] frame.

mod date_stepper;
mod heatmap;
mod ledger;
mod sticky_note;
mod timeline;
mod tracker;

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{Color, FlexAlign, FontWeight, Style};

use crate::theme::{
    Radius, Spacing, active_tokens, hairline_border, pad_all, pad_xy, soft_shadow, solid_border,
    with_alpha,
};

use super::{column, positive, row, text_node};

pub use date_stepper::DateStepperWidget;
pub use heatmap::HabitHeatmapWidget;
pub use ledger::{LedgerRow, QuickLedgerWidget};
pub use sticky_note::StickyNoteWidget;
pub use timeline::{TimelineBlock, TimelineStripWidget};
pub use tracker::TrackerBarWidget;

/// Shared container frame for all micro-widgets (header, body slot, optional footer).
pub struct MicroWidgetCard {
    title: String,
    icon_tag: Option<String>,
    badge: Option<String>,
    body: WidgetNode,
    footer: Option<WidgetNode>,
    width: Option<f32>,
    background: Option<Color>,
    border_color: Option<Color>,
    accent: Option<Color>,
    semantic_key: Option<SemanticKey>,
}

impl MicroWidgetCard {
    pub fn new(title: impl Into<String>, body: WidgetNode) -> Self {
        Self {
            title: title.into(),
            icon_tag: None,
            badge: None,
            body,
            footer: None,
            width: None,
            background: None,
            border_color: None,
            accent: None,
            semantic_key: None,
        }
    }

    pub fn icon_tag(mut self, tag: impl Into<String>) -> Self {
        self.icon_tag = Some(tag.into());
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn footer(mut self, footer: WidgetNode) -> Self {
        self.footer = Some(footer);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(positive(width, 168.0));
        self
    }

    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn border_color(mut self, color: Color) -> Self {
        self.border_color = Some(color);
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    pub fn into_node(self) -> WidgetNode {
        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.accent_primary);
        let mut head = Vec::new();
        if let Some(tag) = self.icon_tag {
            head.push(
                WidgetNode::container(vec![text_node(tag, 10.0, FontWeight::Bold, accent)])
                    .with_style(Style {
                        layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                        min_width: Some(20.0),
                        height: Some(20.0),
                        padding: Some(pad_xy(5.0, 0.0)),
                        background_color: Some(with_alpha(accent, 30)),
                        corner_radius: Some(Radius::PILL),
                        flex_shrink: Some(0.0),
                        ..Style::empty()
                    }),
            );
        }
        head.push(text_node(
            self.title.clone(),
            12.0,
            FontWeight::SemiBold,
            t.text_muted,
        ));
        if let Some(badge) = self.badge {
            head.push(
                WidgetNode::container(vec![text_node(badge, 10.0, FontWeight::SemiBold, accent)])
                    .with_style(Style {
                        padding: Some(pad_xy(6.0, 2.0)),
                        background_color: Some(with_alpha(accent, 24)),
                        corner_radius: Some(Radius::PILL),
                        ..Style::empty()
                    }),
            );
        }
        let mut children = vec![
            WidgetNode::container(head).with_style(Style {
                layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, 6.0),
                ..Style::empty()
            }),
            self.body,
        ];
        if let Some(footer) = self.footer {
            children.push(footer);
        }
        let border = match self.border_color {
            Some(c) => solid_border(1.0, c),
            None => hairline_border(t, 88),
        };
        let node = WidgetNode::container(children).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, Spacing::SM),
            width: self.width,
            padding: Some(pad_all(Spacing::SM + 2.0)),
            background_color: Some(self.background.unwrap_or(t.surface_panel)),
            border: Some(border),
            corner_radius: Some(Radius::LG),
            box_shadow: Some(soft_shadow(4.0, 14.0, 22)),
            ..Style::empty()
        });
        match self.semantic_key {
            Some(key) => node
                .semantics(WidgetSemantics::new(key, SemanticRole::Region).with_label(self.title)),
            None => node,
        }
    }
}

impl From<MicroWidgetCard> for WidgetNode {
    fn from(card: MicroWidgetCard) -> Self {
        card.into_node()
    }
}
