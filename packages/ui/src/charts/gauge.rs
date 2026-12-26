//! [`GaugeRing`]: compact circular watch-face style meter (open arc, full ring, or dotted).

use std::sync::Arc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::semantic::{SemanticKey, SemanticRole, VectorGraphicData};
use ironside_core::style::{
    Color, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, Position, StackLayout,
    Style,
};
use ironside_widget::current_theme_tokens;

use super::paint::sample;
use crate::vector::{arc_path, dot, line, polar, stroke_path, unit};

/// Track geometry of a [`GaugeRing`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GaugeStyle {
    /// 270° open arc with the gap at the bottom (speedometer).
    #[default]
    Arc,
    /// Full 360° ring starting at 12 o'clock.
    Ring,
    /// Full ring drawn as discrete dots (countdown / remaining).
    Dotted,
    /// Full dial of 60 short radial ticks (compass / stopwatch); every 5th is longer.
    Ticks,
}

/// Compact circular gauge with a centred value and optional caption.
#[derive(Debug, Clone)]
pub struct GaugeRing {
    fraction: f32,
    value_text: String,
    caption: Option<String>,
    style: GaugeStyle,
    size: f32,
    stroke_width: f32,
    fill: Option<Color>,
    gradient: Vec<Color>,
    track: Option<Color>,
    show_knob: bool,
    semantic_key: Option<SemanticKey>,
}

impl GaugeRing {
    /// Gauge filled to `fraction` (`0.0..=1.0`) showing `value_text` in its centre.
    pub fn new(fraction: f32, value_text: impl Into<String>) -> Self {
        Self {
            fraction: unit(fraction),
            value_text: value_text.into(),
            caption: None,
            style: GaugeStyle::Arc,
            size: 72.0,
            stroke_width: 6.0,
            fill: None,
            gradient: Vec::new(),
            track: None,
            show_knob: true,
            semantic_key: None,
        }
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn style(mut self, style: GaugeStyle) -> Self {
        self.style = style;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(24.0);
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.stroke_width = width;
        }
        self
    }

    pub fn fill_color(mut self, color: Color) -> Self {
        self.fill = Some(color);
        self
    }

    /// Multi-stop gradient along the track (e.g. AQI green → red); overrides the fill colour.
    /// Needs at least two stops; the arc is approximated by many short coloured segments.
    pub fn gradient(mut self, stops: Vec<Color>) -> Self {
        self.gradient = stops;
        self
    }

    pub fn track_color(mut self, color: Color) -> Self {
        self.track = Some(color);
        self
    }

    /// Shows a round knob at the end of the filled arc (default `true`).
    pub fn knob(mut self, show: bool) -> Self {
        self.show_knob = show;
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Start and sweep (radians, clockwise from 12 o'clock) of the full track.
    pub fn track_span(&self) -> (f32, f32) {
        use std::f32::consts::{PI, TAU};
        match self.style {
            GaugeStyle::Arc => (-0.75 * PI, 1.5 * PI),
            GaugeStyle::Ring | GaugeStyle::Dotted | GaugeStyle::Ticks => (0.0, TAU),
        }
    }

    /// Fill colour at track position `t` (`0..=1`): gradient sample or the flat fill.
    pub fn fill_at(&self, t: f32, fill: Color) -> Color {
        if self.gradient.len() >= 2 {
            sample(&self.gradient, t, fill)
        } else {
            fill
        }
    }

    /// Backend-agnostic vector geometry for the ring.
    pub fn build_vector_data(&self, fill: Color, track: Color) -> VectorGraphicData {
        let half = self.size * 0.5;
        let r = half - self.stroke_width * 0.5 - 1.0;
        let (start, sweep) = self.track_span();
        let end = start + sweep * self.fraction;
        let mut prims = Vec::new();
        match self.style {
            GaugeStyle::Dotted => {
                let count = 40_u32;
                let dot_r = (self.stroke_width * 0.3).max(1.0);
                for i in 0..count {
                    let t = i as f32 / count as f32;
                    let [x, y] = polar(half, half, r, start + sweep * t);
                    let color = if t < self.fraction {
                        self.fill_at(t, fill)
                    } else {
                        track
                    };
                    prims.push(dot(x, y, dot_r, color, "tick"));
                }
            }
            GaugeStyle::Ticks => {
                let count = 60_u32;
                let width = (self.stroke_width * 0.3).max(1.0);
                for i in 0..count {
                    let t = i as f32 / count as f32;
                    let len = if i % 5 == 0 { 2.0 } else { 1.2 } * self.stroke_width;
                    let angle = start + sweep * t;
                    let outer = polar(half, half, r + self.stroke_width * 0.5, angle);
                    let inner = polar(half, half, r + self.stroke_width * 0.5 - len, angle);
                    let color = if t < self.fraction {
                        self.fill_at(t, fill)
                    } else {
                        track
                    };
                    prims.push(line(inner, outer, color, width, "tick"));
                }
            }
            GaugeStyle::Arc | GaugeStyle::Ring => {
                let track_end = start + sweep - 1e-3;
                prims.push(stroke_path(
                    arc_path(half, half, r, start, track_end),
                    track,
                    self.stroke_width,
                    "track",
                ));
                if self.fraction > 0.0 && self.gradient.len() >= 2 {
                    let fill_end = if self.fraction >= 1.0 { track_end } else { end };
                    let segments = ((48.0 * self.fraction).ceil() as u32).max(1);
                    let step = (fill_end - start) / segments as f32;
                    for k in 0..segments {
                        let a = start + step * k as f32;
                        let t = (a + step * 0.5 - start) / sweep;
                        prims.push(stroke_path(
                            arc_path(half, half, r, a, a + step),
                            self.fill_at(t, fill),
                            self.stroke_width,
                            "fill",
                        ));
                    }
                } else if self.fraction > 0.0 {
                    let fill_end = if self.fraction >= 1.0 { track_end } else { end };
                    prims.push(stroke_path(
                        arc_path(half, half, r, start, fill_end),
                        fill,
                        self.stroke_width,
                        "fill",
                    ));
                }
            }
        }
        let ring_like = matches!(self.style, GaugeStyle::Arc | GaugeStyle::Ring);
        if self.show_knob && ring_like && self.fraction > 0.0 {
            let [x, y] = polar(half, half, r, end);
            let knob = self.fill_at(self.fraction, fill);
            prims.push(dot(x, y, self.stroke_width * 0.75, knob, "knob"));
            prims.push(dot(
                x,
                y,
                self.stroke_width * 0.35,
                Color::white(),
                "knob-core",
            ));
        }
        VectorGraphicData {
            title: self.caption.clone().unwrap_or_else(|| "Gauge".into()),
            description: Some(format!(
                "{} ({:.0}%)",
                self.value_text,
                self.fraction * 100.0
            )),
            view_box: [0.0, 0.0, self.size, self.size],
            primitives: prims,
        }
    }
}

impl Component for GaugeRing {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let tokens = current_theme_tokens();
        let fill = self.fill.unwrap_or(tokens.accent_primary);
        let track = self.track.unwrap_or(tokens.surface_control);
        let vg = self.build_vector_data(fill, track);
        let summary = vg.description.clone().unwrap_or_default();

        let mut labels = vec![WidgetNode::text(self.value_text.clone()).with_style(Style {
            font_size: Some(self.size * 0.21),
            font_weight: Some(FontWeight::SemiBold),
            color: Some(tokens.text_primary),
            ..Style::empty()
        })];
        if let Some(caption) = &self.caption {
            labels.push(WidgetNode::text(caption.clone()).with_style(Style {
                font_size: Some((self.size * 0.14).max(9.0)),
                font_weight: Some(FontWeight::SemiBold),
                color: Some(tokens.text_muted),
                ..Style::empty()
            }));
        }
        let center = WidgetNode::container(labels).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 0.0,
            })),
            width: Some(self.size),
            height: Some(self.size),
            ..Style::empty()
        });
        let ring = WidgetNode::vector_graphic(Arc::new(vg)).with_style(Style {
            width: Some(self.size),
            height: Some(self.size),
            ..Style::empty()
        });
        let mut node = WidgetNode::container(vec![ring, center]).with_style(Style {
            layout: Some(LayoutMode::Stack(StackLayout::default())),
            position: Some(Position::Relative),
            width: Some(self.size),
            height: Some(self.size),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            let label = self.caption.clone().unwrap_or_else(|| "Gauge".into());
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Meter)
                    .with_label(label)
                    .with_value(summary),
            );
        }
        node
    }
}
