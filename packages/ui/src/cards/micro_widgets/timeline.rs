//! [`TimelineStripWidget`]: horizontal time-span strip schedule with live time marker.

use std::sync::Arc;

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::semantic::{SemanticKey, VectorGraphicData};
use ironside_core::style::{Color, FlexAlign, FontWeight, Style};

use crate::theme::{Spacing, active_tokens};

use super::MicroWidgetCard;
use crate::cards::{column, positive, rect_prim, row, stroke_path, text_node, unit};

/// Time-span block inside [`TimelineStripWidget`].
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineBlock {
    pub start_frac: f32,
    pub end_frac: f32,
    pub label: String,
    pub color: Option<Color>,
}

impl TimelineBlock {
    pub fn new(start_frac: f32, end_frac: f32, label: impl Into<String>) -> Self {
        Self {
            start_frac: unit(start_frac),
            end_frac: unit(end_frac),
            label: label.into(),
            color: None,
        }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Horizontal time-span strip schedule with a live current-time marker.
pub struct TimelineStripWidget {
    title: String,
    blocks: Vec<TimelineBlock>,
    now_frac: f32,
    start_label: String,
    end_label: String,
    accent: Option<Color>,
    width: Option<f32>,
    semantic_key: Option<SemanticKey>,
}

impl TimelineStripWidget {
    pub fn new(title: impl Into<String>, blocks: Vec<TimelineBlock>, now_frac: f32) -> Self {
        Self {
            title: title.into(),
            blocks,
            now_frac: unit(now_frac),
            start_label: "09:00".into(),
            end_label: "21:00".into(),
            accent: None,
            width: None,
            semantic_key: None,
        }
    }

    pub fn range_labels(mut self, start: impl Into<String>, end: impl Into<String>) -> Self {
        self.start_label = start.into();
        self.end_label = end.into();
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(positive(width, 240.0));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Builds the vector timeline track with scheduled blocks and the live `now_frac` marker.
    pub fn build_strip_vector(
        &self,
        w: f32,
        track: Color,
        accent: Color,
        marker: Color,
    ) -> VectorGraphicData {
        let w = positive(w, 220.0);
        let h = 28.0;
        let mut prims = vec![rect_prim(
            0.0,
            7.0,
            w,
            14.0,
            7.0,
            Some(track),
            None,
            "track",
        )];
        for b in &self.blocks {
            let s = unit(b.start_frac).min(unit(b.end_frac));
            let e = unit(b.start_frac).max(unit(b.end_frac));
            let bw = ((e - s) * w).max(4.0);
            prims.push(rect_prim(
                s * w,
                7.0,
                bw,
                14.0,
                5.0,
                Some(b.color.unwrap_or(accent)),
                None,
                &b.label,
            ));
        }
        let nx = unit(self.now_frac) * w;
        prims.push(stroke_path(
            format!("M {nx:.1} 2.0 L {nx:.1} 26.0"),
            marker,
            2.5,
            "now-marker",
        ));
        VectorGraphicData {
            title: "Timeline Strip".into(),
            description: Some(format!("{} blocks", self.blocks.len())),
            view_box: [0.0, 0.0, w, h],
            primitives: prims,
        }
    }
}

impl Component for TimelineStripWidget {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.accent_primary);
        let vg = self.build_strip_vector(
            self.width.unwrap_or(240.0) - Spacing::MD * 2.0,
            t.surface_control,
            accent,
            t.status_danger,
        );
        let body = WidgetNode::container(vec![
            WidgetNode::vector_graphic(Arc::new(vg)).with_style(Style {
                width_percent: Some(100.0),
                height: Some(28.0),
                ..Style::empty()
            }),
            WidgetNode::container(vec![
                text_node(
                    self.start_label.clone(),
                    10.0,
                    FontWeight::Medium,
                    t.text_muted,
                ),
                text_node(
                    self.end_label.clone(),
                    10.0,
                    FontWeight::Medium,
                    t.text_muted,
                ),
            ])
            .with_style(Style {
                layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, 0.0),
                ..Style::empty()
            }),
        ])
        .with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, 6.0),
            ..Style::empty()
        });
        let mut card = MicroWidgetCard::new(self.title.clone(), body)
            .icon_tag("◷")
            .accent(accent);
        if let Some(w) = self.width {
            card = card.width(w);
        }
        if let Some(k) = self.semantic_key.clone() {
            card = card.semantic_key(k);
        }
        card.into_node()
    }
}
