//! [`QuickLedgerWidget`]: compact balance readout, concise ledger rows, and quick action.

use std::rc::Rc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{Color, FlexAlign, FontWeight, Style};
use mise_i18n::{AppLocale, I18nContext};

use crate::theme::{Spacing, active_tokens, hairline_border};

use super::MicroWidgetCard;
use crate::cards::{child_key, column, pill_button, positive, row, text_node};

/// One concise entry row inside [`QuickLedgerWidget`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerRow {
    pub label: String,
    pub amount: String,
    pub positive: bool,
}

impl LedgerRow {
    pub fn new(label: impl Into<String>, amount: impl Into<String>, positive: bool) -> Self {
        Self {
            label: label.into(),
            amount: amount.into(),
            positive,
        }
    }
}

/// Compact balance readout with recent ledger lines and an action button.
pub struct QuickLedgerWidget {
    title: String,
    balance: String,
    rows: Vec<LedgerRow>,
    i18n: I18nContext,
    action_label: Option<String>,
    on_action: Option<Rc<dyn Fn()>>,
    accent: Option<Color>,
    width: Option<f32>,
    semantic_key: Option<SemanticKey>,
}

impl QuickLedgerWidget {
    pub fn new(title: impl Into<String>, balance: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            balance: balance.into(),
            rows: Vec::new(),
            i18n: I18nContext::new(AppLocale::ZhCn),
            action_label: None,
            on_action: None,
            accent: None,
            width: None,
            semantic_key: None,
        }
    }

    pub fn rows(mut self, rows: Vec<LedgerRow>) -> Self {
        self.rows = rows;
        self
    }

    pub fn locale(mut self, i18n: &I18nContext) -> Self {
        self.i18n = i18n.clone();
        self
    }

    pub fn action(mut self, label: impl Into<String>, f: impl Fn() + 'static) -> Self {
        self.action_label = Some(label.into());
        self.on_action = Some(Rc::new(f));
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(positive(width, 200.0));
        self
    }

    pub fn semantic_key(mut self, key: SemanticKey) -> Self {
        self.semantic_key = Some(key);
        self
    }
}

impl Component for QuickLedgerWidget {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.accent_primary);
        let mut lines = vec![text_node(
            self.balance.clone(),
            26.0,
            FontWeight::Bold,
            t.text_primary,
        )];
        for r in &self.rows {
            let amt_color = if r.positive {
                t.status_success
            } else {
                t.text_primary
            };
            lines.push(
                WidgetNode::container(vec![
                    text_node(r.label.clone(), 12.0, FontWeight::Normal, t.text_muted),
                    text_node(r.amount.clone(), 12.0, FontWeight::SemiBold, amt_color),
                ])
                .with_style(Style {
                    layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::XS),
                    ..Style::empty()
                }),
            );
        }
        let body = WidgetNode::container(lines).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, 6.0),
            ..Style::empty()
        });
        let action_label = self
            .action_label
            .clone()
            .unwrap_or_else(|| self.i18n.t("widget-ledger-add"));
        let btn_sem = self
            .semantic_key
            .as_ref()
            .and_then(|k| child_key(k, "action"))
            .map(|k| {
                WidgetSemantics::new(k, SemanticRole::Button).with_label(action_label.clone())
            });
        let mut card = MicroWidgetCard::new(self.title.clone(), body)
            .icon_tag("¥")
            .accent(accent)
            .footer(pill_button(
                action_label,
                t.surface_control,
                t.text_primary,
                Some(hairline_border(t, 100)),
                self.on_action.clone(),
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
