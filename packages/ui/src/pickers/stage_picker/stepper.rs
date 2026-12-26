//! Reusable [`AmountStepper`] header, clamping helper, and pointer tap wrapper.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, PointerButton, PointerEventKind,
    WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{CursorShape, FlexAlign, FontWeight, Style};
use ironside_reactivity::Signal;
use ironside_widget::ThemeTokens;

use crate::theme::{Motion, Radius, Spacing, active_tokens, hairline_border, with_alpha};

pub(super) type AmountFormatter = Rc<dyn Fn(f32) -> String>;

/// Moves `value` by `dir.signum() * step` and clamps into `[min, max]`.
pub fn step_clamped(value: f32, dir: i32, step: f32, min: f32, max: f32) -> f32 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let base = if value.is_finite() { value } else { lo };
    let s = if step.is_finite() { step.max(0.0) } else { 0.0 };
    (base + dir.signum() as f32 * s).clamp(lo, hi)
}

/// Reusable `[-]` / large value / `[+]` stepper header with optional caption.
pub struct AmountStepper {
    value: Signal<f32>,
    min: f32,
    max: f32,
    step: f32,
    formatter: AmountFormatter,
    subtitle: Option<AmountFormatter>,
    on_change: Option<Rc<dyn Fn(f32)>>,
    semantic_key: Option<SemanticKey>,
}

impl AmountStepper {
    pub fn new(value: Signal<f32>) -> Self {
        Self {
            value,
            min: 0.0,
            max: 1000.0,
            step: 10.0,
            formatter: Rc::new(|v| format!("{v:.0}")),
            subtitle: None,
            on_change: None,
            semantic_key: None,
        }
    }
    pub fn range(mut self, min: f32, max: f32) -> Self {
        if min.is_finite() && max.is_finite() {
            (self.min, self.max) = if min <= max { (min, max) } else { (max, min) };
        }
        self
    }
    pub fn step(mut self, step: f32) -> Self {
        if step.is_finite() && step > 0.0 {
            self.step = step;
        }
        self
    }
    pub fn formatter(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.formatter = Rc::new(f);
        self
    }
    pub fn subtitle(mut self, text: impl Into<String>) -> Self {
        let s = text.into();
        self.subtitle = Some(Rc::new(move |_| s.clone()));
        self
    }
    pub fn subtitle_formatter(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.subtitle = Some(Rc::new(f));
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

    /// Returns whether stepping in `dir` (`< 0` or `> 0`) changes `value`.
    pub fn can_step(&self, value: f32, dir: i32) -> bool {
        (step_clamped(value, dir, self.step, self.min, self.max) - value).abs() > f32::EPSILON
    }
}

pub(super) struct TapTarget {
    child: Rc<dyn Fn() -> WidgetNode>,
    on_tap: Option<Rc<dyn Fn()>>,
}

impl TapTarget {
    pub(super) fn node(
        child: impl Fn() -> WidgetNode + 'static,
        on_tap: Option<Rc<dyn Fn()>>,
    ) -> WidgetNode {
        WidgetNode::component(Self {
            child: Rc::new(child),
            on_tap,
        })
    }
}

impl Component for TapTarget {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let on_tap = self.on_tap.clone();
        ctx.on_event(move |event| match (event, &on_tap) {
            (Event::Pointer(p), Some(cb))
                if p.kind == PointerEventKind::Down && p.button == PointerButton::Left =>
            {
                cb();
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        });
        (self.child)()
    }
}

fn stepper_btn(
    glyph: &'static str,
    enabled: bool,
    t: ThemeTokens,
    on_tap: Option<Rc<dyn Fn()>>,
) -> WidgetNode {
    TapTarget::node(
        move || {
            let fg = if enabled {
                t.text_primary
            } else {
                with_alpha(t.text_muted, 110)
            };
            let mut style = Style::new()
                .flex_row()
                .main_align(FlexAlign::Center)
                .cross_align(FlexAlign::Center)
                .size(44.0, 44.0)
                .radius(Radius::PILL)
                .bg(t.surface_control)
                .border_styled(hairline_border(t, 55))
                .opacity(if enabled { 1.0 } else { 0.55 })
                .cursor(if enabled {
                    CursorShape::Pointer
                } else {
                    CursorShape::NotAllowed
                })
                .transition(Motion::PRESS.duration_ms, Motion::PRESS.easing)
                .flex_shrink(0.0);
            if enabled {
                style = style.on_press(Style::new().opacity(0.76));
            }
            WidgetNode::container(vec![
                WidgetNode::text(glyph).with_style(
                    Style::new()
                        .font_size(22.0)
                        .font_weight(FontWeight::Medium)
                        .color(fg),
                ),
            ])
            .with_style(style)
        },
        on_tap,
    )
}

impl Component for AmountStepper {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let (sig, cb, min, max, step) = (
            self.value.clone(),
            self.on_change.clone(),
            self.min,
            self.max,
            self.step,
        );
        ctx.on_event(move |event| {
            let Event::Keyboard(k) = event else {
                return EventPropagation::Continue;
            };
            let cur = sig.get_untracked();
            let next = match k.key {
                Key::ArrowRight | Key::ArrowUp => step_clamped(cur, 1, step, min, max),
                Key::ArrowLeft | Key::ArrowDown => step_clamped(cur, -1, step, min, max),
                Key::Home => min,
                Key::End => max,
                _ => return EventPropagation::Continue,
            };
            if sig.set_if_changed(next) {
                if let Some(f) = &cb {
                    f(next);
                }
            }
            EventPropagation::Stop
        });

        let tokens = active_tokens();
        let current = step_clamped(self.value.get(), 0, 0.0, self.min, self.max);
        let readout = (self.formatter)(current);
        let (dec, inc) = (self.can_step(current, -1), self.can_step(current, 1));
        let make_tap = |dir: i32, ok: bool| -> Option<Rc<dyn Fn()>> {
            ok.then(|| {
                let (s, f) = (self.value.clone(), self.on_change.clone());
                Rc::new(move || {
                    let next = step_clamped(s.get_untracked(), dir, step, min, max);
                    if s.set_if_changed(next) {
                        if let Some(c) = &f {
                            c(next);
                        }
                    }
                }) as Rc<dyn Fn()>
            })
        };

        let mut center = vec![
            WidgetNode::text(readout.clone()).with_style(
                Style::new()
                    .font_size(36.0)
                    .font_weight(FontWeight::Bold)
                    .color(tokens.text_title),
            ),
        ];
        if let Some(sub) = &self.subtitle {
            center.push(
                WidgetNode::text(sub(current))
                    .with_style(Style::new().font_size(12.0).color(tokens.text_muted)),
            );
        }
        let mut node = WidgetNode::container(vec![
            stepper_btn("−", dec, tokens, make_tap(-1, dec)),
            WidgetNode::container(center).with_style(
                Style::new()
                    .flex_col()
                    .main_align(FlexAlign::Center)
                    .cross_align(FlexAlign::Center)
                    .gap(2.0)
                    .flex_grow(1.0),
            ),
            stepper_btn("+", inc, tokens, make_tap(1, inc)),
        ])
        .with_style(
            Style::new()
                .flex_row()
                .main_align(FlexAlign::SpaceBetween)
                .cross_align(FlexAlign::Center)
                .gap(Spacing::SM)
                .width_percent(100.0),
        );
        if let Some(key) = &self.semantic_key {
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::SpinButton)
                    .with_label("Amount stepper")
                    .with_value(readout),
            );
        }
        node
    }
}
