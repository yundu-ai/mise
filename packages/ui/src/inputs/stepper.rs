//! [`AmountStepper`]: large centred amount flanked by round `−` / `+` buttons.

use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, EventPropagation, Key, WidgetNode, WidgetSemantics,
};
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{
    Color, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, Style,
};
use ironside_reactivity::Signal;
use ironside_widget::current_theme_tokens;

use super::interact::{TOUCH_MIN, Tap, commit, cursor, fade, press_states};

type Formatter = Rc<dyn Fn(f64) -> String>;

/// Moves `v` by `dir * step` (sign of `dir` only) and clamps into `[min, max]`.
///
/// Non-finite `v` maps to `min`; non-finite / negative `step` counts as `0`.
pub fn step_value(v: f64, dir: i32, step: f64, min: f64, max: f64) -> f64 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let base = if v.is_finite() { v } else { lo };
    let step = if step.is_finite() { step.max(0.0) } else { 0.0 };
    (base + f64::from(dir.signum()) * step).clamp(lo, hi)
}

/// Amount entry with `−` / `+` buttons that disable themselves at the range bounds.
pub struct AmountStepper {
    value: Signal<f64>,
    min: f64,
    max: f64,
    step: f64,
    format: Formatter,
    caption: Option<Formatter>,
    on_change: Option<Rc<dyn Fn(f64)>>,
    button_color: Option<Color>,
    label: Option<String>,
    semantic_key: Option<SemanticKey>,
}

impl AmountStepper {
    /// Stepper bound to `value` over `0..=f64::MAX` with step `1`.
    pub fn new(value: Signal<f64>) -> Self {
        Self {
            value,
            min: 0.0,
            max: f64::MAX,
            step: 1.0,
            format: Rc::new(|v| format!("{v:.0}")),
            caption: None,
            on_change: None,
            button_color: None,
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

    /// Increment applied by each button press (finite, `> 0`).
    pub fn step(mut self, step: f64) -> Self {
        if step.is_finite() && step > 0.0 {
            self.step = step;
        }
        self
    }

    /// Formatter for the large amount.
    pub fn format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Rc::new(f);
        self
    }

    /// Caption under the amount (e.g. remaining balance).
    pub fn caption(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.caption = Some(Rc::new(f));
        self
    }

    /// Called with the new value after every committed change.
    pub fn on_change(mut self, f: impl Fn(f64) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Background of the round buttons (defaults to `surface_control`).
    pub fn button_color(mut self, color: Color) -> Self {
        self.button_color = Some(color);
        self
    }

    /// Accessible label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Exposes the stepper as a `SpinButton` semantic node.
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    /// Whether the `−` (`dir < 0`) or `+` button can still move the value.
    pub fn can_step(&self, value: f64, dir: i32) -> bool {
        step_value(value, dir, self.step, self.min, self.max) != value
    }

    fn button(&self, glyph: &str, dir: i32, value: f64, bg: Color, fg: Color) -> WidgetNode {
        let enabled = self.can_step(value, dir);
        let on_tap: Option<Rc<dyn Fn()>> = enabled.then(|| {
            let (sig, cb) = (self.value.clone(), self.on_change.clone());
            let (step, min, max) = (self.step, self.min, self.max);
            Rc::new(move || {
                let next = step_value(sig.get_untracked(), dir, step, min, max);
                commit(&sig, cb.as_ref(), next);
            }) as Rc<dyn Fn()>
        });
        let glyph = glyph.to_string();
        let fg = if enabled { fg } else { fade(fg, 0.35) };
        Tap::node(
            move || {
                WidgetNode::container(vec![WidgetNode::text(glyph.clone()).with_style(Style {
                    font_size: Some(22.0),
                    font_weight: Some(FontWeight::Medium),
                    color: Some(fg),
                    ..Style::empty()
                })])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        main_align: FlexAlign::Center,
                        cross_align: FlexAlign::Center,
                        gap: 0.0,
                    })),
                    width: Some(TOUCH_MIN),
                    height: Some(TOUCH_MIN),
                    corner_radius: Some(TOUCH_MIN * 0.5),
                    background_color: Some(bg),
                    opacity: Some(if enabled { 1.0 } else { 0.6 }),
                    flex_shrink: Some(0.0),
                    cursor: cursor(enabled),
                    states: if enabled { press_states() } else { None },
                    ..Style::empty()
                })
            },
            on_tap,
        )
    }
}

impl Component for AmountStepper {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        ctx.set_focusable(true);
        let (sig, cb) = (self.value.clone(), self.on_change.clone());
        let (step, min, max) = (self.step, self.min, self.max);
        ctx.on_event(move |event| {
            let Event::Keyboard(k) = event else {
                return EventPropagation::Continue;
            };
            let cur = sig.get_untracked();
            let next = match k.key {
                Key::ArrowUp | Key::ArrowRight => step_value(cur, 1, step, min, max),
                Key::ArrowDown | Key::ArrowLeft => step_value(cur, -1, step, min, max),
                Key::Home => min,
                Key::End => max,
                _ => return EventPropagation::Continue,
            };
            commit(&sig, cb.as_ref(), next);
            EventPropagation::Stop
        });

        let tokens = current_theme_tokens();
        let value = step_value(self.value.get(), 0, 0.0, self.min, self.max);
        let bg = self.button_color.unwrap_or(tokens.surface_control);
        let readout = (self.format)(value);

        let mut centre = vec![WidgetNode::text(readout.clone()).with_style(Style {
            font_size: Some(40.0),
            font_weight: Some(FontWeight::Bold),
            color: Some(tokens.text_primary),
            ..Style::empty()
        })];
        if let Some(caption) = &self.caption {
            centre.push(WidgetNode::text(caption(value)).with_style(Style {
                font_size: Some(12.0),
                color: Some(tokens.text_muted),
                ..Style::empty()
            }));
        }
        let centre = WidgetNode::container(centre).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                main_align: FlexAlign::Center,
                cross_align: FlexAlign::Center,
                gap: 2.0,
            })),
            flex_grow: Some(1.0),
            ..Style::empty()
        });
        let row = vec![
            self.button("−", -1, value, bg, tokens.text_primary),
            centre,
            self.button("+", 1, value, bg, tokens.text_primary),
        ];
        let mut node = WidgetNode::container(row).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::SpaceBetween,
                cross_align: FlexAlign::Center,
                gap: 12.0,
            })),
            min_height: Some(TOUCH_MIN),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            let label = self.label.clone().unwrap_or_else(|| "Amount".into());
            node = node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::SpinButton)
                    .with_label(label)
                    .with_value(readout),
            );
        }
        node
    }
}
