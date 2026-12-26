//! [`TrackerBarWidget`]: segmented progress check-in micro-widget (e.g. `3/8` hydration).

use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{Color, FlexAlign, FontWeight, Style};
use ironside_reactivity::Signal;

use crate::theme::{Radius, Spacing, active_tokens};

use super::MicroWidgetCard;
use crate::cards::{child_key, column, pill_button, positive, row, text_node};

/// Segmented progress bar check-in widget with a tactile `+1` button.
pub struct TrackerBarWidget {
    title: String,
    unit_label: String,
    count: Signal<u32>,
    goal: u32,
    accent: Option<Color>,
    width: Option<f32>,
    on_increment: Option<Rc<dyn Fn(u32)>>,
    semantic_key: Option<SemanticKey>,
}

impl TrackerBarWidget {
    pub fn new(title: impl Into<String>, count: Signal<u32>, goal: u32) -> Self {
        Self {
            title: title.into(),
            unit_label: String::new(),
            count,
            goal: goal.max(1),
            accent: None,
            width: None,
            on_increment: None,
            semantic_key: None,
        }
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit_label = unit.into();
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

    pub fn on_increment(mut self, f: impl Fn(u32) + 'static) -> Self {
        self.on_increment = Some(Rc::new(f));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }
}

impl Component for TrackerBarWidget {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.accent_primary);
        let cur = self.count.get().min(self.goal);
        let bars: Vec<WidgetNode> = (0..self.goal)
            .map(|i| {
                let bg = if i < cur { accent } else { t.surface_control };
                WidgetNode::container(Vec::new()).with_style(Style {
                    flex_grow: Some(1.0),
                    height: Some(14.0),
                    background_color: Some(bg),
                    corner_radius: Some(Radius::XS),
                    ..Style::empty()
                })
            })
            .collect();
        let readout = format!("{cur}/{} {}", self.goal, self.unit_label)
            .trim()
            .to_string();
        let body = WidgetNode::container(vec![
            text_node(readout, 20.0, FontWeight::Bold, t.text_primary),
            WidgetNode::container(bars).with_style(Style {
                layout: row(FlexAlign::Start, FlexAlign::Center, 4.0),
                ..Style::empty()
            }),
        ])
        .with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, Spacing::XS),
            ..Style::empty()
        });

        let sig = self.count.clone();
        let cb = self.on_increment.clone();
        let goal = self.goal;
        let can_add = cur < goal;
        let on_tap: Option<Rc<dyn Fn()>> = can_add.then(|| {
            Rc::new(move || {
                let next = (sig.get_untracked() + 1).min(goal);
                if sig.set_if_changed(next)
                    && let Some(cb) = &cb
                {
                    cb(next);
                }
            }) as Rc<dyn Fn()>
        });
        let btn_sem = self
            .semantic_key
            .as_ref()
            .and_then(|k| child_key(k, "inc"))
            .map(|k| WidgetSemantics::new(k, SemanticRole::Button).with_label("+1"));
        let mut card = MicroWidgetCard::new(self.title.clone(), body)
            .icon_tag("●")
            .accent(accent)
            .footer(pill_button(
                "+1".into(),
                if can_add { accent } else { t.disabled_bg },
                t.text_on_accent,
                None,
                on_tap,
                btn_sem,
            ));
        if let Some(w) = self.width {
            card = card.width(w);
        }
        if let Some(k) = self.semantic_key.clone() {
            card = card.semantic_key(k);
        }
        card.into_node()
    }
}
