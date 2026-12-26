//! [`DotMeter`]: a row of filled / accented / hollow dots with an optional legend.

use std::sync::Arc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::semantic::{
    SemanticKey, SemanticRole, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{Color, FlexAlign, FlexDirection, FontWeight, Style};
use ironside_widget::current_theme_tokens;

use super::paint::{flex, label};
use crate::vector::dot;

/// Visual state of one dot in a [`DotMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DotState {
    /// Solid dot in the filled colour.
    Filled,
    /// Solid dot in the accent colour.
    Accent,
    /// Hollow ring in the empty colour.
    #[default]
    Empty,
}

/// Resolved colours used to paint a [`DotMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DotColors {
    pub filled: Color,
    pub accent: Color,
    pub empty: Color,
}

impl DotColors {
    fn of(&self, state: DotState) -> Color {
        match state {
            DotState::Filled => self.filled,
            DotState::Accent => self.accent,
            DotState::Empty => self.empty,
        }
    }
}

/// Horizontal dot meter (e.g. "6 of 10 paid, 1 pending").
#[derive(Debug, Clone)]
pub struct DotMeter {
    dots: Vec<DotState>,
    dot_size: f32,
    gap: f32,
    filled: Option<Color>,
    accent: Option<Color>,
    empty: Option<Color>,
    legend: Vec<(String, DotState)>,
    semantic_key: Option<SemanticKey>,
}

impl DotMeter {
    /// Meter showing one dot per state, left to right.
    pub fn new(dots: Vec<DotState>) -> Self {
        Self {
            dots,
            dot_size: 14.0,
            gap: 6.0,
            filled: None,
            accent: None,
            empty: None,
            legend: Vec::new(),
            semantic_key: None,
        }
    }

    /// Dot diameter in points.
    pub fn dot_size(mut self, size: f32) -> Self {
        if size.is_finite() && size > 0.0 {
            self.dot_size = size;
        }
        self
    }

    /// Horizontal spacing between dots.
    pub fn gap(mut self, gap: f32) -> Self {
        if gap.is_finite() {
            self.gap = gap.max(0.0);
        }
        self
    }

    pub fn filled_color(mut self, color: Color) -> Self {
        self.filled = Some(color);
        self
    }

    pub fn accent_color(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn empty_color(mut self, color: Color) -> Self {
        self.empty = Some(color);
        self
    }

    /// Legend entries shown as a row of small swatch + caption pairs below the dots.
    pub fn legend(mut self, entries: Vec<(String, DotState)>) -> Self {
        self.legend = entries;
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Total width of the dot row.
    pub fn row_width(&self) -> f32 {
        let n = self.dots.len() as f32;
        (n * self.dot_size + (n - 1.0).max(0.0) * self.gap).max(0.0)
    }

    /// Backend-agnostic geometry: one primitive per dot.
    pub fn build_vector_data(&self, colors: DotColors) -> VectorGraphicData {
        let r = self.dot_size * 0.5;
        let prims = self
            .dots
            .iter()
            .enumerate()
            .map(|(i, state)| {
                let cx = r + i as f32 * (self.dot_size + self.gap);
                state_dot(cx, r, r, *state, colors)
            })
            .collect();
        VectorGraphicData {
            title: "Dot meter".into(),
            description: Some(self.summary()),
            view_box: [0.0, 0.0, self.row_width().max(1.0), self.dot_size],
            primitives: prims,
        }
    }

    fn summary(&self) -> String {
        let count = |s: DotState| self.dots.iter().filter(|d| **d == s).count();
        format!(
            "{} filled, {} accent, {} empty of {}",
            count(DotState::Filled),
            count(DotState::Accent),
            count(DotState::Empty),
            self.dots.len()
        )
    }

    fn colors(&self) -> DotColors {
        let tokens = current_theme_tokens();
        DotColors {
            filled: self.filled.unwrap_or(tokens.text_primary),
            accent: self.accent.unwrap_or(tokens.accent_primary),
            empty: self.empty.unwrap_or(tokens.border_normal),
        }
    }

    fn legend_row(&self, colors: DotColors, text: Color) -> WidgetNode {
        let swatch = 8.0;
        let entries = self
            .legend
            .iter()
            .map(|(caption, state)| {
                let r = swatch * 0.5;
                let vg = VectorGraphicData {
                    title: caption.clone(),
                    description: None,
                    view_box: [0.0, 0.0, swatch, swatch],
                    primitives: vec![state_dot(r, r, r, *state, colors)],
                };
                let icon = WidgetNode::vector_graphic(Arc::new(vg)).with_style(Style {
                    width: Some(swatch),
                    height: Some(swatch),
                    ..Style::empty()
                });
                WidgetNode::container(vec![icon, label(caption, 11.0, FontWeight::Medium, text)])
                    .with_style(Style {
                        layout: flex(FlexDirection::Row, FlexAlign::Start, 4.0),
                        ..Style::empty()
                    })
            })
            .collect();
        WidgetNode::container(entries).with_style(Style {
            layout: flex(FlexDirection::Row, FlexAlign::Start, 12.0),
            ..Style::empty()
        })
    }
}

fn state_dot(cx: f32, cy: f32, r: f32, state: DotState, colors: DotColors) -> VectorPrimitive {
    let color = colors.of(state);
    if state != DotState::Empty {
        return dot(cx, cy, r, color, "dot");
    }
    let stroke = (r * 0.25).clamp(1.0, 2.0);
    VectorPrimitive::Circle {
        cx,
        cy,
        r: (r - stroke * 0.5).max(0.5),
        fill: None,
        stroke: Some(VectorColor::fixed(color)),
        stroke_width: Some(stroke),
        stroke_linecap: None,
        stroke_linejoin: None,
        label: Some("dot-empty".into()),
    }
}

impl Component for DotMeter {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let colors = self.colors();
        let vg = self.build_vector_data(colors);
        let summary = vg.description.clone().unwrap_or_default();
        let row = WidgetNode::vector_graphic(Arc::new(vg)).with_style(Style {
            width: Some(self.row_width()),
            height: Some(self.dot_size),
            ..Style::empty()
        });
        let mut children = vec![row];
        if !self.legend.is_empty() {
            children.push(self.legend_row(colors, current_theme_tokens().text_muted));
        }
        let mut node = WidgetNode::container(children).with_style(Style {
            layout: Some(ironside_core::style::LayoutMode::Flex(
                ironside_core::style::FlexLayout {
                    direction: FlexDirection::Column,
                    main_align: FlexAlign::Start,
                    cross_align: FlexAlign::Start,
                    gap: 8.0,
                },
            )),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Meter)
                    .with_label("Dot meter")
                    .with_value(summary),
            );
        }
        node
    }
}
