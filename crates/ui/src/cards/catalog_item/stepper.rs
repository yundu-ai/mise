//! Expanding [`QuantityStepper`] control used by [`super::CatalogItemCard`].

use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{Color, FlexAlign, FontWeight, Style};
use ironside_reactivity::Signal;
use mise_i18n::{AppLocale, I18nContext};

use crate::cards::{Tap, child_key, row, text_node};
use crate::theme::{Motion, Radius, active_tokens, pad_xy, solid_border, with_alpha};

/// Expanding quantity stepper: single `[+]` when `count == 0`, `[- | count | +]` when `count > 0`.
pub struct QuantityStepper {
    count: Signal<u32>,
    max: u32,
    i18n: I18nContext,
    accent: Option<Color>,
    on_change: Option<Rc<dyn Fn(u32)>>,
    on_add: Option<Rc<dyn Fn(u32)>>,
    semantic_key: Option<SemanticKey>,
}

impl QuantityStepper {
    pub fn new(count: Signal<u32>) -> Self {
        Self {
            count,
            max: 99,
            i18n: I18nContext::new(AppLocale::ZhCn),
            accent: None,
            on_change: None,
            on_add: None,
            semantic_key: None,
        }
    }

    pub fn locale(mut self, i18n: &I18nContext) -> Self {
        self.i18n = i18n.clone();
        self
    }
    pub fn max(mut self, max: u32) -> Self {
        self.max = max.max(1);
        self
    }
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }
    pub fn on_change(mut self, f: impl Fn(u32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
    pub(super) fn on_add_opt(mut self, f: Option<Rc<dyn Fn(u32)>>) -> Self {
        self.on_add = f;
        self
    }
    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }

    fn step_button(
        &self,
        glyph: &str,
        delta: i32,
        bg: Color,
        fg: Color,
        enabled: bool,
        suffix: &str,
    ) -> WidgetNode {
        let (sig, on_change, on_add, max) = (
            self.count,
            self.on_change.clone(),
            self.on_add.clone(),
            self.max,
        );
        let on_tap = enabled.then(|| {
            Rc::new(move || {
                let prev = sig.get_untracked();
                let next = (prev as i64 + delta as i64).clamp(0, max as i64) as u32;
                if sig.set_if_changed(next) {
                    if let Some(cb) = &on_change {
                        cb(next);
                    }
                    if next > prev
                        && let Some(cb) = &on_add
                    {
                        cb(next);
                    }
                }
            }) as Rc<dyn Fn()>
        });
        let sem = self
            .semantic_key
            .as_ref()
            .and_then(|k| child_key(k, suffix))
            .map(|k| {
                WidgetSemantics::new(k, SemanticRole::Button).with_label(if delta > 0 {
                    self.i18n.t("widget-qty-inc")
                } else {
                    self.i18n.t("widget-qty-dec")
                })
            });
        let text = glyph.to_string();
        WidgetNode::component(
            Tap::new(
                move || text_node(text.clone(), 16.0, FontWeight::Bold, fg),
                on_tap,
                Style {
                    layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                    width: Some(32.0),
                    height: Some(32.0),
                    corner_radius: Some(Radius::PILL),
                    background_color: Some(bg),
                    opacity: Some(if enabled { 1.0 } else { 0.45 }),
                    flex_shrink: Some(0.0),
                    ..Style::empty()
                },
            )
            .focusable(true)
            .semantics(sem),
        )
    }
}

impl Component for QuantityStepper {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.accent_primary);
        let cur = self.count.get().min(self.max);
        let can_inc = cur < self.max;
        let node = if cur == 0 {
            self.step_button("+", 1, accent, t.text_on_accent, can_inc, "inc")
        } else {
            WidgetNode::container(vec![
                self.step_button("−", -1, Color::transparent(), Color::white(), true, "dec"),
                text_node(format!("{cur}"), 13.0, FontWeight::Bold, Color::white()),
                self.step_button("+", 1, accent, t.text_on_accent, can_inc, "inc"),
            ])
            .with_style(Style {
                layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, 6.0),
                height: Some(36.0),
                padding: Some(pad_xy(2.0, 2.0)),
                background_color: Some(Color::rgba(255, 255, 255, 24)),
                border: Some(solid_border(1.0, with_alpha(accent, 110))),
                corner_radius: Some(Radius::PILL),
                transition: Some(Motion::SPRING),
                ..Style::empty()
            })
        };
        match &self.semantic_key {
            Some(key) => node.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::SpinButton)
                    .with_label(self.i18n.t("widget-qty-aria"))
                    .with_value(format!("{cur}")),
            ),
            None => node,
        }
    }
}
