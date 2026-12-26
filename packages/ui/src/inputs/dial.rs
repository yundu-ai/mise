//! [`ArcDial`]: big value readout above a curved tick ruler that scrolls under a fixed pointer.

use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, PointerButton, PointerEventKind,
    WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{
    SemanticKey, SemanticRole, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{
    Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, Style,
};
use ironside_reactivity::Signal;
use ironside_widget::current_theme_tokens;

use super::interact::{commit, fade};
use crate::vector::{arc_path, line, polar, stroke_path};

type Formatter = Rc<dyn Fn(f64) -> String>;

/// Clamps `value` into `[min, max]` and snaps it onto the `min + k * step` grid.
///
/// Non-finite values map to `min`; a non-positive / non-finite `step` disables snapping.
pub fn snap(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let v = if value.is_finite() {
        value.clamp(lo, hi)
    } else {
        lo
    };
    if step.is_finite() && step > 0.0 {
        let k = ((v - lo) / step).round();
        (lo + k * step).clamp(lo, hi)
    } else {
        v
    }
}

/// One visible tick of an [`ArcDial`] ruler.
#[derive(Debug, Clone, PartialEq)]
pub struct DialTick {
    /// Value the tick represents.
    pub value: f64,
    /// Signed arc-length offset (px) from the centre pointer; negative = left.
    pub offset: f32,
    /// Long tick drawn every `major_every` steps.
    pub major: bool,
    /// Label shown under major ticks.
    pub label: Option<String>,
}

/// Value dial: large formatted value, optional subtitle and a drag-to-scroll curved ruler.
pub struct ArcDial {
    value: Signal<f64>,
    drag: Signal<Option<(f32, f64)>>,
    min: f64,
    max: f64,
    step: f64,
    major_every: u32,
    px_per_step: f32,
    width: f32,
    ruler_height: f32,
    format: Formatter,
    tick_format: Formatter,
    subtitle: Option<Formatter>,
    on_change: Option<Rc<dyn Fn(f64)>>,
    tick_color: Option<Color>,
    pointer_color: Option<Color>,
    label: Option<String>,
    semantic_key: Option<SemanticKey>,
}

impl ArcDial {
    /// Dial bound to `value` over `0..=100` with step `1`.
    pub fn new(value: Signal<f64>) -> Self {
        Self {
            value,
            drag: Signal::new(None),
            min: 0.0,
            max: 100.0,
            step: 1.0,
            major_every: 10,
            px_per_step: 8.0,
            width: 300.0,
            ruler_height: 72.0,
            format: Rc::new(compact),
            tick_format: Rc::new(compact),
            subtitle: None,
            on_change: None,
            tick_color: None,
            pointer_color: None,
            label: None,
            semantic_key: None,
        }
    }

    /// Value range (swapped when reversed; non-finite input ignored).
    pub fn range(mut self, min: f64, max: f64) -> Self {
        if min.is_finite() && max.is_finite() {
            (self.min, self.max) = if min <= max { (min, max) } else { (max, min) };
        }
        self
    }

    /// Snap increment between adjacent ticks (must be finite and `> 0`).
    pub fn step(mut self, step: f64) -> Self {
        if step.is_finite() && step > 0.0 {
            self.step = step;
        }
        self
    }

    /// Every `n`-th tick is long and labelled (minimum `1`).
    pub fn major_every(mut self, n: u32) -> Self {
        self.major_every = n.max(1);
        self
    }

    /// Horizontal drag distance (px) that moves the value by one step.
    pub fn px_per_step(mut self, px: f32) -> Self {
        if px.is_finite() && px >= 2.0 {
            self.px_per_step = px;
        }
        self
    }

    /// Overall control width in px (minimum 120).
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.width = width.max(120.0);
        }
        self
    }

    /// Height of the curved ruler area in px (minimum 48).
    pub fn ruler_height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.ruler_height = height.max(48.0);
        }
        self
    }

    /// Formatter for the large value readout.
    pub fn format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Rc::new(f);
        self
    }

    /// Formatter for major tick labels.
    pub fn tick_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.tick_format = Rc::new(f);
        self
    }

    /// Secondary line under the readout, derived from the value.
    pub fn subtitle(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.subtitle = Some(Rc::new(f));
        self
    }

    /// Called with the new value after every committed change.
    pub fn on_change(mut self, f: impl Fn(f64) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Tick colour override (defaults to `text_muted`).
    pub fn tick_color(mut self, color: Color) -> Self {
        self.tick_color = Some(color);
        self
    }

    /// Centre pointer colour override (defaults to `text_primary`).
    pub fn pointer_color(mut self, color: Color) -> Self {
        self.pointer_color = Some(color);
        self
    }

    /// Accessible label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Exposes the dial as a `Slider` semantic node.
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Radius of the ruler arc.
    fn radius(&self) -> f32 {
        self.width * 0.9
    }

    /// Ticks visible inside the control width when the dial shows `value`.
    pub fn visible_ticks(&self, value: f64) -> Vec<DialTick> {
        let v = snap(value, self.min, self.max, self.step);
        let half = (self.width * 0.5 - 10.0).max(0.0);
        let span_steps = f64::from(half / self.px_per_step);
        let centre = (v - self.min) / self.step;
        let first = (centre - span_steps).ceil().max(0.0) as i64;
        let last_k = ((self.max - self.min) / self.step + 1e-9).floor();
        let last = (centre + span_steps).floor().min(last_k) as i64;
        let every = i64::from(self.major_every);
        (first..=last)
            .map(|k| {
                let value = self.min + k as f64 * self.step;
                let offset = ((k as f64 - centre) * f64::from(self.px_per_step)) as f32;
                let major = k.rem_euclid(every) == 0;
                let label = major.then(|| (self.tick_format)(value));
                DialTick {
                    value,
                    offset,
                    major,
                    label,
                }
            })
            .collect()
    }

    /// Value after dragging `dx` px from `start` (drag right = smaller values).
    pub fn drag_value(&self, start: f64, dx: f32) -> f64 {
        let delta = -f64::from(dx / self.px_per_step) * self.step;
        snap(start + delta, self.min, self.max, self.step)
    }

    /// Value after a keyboard press, or `None` when the key is not handled.
    pub fn key_value(&self, current: f64, key: &Key) -> Option<f64> {
        let major = self.step * f64::from(self.major_every);
        let next = match key {
            Key::ArrowRight | Key::ArrowUp => current + self.step,
            Key::ArrowLeft | Key::ArrowDown => current - self.step,
            Key::PageUp => current + major,
            Key::PageDown => current - major,
            Key::Home => self.min,
            Key::End => self.max,
            _ => return None,
        };
        Some(snap(next, self.min, self.max, self.step))
    }

    /// Backend-agnostic geometry of the ruler band, ticks, labels and centre pointer.
    pub fn build_vector_data(
        &self,
        value: f64,
        tick: Color,
        pointer: Color,
        band: Color,
    ) -> VectorGraphicData {
        let w = self.width;
        let h = self.ruler_height;
        let r = self.radius();
        let (cx, cy) = (w * 0.5, 10.0 + r);
        let max_angle = ((w * 0.5 - 6.0) / r).clamp(0.1, 1.2).asin();
        let major_len = (h * 0.3).min(22.0);
        let minor_len = major_len * 0.5;
        let mut prims = vec![stroke_path(
            arc_path(cx, cy, r - major_len * 0.5, -max_angle, max_angle),
            band,
            major_len + 14.0,
            "band",
        )];
        let label_size = 10.0;
        for t in self.visible_ticks(value) {
            let theta = t.offset / r;
            if theta.abs() > max_angle {
                continue;
            }
            let edge = theta.abs() / max_angle;
            let color = fade(tick, 1.0 - 0.85 * edge * edge);
            let len = if t.major { major_len } else { minor_len };
            let width = if t.major { 1.6 } else { 1.0 };
            prims.push(line(
                polar(cx, cy, r, theta),
                polar(cx, cy, r - len, theta),
                color,
                width,
                "tick",
            ));
            if let Some(text) = t.label {
                let [lx, ly] = polar(cx, cy, r - major_len - label_size - 2.0, theta);
                let half_w = text.chars().count() as f32 * label_size * 0.3;
                prims.push(VectorPrimitive::Text {
                    x: lx - half_w,
                    y: ly,
                    content: text,
                    fill: Some(VectorColor::fixed(color)),
                    font_size: Some(label_size),
                });
            }
        }
        prims.push(line(
            [cx, 4.0],
            [cx, 10.0 + major_len + 6.0],
            pointer,
            3.0,
            "pointer",
        ));
        VectorGraphicData {
            title: self.label.clone().unwrap_or_else(|| "Dial".into()),
            description: Some((self.format)(value)),
            view_box: [0.0, 0.0, w, h],
            primitives: prims,
        }
    }
}

/// Number without trailing zeros (`150`, `2.5`).
fn compact(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

impl Component for ArcDial {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let me = Rc::new(Self {
            value: self.value.clone(),
            drag: self.drag.clone(),
            format: Rc::clone(&self.format),
            tick_format: Rc::clone(&self.tick_format),
            subtitle: self.subtitle.clone(),
            on_change: self.on_change.clone(),
            label: self.label.clone(),
            semantic_key: self.semantic_key.clone(),
            ..*self
        });
        let handler = Rc::clone(&me);
        ctx.on_event(move |event| {
            let d = &handler;
            let next = match event {
                Event::Pointer(p) => match p.kind {
                    PointerEventKind::Down if p.button == PointerButton::Left => {
                        d.drag
                            .set(Some((p.local_position().0, d.value.get_untracked())));
                        return EventPropagation::Stop;
                    }
                    PointerEventKind::Move => match d.drag.get_untracked() {
                        Some((x0, v0)) => d.drag_value(v0, p.local_position().0 - x0),
                        None => return EventPropagation::Continue,
                    },
                    PointerEventKind::Up | PointerEventKind::Cancel
                        if d.drag.get_untracked().is_some() =>
                    {
                        d.drag.set(None);
                        return EventPropagation::Stop;
                    }
                    _ => return EventPropagation::Continue,
                },
                Event::Keyboard(k) => match d.key_value(d.value.get_untracked(), &k.key) {
                    Some(v) => v,
                    None => return EventPropagation::Continue,
                },
                _ => return EventPropagation::Continue,
            };
            commit(&d.value, d.on_change.as_ref(), next);
            EventPropagation::Stop
        });

        let tokens = current_theme_tokens();
        let value = snap(self.value.get(), self.min, self.max, self.step);
        let tick = self.tick_color.unwrap_or(tokens.text_muted);
        let pointer = self.pointer_color.unwrap_or(tokens.text_primary);
        let vg = self.build_vector_data(value, tick, pointer, tokens.surface_control);
        let readout = (self.format)(value);

        let mut children = vec![WidgetNode::text(readout.clone()).with_style(Style {
            font_size: Some(44.0),
            font_weight: Some(FontWeight::SemiBold),
            color: Some(tokens.text_primary),
            ..Style::empty()
        })];
        if let Some(sub) = &self.subtitle {
            children.push(WidgetNode::text(sub(value)).with_style(Style {
                font_size: Some(13.0),
                color: Some(tokens.text_muted),
                ..Style::empty()
            }));
        }
        children.push(WidgetNode::vector_graphic(Arc::new(vg)).with_style(Style {
            width: Some(self.width),
            height: Some(self.ruler_height),
            ..Style::empty()
        }));
        let mut node = WidgetNode::container(children).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Start,
                cross_align: FlexAlign::Center,
                gap: 4.0,
            })),
            width: Some(self.width),
            flex_shrink: Some(0.0),
            cursor: Some(CursorShape::ColResize),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            let label = self.label.clone().unwrap_or_else(|| "Dial".into());
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Slider)
                    .with_label(label)
                    .with_value(readout),
            );
        }
        node
    }
}
