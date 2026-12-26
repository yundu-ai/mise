//! Seven circular gauge variants rendered purely from Ironside vector primitives.

mod primitives;
mod variants;

use std::sync::Arc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::semantic::{SemanticKey, SemanticRole, VectorGraphicData};
use ironside_core::style::{
    Color, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, Position, StackLayout,
    Style,
};
use ironside_widget::ThemeTokens;

use crate::theme::{active_tokens, mix_color, with_alpha};

use primitives::{clamp_unit, sanitize_deg};

/// Visual geometry preset for [`CircularGauge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GaugeVariant {
    /// 270° open arc shaded smoothly from `accent` to `secondary_accent`.
    #[default]
    GradientArc,
    /// Discrete dot ring ideal for countdown timers.
    DotRingTimer,
    /// 240° open progress arc with inner ticks and end-cap knob.
    OpenArcProgress,
    /// Concentric orbital radar with sweeping sector and orbiting markers.
    OrbitalRadar,
    /// Minimal analog clock dial with hour, minute, and second hands.
    AnalogClock,
    /// Rotating compass ring with degree ticks and north/south pointer.
    CompassRing,
    /// Equal-span segmented ring with gaps and gradient activation.
    SegmentedRing,
}

/// Multi-variant circular gauge displaying a central metric and bottom label.
#[derive(Debug, Clone)]
pub struct CircularGauge {
    variant: GaugeVariant,
    value: f32,
    size: f32,
    display_value: Option<String>,
    label: Option<String>,
    accent: Option<Color>,
    secondary_accent: Option<Color>,
    segments: usize,
    hand_angles: (f32, f32, f32),
    heading_deg: f32,
    semantic_key: Option<SemanticKey>,
}

impl CircularGauge {
    pub fn new(value: f32) -> Self {
        Self {
            variant: GaugeVariant::GradientArc,
            value: clamp_unit(value),
            size: 160.0,
            display_value: None,
            label: None,
            accent: None,
            secondary_accent: None,
            segments: 12,
            hand_angles: (300.0, 60.0, 180.0),
            heading_deg: 0.0,
            semantic_key: None,
        }
    }

    pub fn variant(mut self, variant: GaugeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = clamp_unit(value);
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        if size.is_finite() {
            self.size = size.max(48.0);
        }
        self
    }

    pub fn display_value(mut self, text: impl Into<String>) -> Self {
        self.display_value = Some(text.into());
        self
    }

    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.label = Some(text.into());
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn secondary_accent(mut self, color: Color) -> Self {
        self.secondary_accent = Some(color);
        self
    }

    pub fn segments(mut self, segments: usize) -> Self {
        self.segments = segments.max(2);
        self
    }

    /// Sets clock hand angles in degrees (`0°` = 12 o'clock, clockwise positive).
    pub fn hand_angles(mut self, hour: f32, minute: f32, second: f32) -> Self {
        self.hand_angles = (
            sanitize_deg(hour),
            sanitize_deg(minute),
            sanitize_deg(second),
        );
        self
    }

    /// Sets compass heading angle in degrees (`0°` = North, clockwise positive).
    pub fn heading_deg(mut self, heading_deg: f32) -> Self {
        self.heading_deg = sanitize_deg(heading_deg);
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Produces backend-agnostic vector primitives for the active [`GaugeVariant`].
    pub fn build_vector_data(&self, tokens: ThemeTokens) -> VectorGraphicData {
        let c = self.size * 0.5;
        let accent = self.accent.unwrap_or(tokens.accent_primary);
        let secondary = self
            .secondary_accent
            .unwrap_or_else(|| mix_color(accent, tokens.status_success, 0.55));
        let track = with_alpha(tokens.border_normal, 85);

        let primitives = match self.variant {
            GaugeVariant::GradientArc => self.build_gradient_arc(c, accent, secondary, track),
            GaugeVariant::DotRingTimer => self.build_dot_ring(c, accent, secondary, track),
            GaugeVariant::OpenArcProgress => {
                self.build_open_arc(c, accent, secondary, track, tokens)
            }
            GaugeVariant::OrbitalRadar => self.build_orbital_radar(c, accent, secondary, track),
            GaugeVariant::AnalogClock => self.build_analog_clock(c, accent, secondary, tokens),
            GaugeVariant::CompassRing => self.build_compass_ring(c, accent, secondary, tokens),
            GaugeVariant::SegmentedRing => self.build_segmented_ring(c, accent, secondary, track),
        };

        let val_text = self.effective_value_text();
        VectorGraphicData {
            title: self.label.clone().unwrap_or_else(|| "Gauge".to_string()),
            description: Some(format!("{val_text} ({:.0}%)", self.value * 100.0)),
            view_box: [0.0, 0.0, self.size, self.size],
            primitives,
        }
    }

    fn effective_value_text(&self) -> String {
        self.display_value
            .clone()
            .unwrap_or_else(|| format!("{:.0}%", self.value * 100.0))
    }
}

impl Component for CircularGauge {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let tokens = active_tokens();
        let vg = self.build_vector_data(tokens);
        let val_text = self.effective_value_text();
        let summary = vg.description.clone().unwrap_or_else(|| val_text.clone());

        let mut text_nodes = vec![WidgetNode::text(val_text).with_style(Style {
            font_size: Some((self.size * 0.2).max(14.0)),
            font_weight: Some(FontWeight::Bold),
            color: Some(tokens.text_title),
            ..Style::empty()
        })];
        if let Some(label) = &self.label {
            text_nodes.push(WidgetNode::text(label.clone()).with_style(Style {
                font_size: Some((self.size * 0.095).max(10.0)),
                font_weight: Some(FontWeight::Medium),
                color: Some(tokens.text_muted),
                ..Style::empty()
            }));
        }
        let center = WidgetNode::container(text_nodes).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 2.0,
            })),
            position: Some(Position::Absolute),
            width: Some(self.size),
            height: Some(self.size),
            ..Style::empty()
        });
        let art = WidgetNode::vector_graphic(Arc::new(vg)).with_style(Style {
            width: Some(self.size),
            height: Some(self.size),
            ..Style::empty()
        });
        let mut root = WidgetNode::container(vec![art, center]).with_style(Style {
            layout: Some(LayoutMode::Stack(StackLayout::default())),
            width: Some(self.size),
            height: Some(self.size),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            let label = self.label.clone().unwrap_or_else(|| "Gauge".to_string());
            root = root.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Meter)
                    .with_label(label)
                    .with_value(summary),
            );
        }
        root
    }
}
