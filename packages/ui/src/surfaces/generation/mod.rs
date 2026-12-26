//! [`GenerationCard`]: AI generation placeholder with drifting aurora, progress ring and a
//! hover-revealed action rail.

mod aurora;
mod rail;

#[cfg(test)]
mod tests;

use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::geometry::Transform;
use ironside_core::semantic::{
    SemanticKey, SemanticRole, SemanticState, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{
    Color, FlexAlign, FontWeight, LayoutMode, Overflow, Position, StackLayout, Style,
};

pub use aurora::{AURORA_PALETTE, aurora_stops, aurora_vector, star_field, wrap_phase};

use crate::surfaces::flex::{column, positive};
use crate::vector::{arc_path, stroke_path, unit};
use rail::ActionRail;

/// Lifecycle of a [`GenerationCard`].
#[derive(Debug, Clone, PartialEq)]
pub enum GenerationPhase {
    /// Work in progress: aurora + ring showing `progress` (`0.0..=1.0`) and a status line.
    Pending { progress: f32, status: String },
    /// Result fading in: content opacity follows `progress` while the aurora decays.
    Revealing { progress: f32 },
    /// Result fully shown.
    Done,
}

impl GenerationPhase {
    /// Sanitised progress of this phase (`Done` is `1.0`).
    pub fn progress(&self) -> f32 {
        match self {
            Self::Pending { progress, .. } | Self::Revealing { progress } => unit(*progress),
            Self::Done => 1.0,
        }
    }

    /// Opacity of the aurora layer: swells mid-generation, decays while revealing.
    pub fn aurora_opacity(&self) -> f32 {
        match self {
            Self::Pending { .. } => 0.35 + 0.65 * (PI * self.progress()).sin(),
            Self::Revealing { .. } => 1.0 - self.progress(),
            Self::Done => 0.0,
        }
    }

    /// Opacity of the result content.
    pub fn content_opacity(&self) -> f32 {
        match self {
            Self::Pending { .. } => 0.0,
            Self::Revealing { .. } | Self::Done => self.progress(),
        }
    }
}

/// Round action button shown on the card's hover rail.
#[derive(Clone)]
pub struct CardAction {
    /// Short glyph / icon text drawn inside the button.
    pub glyph: String,
    /// Accessible label.
    pub label: String,
    /// Activation callback.
    pub on_tap: Rc<dyn Fn()>,
}

impl CardAction {
    /// Creates an action with `glyph`, accessible `label` and `on_tap`.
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

/// Dark card showing generation progress over an animated aurora, then the generated content.
///
/// The card owns arbitrary content, so it is consumed into a [`WidgetNode`] via
/// [`GenerationCard::into_node`] (or `WidgetNode::from`) instead of implementing `Component`.
pub struct GenerationCard {
    phase: GenerationPhase,
    width: f32,
    height: f32,
    content: Option<WidgetNode>,
    aurora_phase: f32,
    actions: Vec<CardAction>,
    star_seed: u64,
    star_count: usize,
    background: Option<Color>,
    corner_radius: f32,
    semantic_key: Option<SemanticKey>,
}

impl GenerationCard {
    /// Card in `phase` with default 216×288 size.
    pub fn new(phase: GenerationPhase) -> Self {
        Self {
            phase,
            width: 216.0,
            height: 288.0,
            content: None,
            aurora_phase: 0.0,
            actions: Vec::new(),
            star_seed: 7,
            star_count: 48,
            background: None,
            corner_radius: 16.0,
            semantic_key: None,
        }
    }

    /// Fixed card size in points.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = positive(width, self.width);
        self.height = positive(height, self.height);
        self
    }

    /// Generated result (e.g. an image node), revealed in `Revealing` / `Done`.
    ///
    /// The content keeps its own style; give it the card size (or `width_percent`/`height_percent`
    /// of 100) so it fills the card.
    pub fn content(mut self, content: WidgetNode) -> Self {
        self.content = Some(content);
        self
    }

    /// Animation clock in `0.0..1.0` (wraps) driving aurora drift and star twinkle.
    pub fn aurora_phase(mut self, phase: f32) -> Self {
        self.aurora_phase = wrap_phase(phase);
        self
    }

    /// Actions shown on the right rail while hovered (tap toggles on touch).
    pub fn actions(mut self, actions: Vec<CardAction>) -> Self {
        self.actions = actions;
        self
    }

    /// Seed and count of the deterministic star field.
    pub fn stars(mut self, seed: u64, count: usize) -> Self {
        self.star_seed = seed;
        self.star_count = count;
        self
    }

    /// Card background (default near-black `#1C1C1E`).
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.corner_radius = positive(radius, self.corner_radius);
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Progress ring geometry (`size` px square) for the current phase.
    pub fn build_ring_data(&self, size: f32) -> VectorGraphicData {
        let fraction = (self.phase.progress() * 100.0).round() / 100.0;
        let stroke = 2.5;
        let half = size * 0.5;
        let r = half - stroke;
        let mut prims = vec![VectorPrimitive::Circle {
            cx: half,
            cy: half,
            r,
            fill: None,
            stroke: Some(VectorColor::fixed(Color::rgba(255, 255, 255, 56))),
            stroke_width: Some(stroke),
            stroke_linecap: None,
            stroke_linejoin: None,
            label: Some("track".into()),
        }];
        if fraction > 0.0 {
            let end = (std::f32::consts::TAU * fraction).min(std::f32::consts::TAU - 1e-3);
            prims.push(stroke_path(
                arc_path(half, half, r, 0.0, end),
                Color::white(),
                stroke,
                "fill",
            ));
        }
        VectorGraphicData {
            title: "Progress".into(),
            description: Some(format!("{:.0}%", fraction * 100.0)),
            view_box: [0.0, 0.0, size, size],
            primitives: prims,
        }
    }

    fn layer(&self, child: WidgetNode, opacity: f32) -> WidgetNode {
        WidgetNode::container(vec![child]).with_style(Style {
            width: Some(self.width),
            height: Some(self.height),
            opacity: Some(opacity),
            ..Style::empty()
        })
    }

    fn progress_badge(&self, status: &str) -> WidgetNode {
        let ring_size = 44.0;
        let label =
            WidgetNode::text(format!("{:.0}%", self.phase.progress() * 100.0)).with_style(Style {
                font_size: Some(12.0),
                font_weight: Some(FontWeight::SemiBold),
                color: Some(Color::white()),
                ..Style::empty()
            });
        let ring_label = WidgetNode::container(vec![label]).with_style(Style {
            layout: column(FlexAlign::Center, FlexAlign::Center, 0.0),
            width: Some(ring_size),
            height: Some(ring_size),
            ..Style::empty()
        });
        let ring = WidgetNode::container(vec![
            WidgetNode::vector_graphic(Arc::new(self.build_ring_data(ring_size))).with_style(
                Style {
                    width: Some(ring_size),
                    height: Some(ring_size),
                    ..Style::empty()
                },
            ),
            ring_label,
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Stack(StackLayout::default())),
            position: Some(Position::Relative),
            width: Some(ring_size),
            height: Some(ring_size),
            ..Style::empty()
        });
        let status = WidgetNode::text(status.to_owned()).with_style(Style {
            font_size: Some(12.0),
            color: Some(Color::rgba(255, 255, 255, 200)),
            ..Style::empty()
        });
        WidgetNode::container(vec![ring, status]).with_style(Style {
            layout: column(FlexAlign::Center, FlexAlign::Center, 10.0),
            width: Some(self.width),
            height: Some(self.height),
            ..Style::empty()
        })
    }

    /// Consumes the card into a widget tree.
    pub fn into_node(mut self) -> WidgetNode {
        let mut layers = Vec::new();
        let aurora_alpha = self.phase.aurora_opacity();
        if let Some(content) = self.content.take() {
            let opacity = self.phase.content_opacity();
            if opacity > 0.0 {
                layers.push(self.layer(content, opacity));
            }
        }
        if aurora_alpha > 0.0 {
            // Rasterize aurora vector at a fixed phase so `ironside-render-gpu` hits its vector
            // texture cache on every frame, and animate drift purely via GPU `Transform`.
            let vg = aurora_vector(
                0.0,
                self.width,
                self.height,
                1.0,
                self.star_seed,
                self.star_count,
            );
            let angle = TAU * self.aurora_phase;
            let scale = 1.2 + 0.04 * angle.sin();
            let dx = angle.sin() * (self.width * 0.06);
            let dy = angle.cos() * (self.height * 0.05);
            let node = WidgetNode::vector_graphic(Arc::new(vg)).with_style(Style {
                width: Some(self.width),
                height: Some(self.height),
                transform: Some(Transform {
                    a: scale,
                    b: 0.0,
                    c: 0.0,
                    d: scale,
                    e: dx,
                    f: dy,
                }),
                ..Style::empty()
            });
            layers.push(self.layer(node, aurora_alpha));
        }
        if let GenerationPhase::Pending { status, .. } = &self.phase {
            layers.push(self.progress_badge(status));
        }
        let done = self.phase == GenerationPhase::Done;
        if done && !self.actions.is_empty() {
            layers.push(WidgetNode::component(ActionRail {
                actions: std::mem::take(&mut self.actions).into(),
                width: self.width,
                height: self.height,
                semantic_key: self.semantic_key.clone(),
            }));
        }
        let mut node = WidgetNode::container(layers).with_style(Style {
            layout: Some(LayoutMode::Stack(StackLayout::default())),
            width: Some(self.width),
            height: Some(self.height),
            flex_shrink: Some(0.0),
            corner_radius: Some(self.corner_radius),
            overflow: Some(Overflow::Clip),
            background_color: Some(self.background.unwrap_or(Color::rgb(28, 28, 30))),
            ..Style::empty()
        });
        if let Some(key) = self.semantic_key {
            node = node.semantics(
                WidgetSemantics::new(key, SemanticRole::Progress)
                    .with_label("Generation")
                    .with_value(format!("{:.0}%", self.phase.progress() * 100.0))
                    .with_state(SemanticState {
                        busy: !done,
                        ..SemanticState::default()
                    }),
            );
        }
        node
    }
}

impl From<GenerationCard> for WidgetNode {
    fn from(card: GenerationCard) -> Self {
        card.into_node()
    }
}
