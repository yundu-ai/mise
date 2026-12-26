//! [`DateStepperWidget`]: large date numeral with month/weekday labels and prev/next steppers.

use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{Color, FlexAlign, FontWeight, Style};
use ironside_reactivity::Signal;

use crate::theme::{Spacing, active_tokens};

use super::MicroWidgetCard;
use crate::cards::{Tap, child_key, column, positive, row, text_node};

/// Date card showing a large day numeral, weekday/month subtitle, and `‹` / `›` buttons.
pub struct DateStepperWidget {
    title: String,
    day: Signal<u32>,
    max_day: u32,
    month_label: String,
    weekdays: [String; 7],
    weekday_offset: usize,
    accent: Option<Color>,
    width: Option<f32>,
    on_change: Option<Rc<dyn Fn(u32)>>,
    semantic_key: Option<SemanticKey>,
}

impl DateStepperWidget {
    pub fn new(title: impl Into<String>, day: Signal<u32>, max_day: u32) -> Self {
        Self {
            title: title.into(),
            day,
            max_day: max_day.max(1),
            month_label: "12月".into(),
            weekdays: ["周一", "周二", "周三", "周四", "周五", "周六", "周日"].map(Into::into),
            weekday_offset: 0,
            accent: None,
            width: None,
            on_change: None,
            semantic_key: None,
        }
    }

    pub fn month_label(mut self, label: impl Into<String>) -> Self {
        self.month_label = label.into();
        self
    }

    /// Weekday index (`0..7`) corresponding to day 1 of the displayed month.
    pub fn weekday_offset(mut self, offset: usize) -> Self {
        self.weekday_offset = offset % 7;
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(positive(width, 168.0));
        self
    }

    pub fn on_change(mut self, f: impl Fn(u32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn step_btn(&self, glyph: &str, delta: i32, cur: u32, suffix: &str) -> WidgetNode {
        let t = active_tokens();
        let next = (cur as i32 + delta).clamp(1, self.max_day as i32) as u32;
        let enabled = next != cur;
        let sig = self.day.clone();
        let cb = self.on_change.clone();
        let max_day = self.max_day;
        let on_tap = enabled.then(|| {
            Rc::new(move || {
                let target = (sig.get_untracked() as i32 + delta).clamp(1, max_day as i32) as u32;
                if sig.set_if_changed(target)
                    && let Some(cb) = &cb
                {
                    cb(target);
                }
            }) as Rc<dyn Fn()>
        });
        let sem = self
            .semantic_key
            .as_ref()
            .and_then(|k| child_key(k, suffix))
            .map(|k| WidgetSemantics::new(k, SemanticRole::Button).with_label(glyph.to_string()));
        let g = glyph.to_string();
        WidgetNode::component(
            Tap::new(
                move || text_node(g.clone(), 16.0, FontWeight::Bold, t.text_primary),
                on_tap,
                Style {
                    layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                    width: Some(32.0),
                    height: Some(32.0),
                    corner_radius: Some(16.0),
                    background_color: Some(t.surface_control),
                    opacity: Some(if enabled { 1.0 } else { 0.4 }),
                    flex_shrink: Some(0.0),
                    ..Style::empty()
                },
            )
            .focusable(true)
            .semantics(sem),
        )
    }
}

impl Component for DateStepperWidget {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.accent_primary);
        let cur = self.day.get().clamp(1, self.max_day);
        let weekday = &self.weekdays[(self.weekday_offset + (cur as usize - 1)) % 7];
        let body = WidgetNode::container(vec![
            self.step_btn("‹", -1, cur, "prev"),
            WidgetNode::container(vec![
                text_node(format!("{cur}"), 34.0, FontWeight::Bold, t.text_primary),
                text_node(
                    format!("{} · {weekday}", self.month_label),
                    11.0,
                    FontWeight::Medium,
                    t.text_muted,
                ),
            ])
            .with_style(Style {
                layout: column(FlexAlign::Center, FlexAlign::Center, 2.0),
                flex_grow: Some(1.0),
                ..Style::empty()
            }),
            self.step_btn("›", 1, cur, "next"),
        ])
        .with_style(Style {
            layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::XS),
            ..Style::empty()
        });
        let mut card = MicroWidgetCard::new(self.title.clone(), body)
            .icon_tag("日")
            .accent(accent);
        if let Some(w) = self.width {
            card = card.width(w);
        }
        if let Some(k) = self.semantic_key.clone() {
            card = card.semantic_key(k);
        }
        card.into_node()
    }
}
