//! [`ArcDialPicker`]: curved tick-ruler dial picker with large readout, secondary
//! conversion text, pointer drag/click, wheel scroll, and arrow-key stepping.

use std::f32::consts::PI;
use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, PointerButton, PointerEventKind,
    ScrollDelta, WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{
    SemanticKey, SemanticRole, StrokeLineCap, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{Color, CursorShape, FlexAlign, FontWeight, Style};
use ironside_reactivity::Signal;
use ironside_widget::ThemeTokens;

use crate::theme::{Spacing, active_tokens, with_alpha};

type SecondaryFormatter = Rc<dyn Fn(f32) -> String>;
type ChangeCallback = Rc<dyn Fn(f32)>;

/// Half-sweep angle (radians) of the visible arc ruler (108° total arc).
const HALF_SWEEP_RAD: f32 = 0.94;
const PIXELS_PER_WHEEL_LINE: f32 = 40.0;

/// Maps a normalized arc ratio in `[0.0, 1.0]` onto `[min, max]`, snapping to `step`.
///
/// Reversed bounds are swapped. Non-finite `ratio` maps to `0.0`.
/// A non-positive or non-finite `step` disables grid snapping.
pub fn value_from_arc_ratio(ratio: f32, min: f32, max: f32, step: f32) -> f32 {
    let (lo, hi) = ordered_bounds(min, max);
    let t = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    snap_to_step(lo + (hi - lo) * t, lo, hi, step)
}

fn ordered_bounds(min: f32, max: f32) -> (f32, f32) {
    let a = if min.is_finite() { min } else { 0.0 };
    let b = if max.is_finite() { max } else { a };
    if a <= b { (a, b) } else { (b, a) }
}

fn snap_to_step(value: f32, min: f32, max: f32, step: f32) -> f32 {
    let (lo, hi) = ordered_bounds(min, max);
    let v = if value.is_finite() {
        value.clamp(lo, hi)
    } else {
        lo
    };
    if step.is_finite() && step > 0.0 {
        (lo + ((v - lo) / step).round() * step).clamp(lo, hi)
    } else {
        v
    }
}

fn ratio_for_value(value: f32, min: f32, max: f32) -> f32 {
    let (lo, hi) = ordered_bounds(min, max);
    let span = hi - lo;
    if span <= f32::EPSILON || !value.is_finite() {
        0.0
    } else {
        ((value - lo) / span).clamp(0.0, 1.0)
    }
}

fn polar(cx: f32, cy: f32, r: f32, angle: f32) -> [f32; 2] {
    [cx + r * angle.sin(), cy - r * angle.cos()]
}

fn arc_path(cx: f32, cy: f32, r: f32, start: f32, end: f32) -> String {
    let [sx, sy] = polar(cx, cy, r, start);
    let [ex, ey] = polar(cx, cy, r, end);
    let large = u8::from((end - start).abs() > PI);
    format!("M {sx:.3} {sy:.3} A {r:.3} {r:.3} 0 {large} 1 {ex:.3} {ey:.3}")
}

fn stroke_line(a: [f32; 2], b: [f32; 2], color: Color, width: f32, label: &str) -> VectorPrimitive {
    VectorPrimitive::Line {
        x1: a[0],
        y1: a[1],
        x2: b[0],
        y2: b[1],
        stroke: Some(VectorColor::fixed(color)),
        stroke_width: Some(width),
        stroke_linecap: Some(StrokeLineCap::Round),
        stroke_linejoin: None,
        label: Some(label.into()),
    }
}

fn format_compact(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn wheel_steps(delta: &ScrollDelta) -> f32 {
    let (dx, dy) = match *delta {
        ScrollDelta::Lines(x, y) => (x, y),
        ScrollDelta::Pixels(x, y) => (x / PIXELS_PER_WHEEL_LINE, y / PIXELS_PER_WHEEL_LINE),
    };
    let primary = if dy.abs() >= dx.abs() { -dy } else { dx };
    if primary.is_finite() && primary.abs() >= 0.05 {
        primary.signum() * primary.abs().ceil().min(5.0)
    } else {
        0.0
    }
}

fn commit_f32(signal: &Signal<f32>, on_change: Option<&ChangeCallback>, next: f32) {
    if signal.set_if_changed(next) {
        if let Some(cb) = on_change {
            cb(next);
        }
    }
}

/// Arc-shaped dial ruler bound to a reactive [`Signal<f32>`].
pub struct ArcDialPicker {
    value: Signal<f32>,
    dragging: Signal<bool>,
    min: f32,
    max: f32,
    step: f32,
    unit: String,
    secondary_formatter: Option<SecondaryFormatter>,
    width: f32,
    height: f32,
    major_every: usize,
    tick_count: usize,
    on_change: Option<ChangeCallback>,
    semantic_key: Option<SemanticKey>,
}

impl ArcDialPicker {
    /// Creates an arc dial bound to `value` over `0.0..=100.0` with step `1.0`.
    pub fn new(value: Signal<f32>) -> Self {
        Self {
            value,
            dragging: Signal::new(false),
            min: 0.0,
            max: 100.0,
            step: 1.0,
            unit: String::new(),
            secondary_formatter: None,
            width: 300.0,
            height: 112.0,
            major_every: 5,
            tick_count: 25,
            on_change: None,
            semantic_key: None,
        }
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        if min.is_finite() && max.is_finite() {
            (self.min, self.max) = ordered_bounds(min, max);
        }
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        if step.is_finite() && step > 0.0 {
            self.step = step;
        }
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    pub fn secondary_formatter(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.secondary_formatter = Some(Rc::new(f));
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.width = width.max(140.0);
        }
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.height = height.max(64.0);
        }
        self
    }

    pub fn major_every(mut self, n: usize) -> Self {
        self.major_every = n.max(1);
        self
    }

    pub fn tick_count(mut self, count: usize) -> Self {
        self.tick_count = count.max(2);
        self
    }

    pub fn on_change(mut self, f: impl Fn(f32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Computes the next value for a keyboard press, or `None` for unhandled keys.
    pub fn next_key_value(&self, current: f32, key: &Key) -> Option<f32> {
        let next = match key {
            Key::ArrowRight => current + self.step,
            Key::ArrowLeft => current - self.step,
            Key::Home => self.min,
            Key::End => self.max,
            _ => return None,
        };
        Some(snap_to_step(next, self.min, self.max, self.step))
    }

    /// Maps a local pointer X coordinate across the dial width to a snapped value.
    pub fn value_at_x(&self, local_x: f32) -> f32 {
        let usable = (self.width - 32.0).max(1.0);
        value_from_arc_ratio((local_x - 16.0) / usable, self.min, self.max, self.step)
    }

    /// Builds the backend-agnostic [`VectorGraphicData`] for the arc ticks and pointer.
    pub fn build_vector_data(&self, value: f32, tokens: ThemeTokens) -> VectorGraphicData {
        let (w, h) = (self.width, self.height);
        let clamped = snap_to_step(value, self.min, self.max, self.step);
        let ratio = ratio_for_value(clamped, self.min, self.max);
        let r = (w * 0.44 / HALF_SWEEP_RAD.sin()).max(h * 1.15);
        let (cx, cy) = (w * 0.5, 20.0 + r);
        let major_len = (h * 0.28).clamp(16.0, 26.0);
        let minor_len = major_len * 0.54;
        let track_r = r - major_len * 0.5;
        let active_angle = -HALF_SWEEP_RAD + (2.0 * HALF_SWEEP_RAD) * ratio;

        let mut primitives = Vec::with_capacity(self.tick_count + 5);
        primitives.push(VectorPrimitive::Path {
            d: arc_path(cx, cy, track_r, -HALF_SWEEP_RAD, HALF_SWEEP_RAD),
            fill: None,
            stroke: Some(VectorColor::fixed(tokens.surface_control)),
            stroke_width: Some(major_len + 14.0),
            stroke_linecap: Some(StrokeLineCap::Round),
            stroke_linejoin: None,
            label: Some("arc_track".into()),
        });
        if ratio > 0.002 {
            primitives.push(VectorPrimitive::Path {
                d: arc_path(cx, cy, track_r, -HALF_SWEEP_RAD, active_angle),
                fill: None,
                stroke: Some(VectorColor::fixed(with_alpha(tokens.accent_primary, 48))),
                stroke_width: Some(major_len + 10.0),
                stroke_linecap: Some(StrokeLineCap::Round),
                stroke_linejoin: None,
                label: Some("arc_progress".into()),
            });
        }

        let last_index = (self.tick_count - 1) as f32;
        for i in 0..self.tick_count {
            let t = i as f32 / last_index;
            let angle = -HALF_SWEEP_RAD + (2.0 * HALF_SWEEP_RAD) * t;
            let is_major = i % self.major_every == 0 || i == self.tick_count - 1;
            let len = if is_major { major_len } else { minor_len };
            let color = if t <= ratio + 0.001 {
                tokens.accent_primary
            } else {
                with_alpha(tokens.text_muted, if is_major { 210 } else { 115 })
            };
            primitives.push(stroke_line(
                polar(cx, cy, r, angle),
                polar(cx, cy, r - len, angle),
                color,
                if is_major { 2.0 } else { 1.1 },
                if is_major { "major_tick" } else { "minor_tick" },
            ));
            if is_major {
                let text = format_compact(value_from_arc_ratio(t, self.min, self.max, self.step));
                let [lx, ly] = polar(cx, cy, r - major_len - 14.0, angle);
                primitives.push(VectorPrimitive::Text {
                    x: lx - text.chars().count() as f32 * 3.0,
                    y: ly,
                    content: text,
                    fill: Some(VectorColor::fixed(tokens.text_muted)),
                    font_size: Some(10.0),
                });
            }
        }

        let ptr_outer = polar(cx, cy, r + 6.0, active_angle);
        let ptr_inner = polar(cx, cy, r - major_len - 4.0, active_angle);
        primitives.push(stroke_line(
            ptr_outer,
            ptr_inner,
            tokens.accent_primary,
            3.2,
            "pointer",
        ));
        primitives.push(VectorPrimitive::Circle {
            cx: ptr_outer[0],
            cy: ptr_outer[1],
            r: 4.5,
            fill: Some(VectorColor::fixed(tokens.accent_primary)),
            stroke: Some(VectorColor::fixed(tokens.surface_canvas)),
            stroke_width: Some(1.5),
            stroke_linecap: None,
            stroke_linejoin: None,
            label: Some("pointer_knob".into()),
        });

        let desc = if self.unit.is_empty() {
            format_compact(clamped)
        } else {
            format!("{} {}", format_compact(clamped), self.unit)
        };
        VectorGraphicData {
            title: "Arc dial picker".into(),
            description: Some(desc),
            view_box: [0.0, 0.0, w, h],
            primitives,
        }
    }
}

impl Component for ArcDialPicker {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let value_sig = self.value.clone();
        let dragging = self.dragging.clone();
        let on_change = self.on_change.clone();
        let (min, max, step, width) = (self.min, self.max, self.step, self.width);

        ctx.on_event(move |event| {
            let next = match event {
                Event::Pointer(p) => match p.kind {
                    PointerEventKind::Down if p.button == PointerButton::Left => {
                        dragging.set(true);
                        let usable = (width - 32.0).max(1.0);
                        value_from_arc_ratio((p.local_position().0 - 16.0) / usable, min, max, step)
                    }
                    PointerEventKind::Move if dragging.get_untracked() => {
                        let usable = (width - 32.0).max(1.0);
                        value_from_arc_ratio((p.local_position().0 - 16.0) / usable, min, max, step)
                    }
                    PointerEventKind::Up | PointerEventKind::Cancel if dragging.get_untracked() => {
                        dragging.set(false);
                        return EventPropagation::Stop;
                    }
                    _ => return EventPropagation::Continue,
                },
                Event::Wheel(w) => {
                    let steps = wheel_steps(&w.delta);
                    if steps == 0.0 {
                        return EventPropagation::Continue;
                    }
                    snap_to_step(value_sig.get_untracked() + steps * step, min, max, step)
                }
                Event::Keyboard(k) => match k.key {
                    Key::ArrowRight => {
                        snap_to_step(value_sig.get_untracked() + step, min, max, step)
                    }
                    Key::ArrowLeft => {
                        snap_to_step(value_sig.get_untracked() - step, min, max, step)
                    }
                    Key::Home => min,
                    Key::End => max,
                    _ => return EventPropagation::Continue,
                },
                _ => return EventPropagation::Continue,
            };
            commit_f32(&value_sig, on_change.as_ref(), next);
            EventPropagation::Stop
        });

        let tokens = active_tokens();
        let current = snap_to_step(self.value.get(), self.min, self.max, self.step);
        let readout = format_compact(current);
        let full_readout = if self.unit.is_empty() {
            readout.clone()
        } else {
            format!("{readout} {}", self.unit)
        };

        let mut readout_parts = vec![
            WidgetNode::text(readout).with_style(
                Style::new()
                    .font_size(46.0)
                    .font_weight(FontWeight::Bold)
                    .color(tokens.text_title),
            ),
        ];
        if !self.unit.is_empty() {
            readout_parts.push(
                WidgetNode::text(self.unit.clone()).with_style(
                    Style::new()
                        .font_size(18.0)
                        .font_weight(FontWeight::Medium)
                        .color(tokens.text_muted),
                ),
            );
        }

        let mut children = vec![
            WidgetNode::container(readout_parts).with_style(
                Style::new()
                    .flex_row()
                    .main_align(FlexAlign::Center)
                    .cross_align(FlexAlign::End)
                    .gap(Spacing::XXS),
            ),
        ];
        if let Some(formatter) = &self.secondary_formatter {
            children.push(
                WidgetNode::text(formatter(current)).with_style(
                    Style::new()
                        .font_size(13.0)
                        .font_weight(FontWeight::Medium)
                        .color(tokens.text_muted),
                ),
            );
        }
        let vg = self.build_vector_data(current, tokens);
        children.push(
            WidgetNode::vector_graphic(Arc::new(vg))
                .with_style(Style::new().size(self.width, self.height)),
        );

        let mut node = WidgetNode::container(children).with_style(
            Style::new()
                .flex_col()
                .main_align(FlexAlign::Start)
                .cross_align(FlexAlign::Center)
                .gap(Spacing::XXS)
                .width(self.width)
                .flex_shrink(0.0)
                .cursor(CursorShape::ColResize),
        );
        if let Some(key) = &self.semantic_key {
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Slider)
                    .with_label("Arc dial picker")
                    .with_value(full_readout),
            );
        }
        node
    }
}
