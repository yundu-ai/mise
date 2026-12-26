//! [`GenerationRevealCard`]: three-phase AI generation card with aurora processing ring,
//! revealed content frame with selection indicator, and deterministic particle dissolve effect.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::semantic::{
    SemanticKey, SemanticRole, SemanticState, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{
    Color, FlexAlign, FontWeight, LayoutMode, Overflow, Position, StackLayout, Style,
};

use crate::theme::{Radius, active_tokens, soft_shadow, solid_border, with_alpha};

use super::{arc_path, column, dot, positive, stroke_path, unit};

/// Signature aurora stops used for the processing background gradient bands.
pub const AURORA_STOPS: [Color; 5] = [
    Color::rgb(236, 72, 200),
    Color::rgb(139, 92, 246),
    Color::rgb(59, 130, 246),
    Color::rgb(45, 212, 191),
    Color::rgb(245, 180, 60),
];

/// Visual lifecycle state of a [`GenerationRevealCard`].
#[derive(Debug, Clone, PartialEq)]
pub enum RevealPhase {
    /// Processing state: drifting aurora background with centered progress ring & label.
    Processing { progress: f32, label: String },
    /// Fully revealed content slot with crisp edge selection indicator ring.
    Revealed,
    /// Dissolving state: deterministic hash-scattered particles expanding and fading outward.
    Dissolving { progress: f32 },
}

impl RevealPhase {
    /// Returns the sanitised progress in `0.0..=1.0`.
    pub fn progress(&self) -> f32 {
        match self {
            Self::Processing { progress, .. } | Self::Dissolving { progress } => unit(*progress),
            Self::Revealed => 1.0,
        }
    }

    pub fn is_processing(&self) -> bool {
        matches!(self, Self::Processing { .. })
    }

    pub fn is_revealed(&self) -> bool {
        matches!(self, Self::Revealed)
    }

    pub fn is_dissolving(&self) -> bool {
        matches!(self, Self::Dissolving { .. })
    }
}

/// Deterministic 64-bit splitmix-style hash returning a float in `0.0..1.0`.
fn hash_unit(seed: u64) -> f32 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 40) as f32) / ((1u64 << 24) as f32)
}

/// Builds a drifting aurora vector layer with soft layered strokes and subtle stars.
pub fn build_aurora_vector(width: f32, height: f32, phase: f32, seed: u64) -> VectorGraphicData {
    let w = positive(width, 220.0);
    let h = positive(height, 280.0);
    let p = if phase.is_finite() {
        phase.rem_euclid(1.0)
    } else {
        0.0
    };
    let mut prims = Vec::new();
    let count = AURORA_STOPS.len() as f32;

    for (i, color) in AURORA_STOPS.iter().enumerate() {
        let offset = (i as f32 / count + p).rem_euclid(1.0);
        let y = h * (0.12 + 0.76 * offset);
        let amp = h * 0.14;
        let sway = (TAU * (p + i as f32 * 0.2)).sin();
        let d = format!(
            "M {:.2} {:.2} C {:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
            -0.1 * w,
            y + amp * 0.45,
            0.35 * w,
            y - amp * sway,
            0.65 * w,
            y + amp * sway,
            1.1 * w,
            y - amp * 0.45
        );
        for (stroke_ratio, alpha) in [(0.34, 30u8), (0.18, 52u8), (0.07, 84u8)] {
            prims.push(VectorPrimitive::Path {
                d: d.clone(),
                fill: None,
                stroke: Some(VectorColor::fixed(with_alpha(*color, alpha))),
                stroke_width: Some(h * stroke_ratio),
                stroke_linecap: Some(ironside_core::semantic::StrokeLineCap::Round),
                stroke_linejoin: None,
                label: Some("aurora-band".into()),
            });
        }
    }

    for i in 0..28u64 {
        let x = hash_unit(seed.wrapping_mul(31).wrapping_add(i * 3)) * w;
        let y = hash_unit(seed.wrapping_mul(31).wrapping_add(i * 3 + 1)) * h;
        let r = 0.7 + hash_unit(seed.wrapping_mul(31).wrapping_add(i * 3 + 2)) * 1.1;
        let twinkle = (0.35 + 0.55 * (TAU * (p + i as f32 * 0.13)).sin().abs()) * 255.0;
        prims.push(dot(
            x,
            y,
            r,
            with_alpha(Color::white(), twinkle as u8),
            "star",
        ));
    }

    VectorGraphicData {
        title: "Aurora".into(),
        description: Some("Processing aurora backdrop".into()),
        view_box: [0.0, 0.0, w, h],
        primitives: prims,
    }
}

/// Builds a centered progress ring vector for `progress` in `0.0..=1.0`.
pub fn build_ring_vector(size: f32, progress: f32, accent: Color) -> VectorGraphicData {
    let s = positive(size, 56.0);
    let p = unit(progress);
    let stroke = 3.0;
    let half = s * 0.5;
    let r = (half - stroke).max(4.0);
    let mut prims = vec![VectorPrimitive::Circle {
        cx: half,
        cy: half,
        r,
        fill: None,
        stroke: Some(VectorColor::fixed(Color::rgba(255, 255, 255, 64))),
        stroke_width: Some(stroke),
        stroke_linecap: None,
        stroke_linejoin: None,
        label: Some("ring-track".into()),
    }];
    if p > 0.0 {
        let end = (TAU * p).min(TAU - 1e-3);
        prims.push(stroke_path(
            arc_path(half, half, r, 0.0, end),
            accent,
            stroke,
            "ring-fill",
        ));
    }
    VectorGraphicData {
        title: "Progress Ring".into(),
        description: Some(format!("{:.0}%", p * 100.0)),
        view_box: [0.0, 0.0, s, s],
        primitives: prims,
    }
}

/// Builds a deterministic particle-dispersion frame driven by pseudo-random hash coordinates.
pub fn build_dissolve_vector(
    width: f32,
    height: f32,
    progress: f32,
    seed: u64,
    particle_count: usize,
    tint: Color,
) -> VectorGraphicData {
    let w = positive(width, 220.0);
    let h = positive(height, 280.0);
    let p = unit(progress);
    let ease = 1.0 - (1.0 - p) * (1.0 - p);
    let count = particle_count.clamp(8, 180);
    let mut prims = Vec::with_capacity(count);

    for i in 0..count {
        let base = seed.wrapping_mul(131).wrapping_add(i as u64 * 17);
        let sx = hash_unit(base) * w;
        let sy = hash_unit(base + 1) * h;
        let angle = hash_unit(base + 2) * TAU;
        let dist = (18.0 + hash_unit(base + 3) * 58.0) * ease;
        let lift = -22.0 * ease * (0.4 + hash_unit(base + 4));
        let cx = sx + angle.cos() * dist;
        let cy = sy + angle.sin() * dist + lift;
        let r = (1.6 + hash_unit(base + 5) * 3.4) * (1.0 - 0.55 * p).max(0.25);
        let alpha = ((1.0 - p * 0.92).clamp(0.0, 1.0) * (160.0 + hash_unit(base + 6) * 95.0)) as u8;
        let color = if i % 4 == 0 {
            with_alpha(tint, alpha)
        } else {
            with_alpha(AURORA_STOPS[i % AURORA_STOPS.len()], alpha)
        };
        prims.push(dot(cx, cy, r, color, "particle"));
    }

    VectorGraphicData {
        title: "Dissolve Particles".into(),
        description: Some(format!("Dissolving {:.0}%", p * 100.0)),
        view_box: [0.0, 0.0, w, h],
        primitives: prims,
    }
}

/// Three-phase card displaying processing aurora, revealed content with focus ring, or particle
/// dissolve frames.
pub struct GenerationRevealCard {
    phase: RevealPhase,
    width: f32,
    height: f32,
    content: Option<WidgetNode>,
    seed: u64,
    particle_count: usize,
    aurora_phase: f32,
    selected: bool,
    accent: Option<Color>,
    corner_radius: f32,
    semantic_key: Option<SemanticKey>,
}

impl GenerationRevealCard {
    /// Creates a card in `phase` with a default 220×288 portrait frame.
    pub fn new(phase: RevealPhase) -> Self {
        Self {
            phase,
            width: 220.0,
            height: 288.0,
            content: None,
            seed: 42,
            particle_count: 64,
            aurora_phase: 0.2,
            selected: true,
            accent: None,
            corner_radius: Radius::LG,
            semantic_key: None,
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = positive(width, self.width);
        self.height = positive(height, self.height);
        self
    }

    /// Sets the primary content node displayed in `Revealed` (and fading in `Dissolving`).
    pub fn content(mut self, content: WidgetNode) -> Self {
        self.content = Some(content);
        self
    }

    /// Seed driving deterministic star and dissolve-particle coordinates.
    pub fn seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// Number of particles rendered in `Dissolving`.
    pub fn particle_count(mut self, count: usize) -> Self {
        self.particle_count = count;
        self
    }

    /// Phase clock (`0.0..1.0`) rotating the aurora ribbons.
    pub fn aurora_phase(mut self, phase: f32) -> Self {
        self.aurora_phase = phase;
        self
    }

    /// Toggles the edge selection indicator ring shown in `Revealed` state.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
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

    fn full_layer(&self, child: WidgetNode, opacity: f32) -> WidgetNode {
        WidgetNode::container(vec![child]).with_style(Style {
            position: Some(Position::Absolute),
            width: Some(self.width),
            height: Some(self.height),
            opacity: Some(opacity),
            ..Style::empty()
        })
    }

    /// Consumes the card and builds its [`WidgetNode`] representation.
    pub fn into_node(mut self) -> WidgetNode {
        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.accent_primary);
        let mut layers = Vec::new();
        let mut border = None;

        match &self.phase {
            RevealPhase::Processing { progress, label } => {
                let p = unit(*progress);
                let aurora =
                    build_aurora_vector(self.width, self.height, self.aurora_phase, self.seed);
                let swell = 0.45 + 0.55 * (PI * p).sin();
                layers.push(self.full_layer(
                    WidgetNode::vector_graphic(Arc::new(aurora)).with_style(Style {
                        width: Some(self.width),
                        height: Some(self.height),
                        ..Style::empty()
                    }),
                    swell,
                ));

                let ring_size = 56.0;
                let ring = build_ring_vector(ring_size, p, Color::white());
                let ring_box = WidgetNode::container(vec![
                    WidgetNode::vector_graphic(Arc::new(ring)).with_style(Style {
                        position: Some(Position::Absolute),
                        width: Some(ring_size),
                        height: Some(ring_size),
                        ..Style::empty()
                    }),
                    WidgetNode::text(format!("{:.0}%", p * 100.0)).with_style(Style {
                        font_size: Some(13.0),
                        font_weight: Some(FontWeight::Bold),
                        color: Some(Color::white()),
                        ..Style::empty()
                    }),
                ])
                .with_style(Style {
                    layout: column(FlexAlign::Center, FlexAlign::Center, 0.0),
                    width: Some(ring_size),
                    height: Some(ring_size),
                    ..Style::empty()
                });

                layers.push(
                    WidgetNode::container(vec![
                        ring_box,
                        WidgetNode::text(label.clone()).with_style(Style {
                            font_size: Some(12.0),
                            font_weight: Some(FontWeight::Medium),
                            color: Some(Color::rgba(255, 255, 255, 224)),
                            ..Style::empty()
                        }),
                    ])
                    .with_style(Style {
                        layout: column(FlexAlign::Center, FlexAlign::Center, 10.0),
                        position: Some(Position::Absolute),
                        width: Some(self.width),
                        height: Some(self.height),
                        ..Style::empty()
                    }),
                );
            }
            RevealPhase::Revealed => {
                if let Some(content) = self.content.take() {
                    layers.push(self.full_layer(content, 1.0));
                }
                if self.selected {
                    border = Some(solid_border(2.5, accent));
                }
            }
            RevealPhase::Dissolving { progress } => {
                let p = unit(*progress);
                if let Some(content) = self.content.take() {
                    let rem = (1.0 - p).max(0.0);
                    if rem > 0.02 {
                        layers.push(self.full_layer(content, rem));
                    }
                }
                let particles = build_dissolve_vector(
                    self.width,
                    self.height,
                    p,
                    self.seed,
                    self.particle_count,
                    accent,
                );
                layers.push(self.full_layer(
                    WidgetNode::vector_graphic(Arc::new(particles)).with_style(Style {
                        width: Some(self.width),
                        height: Some(self.height),
                        ..Style::empty()
                    }),
                    1.0,
                ));
            }
        }

        let mut node = WidgetNode::container(layers).with_style(Style {
            layout: Some(LayoutMode::Stack(StackLayout::default())),
            width: Some(self.width),
            height: Some(self.height),
            flex_shrink: Some(0.0),
            corner_radius: Some(self.corner_radius),
            background_color: Some(Color::rgb(20, 22, 30)),
            border,
            overflow: Some(Overflow::Clip),
            box_shadow: Some(soft_shadow(10.0, 24.0, 42)),
            ..Style::empty()
        });

        if let Some(key) = self.semantic_key {
            let value = match &self.phase {
                RevealPhase::Processing { progress, .. } => {
                    format!("processing {:.0}%", unit(*progress) * 100.0)
                }
                RevealPhase::Revealed => "revealed".into(),
                RevealPhase::Dissolving { progress } => {
                    format!("dissolving {:.0}%", unit(*progress) * 100.0)
                }
            };
            let state = SemanticState {
                busy: self.phase.is_processing(),
                selected: self.phase.is_revealed() && self.selected,
                ..SemanticState::default()
            };
            node = node.semantics(
                WidgetSemantics::new(key, SemanticRole::Progress)
                    .with_label("Generation Reveal Card")
                    .with_value(value)
                    .with_state(state),
            );
        }
        node
    }
}

impl From<GenerationRevealCard> for WidgetNode {
    fn from(card: GenerationRevealCard) -> Self {
        card.into_node()
    }
}
