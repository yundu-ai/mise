//! [`BubblePack`]: organic packed-bubble chart (category breakdown with a soft envelope).

use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, PointerButton, PointerEventKind,
    WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole, VectorGraphicData};
use ironside_core::style::{Color, CursorShape, FlexAlign, FlexDirection, FontWeight, Style};
use ironside_widget::current_theme_tokens;

use super::pack::{PackedCircle, hit_test, pack_circles};
use super::paint::{flex, label, mix, placed};
use crate::vector::{dot, line};

/// One bubble of a [`BubblePack`].
#[derive(Debug, Clone, PartialEq)]
pub struct BubbleItem {
    /// Primary caption (e.g. category name).
    pub label: String,
    /// Secondary caption (e.g. formatted amount).
    pub value_text: String,
    /// Relative weight; bubble area is proportional to it.
    pub weight: f64,
    /// Per-bubble colour; `None` uses the pack's bubble colour.
    pub color: Option<Color>,
}

impl BubbleItem {
    /// Bubble with the default colour.
    pub fn new(label: impl Into<String>, value_text: impl Into<String>, weight: f64) -> Self {
        Self {
            label: label.into(),
            value_text: value_text.into(),
            weight,
            color: None,
        }
    }

    /// Overrides this bubble's colour.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Packed bubble chart with optional selection (selected bubble brightens, others dim).
#[derive(Clone)]
pub struct BubblePack {
    items: Vec<BubbleItem>,
    width: f32,
    height: f32,
    gap: f32,
    halo: f32,
    selected: Option<usize>,
    bubble: Option<Color>,
    envelope: Option<Color>,
    text: Option<Color>,
    on_select: Option<Rc<dyn Fn(usize)>>,
    semantic_key: Option<SemanticKey>,
}

impl BubblePack {
    /// Bubble pack of `items` in the default `240 × 240` box.
    pub fn new(items: Vec<BubbleItem>) -> Self {
        Self {
            items,
            width: 240.0,
            height: 240.0,
            gap: 4.0,
            halo: 8.0,
            selected: None,
            bubble: None,
            envelope: None,
            text: None,
            on_select: None,
            semantic_key: None,
        }
    }

    /// Container size in points.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        if width.is_finite() && height.is_finite() {
            self.width = width.max(32.0);
            self.height = height.max(32.0);
        }
        self
    }

    /// Minimum spacing between neighbouring bubbles.
    pub fn gap(mut self, gap: f32) -> Self {
        if gap.is_finite() {
            self.gap = gap.max(0.0);
        }
        self
    }

    /// Thickness of the soft envelope drawn around the bubbles.
    pub fn halo(mut self, halo: f32) -> Self {
        if halo.is_finite() {
            self.halo = halo.max(0.0);
        }
        self
    }

    /// Highlighted bubble index (`None` = no selection, all at full strength).
    pub fn selected(mut self, index: Option<usize>) -> Self {
        self.selected = index;
        self
    }

    /// Default bubble fill.
    pub fn bubble_color(mut self, color: Color) -> Self {
        self.bubble = Some(color);
        self
    }

    /// Envelope (backdrop blob) colour.
    pub fn envelope_color(mut self, color: Color) -> Self {
        self.envelope = Some(color);
        self
    }

    /// Caption colour.
    pub fn text_color(mut self, color: Color) -> Self {
        self.text = Some(color);
        self
    }

    /// Called with the bubble index on tap / click / keyboard selection.
    pub fn on_select(mut self, f: impl Fn(usize) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Circle layout in container coordinates (same order as the items).
    pub fn layout(&self) -> Vec<PackedCircle> {
        let weights: Vec<f64> = self.items.iter().map(|i| i.weight).collect();
        let inset = self.halo;
        pack_circles(
            &weights,
            self.width - 2.0 * inset,
            self.height - 2.0 * inset,
            self.gap,
        )
        .into_iter()
        .map(|c| PackedCircle {
            cx: c.cx + inset,
            cy: c.cy + inset,
            ..c
        })
        .collect()
    }

    /// Effective fill of bubble `index`, applying selection brighten / dim.
    pub fn bubble_fill(&self, index: usize, base: Color, envelope: Color) -> Color {
        let own = self.items.get(index).and_then(|i| i.color).unwrap_or(base);
        match self.selected {
            None => own,
            Some(s) if s == index => mix(own, Color::white(), 0.18),
            Some(_) => mix(own, envelope, 0.6),
        }
    }

    /// Backend-agnostic geometry: envelope halos and bridges, then one circle per bubble.
    pub fn build_vector_data(&self, bubble: Color, envelope: Color) -> VectorGraphicData {
        let circles = self.layout();
        let mut prims = Vec::new();
        for c in circles.iter().filter(|c| c.r > 0.0) {
            prims.push(dot(c.cx, c.cy, c.r + self.halo, envelope, "envelope"));
        }
        // Thick bridges between near neighbours fill the crevices (metaball approximation).
        for (i, a) in circles.iter().enumerate() {
            for b in circles.iter().skip(i + 1) {
                let dist = ((a.cx - b.cx).powi(2) + (a.cy - b.cy).powi(2)).sqrt();
                if a.r > 0.0 && b.r > 0.0 && dist - a.r - b.r < 2.0 * self.halo {
                    let w = a.r.min(b.r) * 1.2;
                    prims.push(line([a.cx, a.cy], [b.cx, b.cy], envelope, w, "bridge"));
                }
            }
        }
        for (i, c) in circles.iter().enumerate().filter(|(_, c)| c.r > 0.0) {
            let fill = self.bubble_fill(i, bubble, envelope);
            prims.push(dot(c.cx, c.cy, c.r, fill, "bubble"));
        }
        VectorGraphicData {
            title: "Bubble chart".into(),
            description: Some(self.summary()),
            view_box: [0.0, 0.0, self.width, self.height],
            primitives: prims,
        }
    }

    fn summary(&self) -> String {
        self.items
            .iter()
            .map(|i| format!("{} {}", i.label, i.value_text))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn captions(&self, circles: &[PackedCircle], text: Color) -> Vec<WidgetNode> {
        circles
            .iter()
            .zip(&self.items)
            .enumerate()
            .filter(|(_, (c, _))| c.r >= 12.0)
            .map(|(i, (c, item))| {
                let size = (c.r * 0.2).clamp(8.0, 15.0);
                let dimmed = self.selected.is_some_and(|s| s != i);
                let color = if dimmed {
                    mix(text, Color::transparent(), 0.5)
                } else {
                    text
                };
                let lines = vec![
                    label(&item.label, size, FontWeight::SemiBold, color),
                    label(&item.value_text, size * 0.9, FontWeight::Normal, color),
                ];
                WidgetNode::container(lines).with_style(Style {
                    layout: flex(FlexDirection::Column, FlexAlign::Center, 0.0),
                    ..placed(c.cx - c.r, c.cy - c.r, 2.0 * c.r, 2.0 * c.r)
                })
            })
            .collect()
    }

    fn install_events(&self, ctx: &mut BuildContext, circles: Vec<PackedCircle>) {
        let Some(cb) = self.on_select.clone() else {
            return;
        };
        ctx.set_focusable(true);
        let count = self.items.len();
        let current = self.selected;
        ctx.on_event(move |event| match event {
            Event::Pointer(p) if p.kind == PointerEventKind::Down => {
                if p.button != PointerButton::Left {
                    return EventPropagation::Continue;
                }
                let (x, y) = p.local_position();
                match hit_test(&circles, x, y) {
                    Some(i) => {
                        cb(i);
                        EventPropagation::Stop
                    }
                    None => EventPropagation::Continue,
                }
            }
            Event::Keyboard(k) if count > 0 => {
                let next = match (&k.key, current) {
                    (Key::ArrowRight | Key::ArrowDown, Some(i)) => (i + 1) % count,
                    (Key::ArrowLeft | Key::ArrowUp, Some(i)) => (i + count - 1) % count,
                    (Key::ArrowRight | Key::ArrowDown | Key::Home, None) | (Key::Home, _) => 0,
                    (Key::ArrowLeft | Key::ArrowUp | Key::End, None) | (Key::End, _) => count - 1,
                    (Key::Enter | Key::Space, Some(i)) => i,
                    _ => return EventPropagation::Continue,
                };
                cb(next);
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        });
    }
}

impl Component for BubblePack {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let tokens = current_theme_tokens();
        let bubble = self.bubble.unwrap_or(tokens.accent_primary);
        let envelope = self.envelope.unwrap_or(tokens.surface_panel);
        let text = self.text.unwrap_or(tokens.text_on_accent);
        let circles = self.layout();
        let vg = self.build_vector_data(bubble, envelope);
        let summary = vg.description.clone().unwrap_or_default();

        let art = WidgetNode::vector_graphic(Arc::new(vg)).with_style(placed(
            0.0,
            0.0,
            self.width,
            self.height,
        ));
        let mut children = vec![art];
        children.extend(self.captions(&circles, text));
        self.install_events(ctx, circles);

        let mut node = WidgetNode::container(children).with_style(Style {
            width: Some(self.width),
            height: Some(self.height),
            flex_shrink: Some(0.0),
            cursor: self.on_select.as_ref().map(|_| CursorShape::Pointer),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            let mut sem = WidgetSemantics::new(key.clone(), SemanticRole::Figure)
                .with_label("Bubble chart")
                .with_value(summary);
            if let Some(item) = self.selected.and_then(|i| self.items.get(i)) {
                sem = sem.with_label(format!("Bubble chart, selected {}", item.label));
            }
            node = node.semantics(sem);
        }
        node
    }
}
