//! [`HabitHeatmapWidget`]: 7-day grid heatmap dot matrix micro-widget.

use ironside_core::component::{BuildContext, Component, WidgetNode};
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{Color, FlexAlign, FontWeight, Style};
use mise_i18n::{AppLocale, I18nContext, format_weekday_narrow};

use crate::theme::{active_tokens, mix_color};

use super::MicroWidgetCard;
use crate::cards::{column, positive, row, text_node};

/// Seven-column habit check-in heatmap dot matrix.
pub struct HabitHeatmapWidget {
    title: String,
    levels: Vec<u8>,
    i18n: I18nContext,
    streak: Option<String>,
    accent: Option<Color>,
    width: Option<f32>,
    semantic_key: Option<SemanticKey>,
}

impl HabitHeatmapWidget {
    /// `levels` holds intensity values (`0..=4`), rendered in 7-day rows.
    pub fn new(title: impl Into<String>, levels: Vec<u8>) -> Self {
        Self {
            title: title.into(),
            levels,
            i18n: I18nContext::new(AppLocale::ZhCn),
            streak: None,
            accent: None,
            width: None,
            semantic_key: None,
        }
    }

    pub fn locale(mut self, i18n: &I18nContext) -> Self {
        self.i18n = i18n.clone();
        self
    }

    pub fn streak(mut self, label: impl Into<String>) -> Self {
        self.streak = Some(label.into());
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

    /// Total number of dot cells rendered.
    pub fn cell_count(&self) -> usize {
        self.levels.len()
    }
}

impl Component for HabitHeatmapWidget {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let t = active_tokens();
        let accent = self.accent.unwrap_or(t.status_success);
        let locale = self.i18n.locale();
        let headers: Vec<WidgetNode> = [1, 2, 3, 4, 5, 6, 0]
            .into_iter()
            .map(|w| {
                text_node(
                    format_weekday_narrow(w, locale),
                    10.0,
                    FontWeight::Medium,
                    t.text_muted,
                )
            })
            .collect();
        let mut rows = vec![WidgetNode::container(headers).with_style(Style {
            layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, 4.0),
            ..Style::empty()
        })];
        for chunk in self.levels.chunks(7) {
            let cells: Vec<WidgetNode> = (0..7)
                .map(|i| {
                    let lv = chunk.get(i).copied().unwrap_or(0).min(4);
                    let color = if lv == 0 {
                        t.surface_control
                    } else {
                        mix_color(t.surface_control, accent, lv as f32 / 4.0)
                    };
                    WidgetNode::container(Vec::new()).with_style(Style {
                        width: Some(14.0),
                        height: Some(14.0),
                        corner_radius: Some(4.0),
                        background_color: Some(color),
                        ..Style::empty()
                    })
                })
                .collect();
            rows.push(WidgetNode::container(cells).with_style(Style {
                layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, 4.0),
                ..Style::empty()
            }));
        }
        let body = WidgetNode::container(rows).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, 5.0),
            ..Style::empty()
        });
        let mut card = MicroWidgetCard::new(self.title.clone(), body)
            .icon_tag("▤")
            .accent(accent);
        if let Some(s) = &self.streak {
            card = card.badge(s.clone());
        }
        if let Some(w) = self.width {
            card = card.width(w);
        }
        if let Some(k) = self.semantic_key.clone() {
            card = card.semantic_key(k);
        }
        card.into_node()
    }
}
