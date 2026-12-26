//! [`MiniBarChart`]: compact card-sized column chart with one highlighted bar.

use std::sync::Arc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::semantic::{
    SemanticKey, SemanticRole, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{Color, FlexAlign, FlexDirection, FontWeight, Style};
use ironside_widget::current_theme_tokens;

use super::paint::{flex, label, placed};
use crate::vector::line;

const Y_GUTTER: f32 = 30.0;
const X_GUTTER: f32 = 16.0;
const LABEL_SIZE: f32 = 9.0;

/// Resolved colours used to paint a [`MiniBarChart`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarColors {
    pub bar: Color,
    pub highlight: Color,
    pub grid: Color,
}

/// Small column chart for cards: muted bars, one highlighted, optional axis labels.
#[derive(Debug, Clone)]
pub struct MiniBarChart {
    data: Vec<(String, f64)>,
    highlight: Option<usize>,
    width: f32,
    height: f32,
    bar: Option<Color>,
    highlight_color: Option<Color>,
    show_axis: bool,
    semantic_key: Option<SemanticKey>,
}

impl MiniBarChart {
    /// Chart of `(x label, value)` pairs; negative / non-finite values draw as zero.
    pub fn new(data: Vec<(String, f64)>) -> Self {
        Self {
            data,
            highlight: None,
            width: 200.0,
            height: 110.0,
            bar: None,
            highlight_color: None,
            show_axis: true,
            semantic_key: None,
        }
    }

    /// Index of the emphasised bar.
    pub fn highlight(mut self, index: usize) -> Self {
        self.highlight = Some(index);
        self
    }

    /// Overall size including axis gutters.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        if width.is_finite() && height.is_finite() {
            self.width = width.max(40.0);
            self.height = height.max(32.0);
        }
        self
    }

    pub fn bar_color(mut self, color: Color) -> Self {
        self.bar = Some(color);
        self
    }

    pub fn highlight_color(mut self, color: Color) -> Self {
        self.highlight_color = Some(color);
        self
    }

    /// Shows x labels below and y ticks / grid lines on the left (default `true`).
    pub fn show_axis(mut self, show: bool) -> Self {
        self.show_axis = show;
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Plot area `[x, y, width, height]` inside the chart (excludes axis gutters).
    pub fn plot_rect(&self) -> [f32; 4] {
        if self.show_axis {
            [
                Y_GUTTER,
                LABEL_SIZE * 0.5,
                (self.width - Y_GUTTER).max(1.0),
                (self.height - X_GUTTER - LABEL_SIZE * 0.5).max(1.0),
            ]
        } else {
            [0.0, 0.0, self.width, self.height]
        }
    }

    /// Sanitised values (negative / NaN / infinite → 0).
    pub fn values(&self) -> Vec<f64> {
        self.data
            .iter()
            .map(|(_, v)| if v.is_finite() { v.max(0.0) } else { 0.0 })
            .collect()
    }

    /// Largest sanitised value (0 when empty).
    pub fn max_value(&self) -> f64 {
        self.values().into_iter().fold(0.0, f64::max)
    }

    fn slot(&self) -> f32 {
        self.plot_rect()[2] / self.data.len().max(1) as f32
    }

    /// Backend-agnostic geometry: optional grid lines, then one rect per bar.
    pub fn build_vector_data(&self, colors: BarColors) -> VectorGraphicData {
        let [px, py, pw, ph] = self.plot_rect();
        let max = self.max_value();
        let slot = self.slot();
        let bar_w = (slot * 0.62).max(1.0);
        let mut prims = Vec::new();
        if self.show_axis {
            for k in 0..3 {
                let y = py + ph * k as f32 / 2.0;
                prims.push(line([px, y], [px + pw, y], colors.grid, 0.5, "grid"));
            }
        }
        for (i, v) in self.values().into_iter().enumerate() {
            let h = if max > 0.0 {
                (v / max) as f32 * ph
            } else {
                0.0
            };
            let fill = if self.highlight == Some(i) {
                colors.highlight
            } else {
                colors.bar
            };
            let radius = (bar_w * 0.2).min(3.0).min(h * 0.5);
            prims.push(VectorPrimitive::Rect {
                x: px + slot * i as f32 + (slot - bar_w) * 0.5,
                y: py + ph - h,
                width: bar_w,
                height: h,
                rx: Some(radius),
                ry: Some(radius),
                fill: Some(VectorColor::fixed(fill)),
                stroke: None,
                stroke_width: None,
                stroke_linecap: None,
                stroke_linejoin: None,
                label: Some("bar".into()),
            });
        }
        VectorGraphicData {
            title: "Bar chart".into(),
            description: Some(self.summary()),
            view_box: [0.0, 0.0, self.width, self.height],
            primitives: prims,
        }
    }

    fn summary(&self) -> String {
        self.data
            .iter()
            .map(|(l, v)| format!("{l}: {}", tick_text(*v)))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn axis_labels(&self, text: Color) -> Vec<WidgetNode> {
        let [px, py, _, ph] = self.plot_rect();
        let slot = self.slot();
        let mut nodes: Vec<WidgetNode> = self
            .data
            .iter()
            .enumerate()
            .map(|(i, (l, _))| {
                WidgetNode::container(vec![label(l, LABEL_SIZE, FontWeight::Medium, text)])
                    .with_style(Style {
                        layout: flex(FlexDirection::Row, FlexAlign::Center, 0.0),
                        ..placed(px + slot * i as f32, py + ph + 3.0, slot, X_GUTTER - 3.0)
                    })
            })
            .collect();
        let max = self.max_value();
        for k in 0..3 {
            let value = max * f64::from(2 - k) / 2.0;
            let y = py + ph * k as f32 / 2.0 - LABEL_SIZE * 0.5;
            let tick = label(&tick_text(value), LABEL_SIZE, FontWeight::Normal, text);
            nodes.push(WidgetNode::container(vec![tick]).with_style(Style {
                layout: flex(FlexDirection::Row, FlexAlign::End, 0.0),
                ..placed(0.0, y, Y_GUTTER - 4.0, LABEL_SIZE + 2.0)
            }));
        }
        nodes
    }
}

/// Compact tick text: `1.2k`, `850`, `0`.
fn tick_text(v: f64) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    if v.abs() >= 1000.0 {
        format!("{:.1}k", v / 1000.0)
    } else if v.fract().abs() < 1e-9 || v.abs() >= 10.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

impl Component for MiniBarChart {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let tokens = current_theme_tokens();
        let colors = BarColors {
            bar: self.bar.unwrap_or(tokens.surface_control),
            highlight: self.highlight_color.unwrap_or(tokens.accent_primary),
            grid: tokens.border_normal,
        };
        let vg = self.build_vector_data(colors);
        let summary = vg.description.clone().unwrap_or_default();
        let mut children = vec![WidgetNode::vector_graphic(Arc::new(vg)).with_style(placed(
            0.0,
            0.0,
            self.width,
            self.height,
        ))];
        if self.show_axis {
            children.extend(self.axis_labels(tokens.text_muted));
        }
        let mut node = WidgetNode::container(children).with_style(Style {
            width: Some(self.width),
            height: Some(self.height),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Figure)
                    .with_label("Bar chart")
                    .with_value(summary),
            );
        }
        node
    }
}
