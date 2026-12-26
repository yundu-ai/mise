//! [`StickyNoteWidget`]: warm-tinted sticky note micro-widget with title, body, and timestamp.

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{Color, FontWeight, Style};

use crate::theme::mix_color;

use super::MicroWidgetCard;
use crate::cards::{positive, text_node};

/// Warm sticky-note micro-widget with title, body copy, and timestamp.
pub struct StickyNoteWidget {
    title: String,
    body: String,
    timestamp: String,
    tint: Color,
    width: Option<f32>,
    semantic_key: Option<SemanticKey>,
}

impl StickyNoteWidget {
    pub fn new(
        title: impl Into<String>,
        body: impl Into<String>,
        timestamp: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            timestamp: timestamp.into(),
            tint: Color::rgb(254, 240, 138),
            width: None,
            semantic_key: None,
        }
    }

    pub fn tint(mut self, color: Color) -> Self {
        self.tint = color;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(positive(width, 180.0));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }
}

impl Component for StickyNoteWidget {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let ink = Color::rgb(66, 32, 6);
        let muted = Color::rgba(66, 32, 6, 170);
        let body = WidgetNode::text(self.body.clone()).with_style(Style {
            font_size: Some(13.0),
            font_weight: Some(FontWeight::Normal),
            color: Some(ink),
            line_height: Some(1.4),
            ..Style::empty()
        });
        let footer = text_node(self.timestamp.clone(), 10.0, FontWeight::Medium, muted);
        let mut card = MicroWidgetCard::new(self.title.clone(), body)
            .icon_tag("✎")
            .background(self.tint)
            .border_color(mix_color(self.tint, Color::rgb(180, 120, 10), 0.25))
            .accent(Color::rgb(180, 83, 9))
            .footer(footer);
        if let Some(w) = self.width {
            card = card.width(w);
        }
        if let Some(k) = self.semantic_key.clone() {
            card = card.semantic_key(k);
        }
        card.into_node()
    }
}
