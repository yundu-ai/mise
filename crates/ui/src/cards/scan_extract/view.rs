//! View builders for the scanning viewfinder and extracted summary states of [`ScanExtractCard`].

use std::sync::Arc;

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::semantic::SemanticRole;
use ironside_core::style::{
    Color, FlexAlign, FontWeight, LayoutMode, Overflow, Position, StackLayout, Style,
};
use ironside_core::theme::ThemeTokens;

use crate::cards::{Tap, child_key, column, pill_button, row, text_node};
use crate::theme::{Radius, Spacing, hairline_border, pad_all, pad_xy, solid_border, with_alpha};

use super::{ScanExtractCard, build_scan_overlay};

fn divider(t: ThemeTokens) -> WidgetNode {
    WidgetNode::container(Vec::new()).with_style(Style {
        height: Some(1.0),
        background_color: Some(with_alpha(t.border_normal, 90)),
        ..Style::empty()
    })
}

impl ScanExtractCard {
    pub(super) fn build_scanning(&self, t: ThemeTokens, accent: Color) -> WidgetNode {
        let (view_w, view_h) = (
            self.width.unwrap_or(320.0) - Spacing::MD * 2.0,
            self.preview_height,
        );
        let flags: Vec<bool> = self.fields.iter().map(|f| f.highlight).collect();
        let box_count = self.fields.len().max(self.items.len()).max(3);
        let vg = build_scan_overlay(
            view_w,
            view_h,
            self.scan_progress,
            accent,
            box_count,
            &flags,
        );
        let pct = format!("{:.0}%", self.scan_progress * 100.0);
        let hint = self
            .scan_hint
            .clone()
            .unwrap_or_else(|| self.i18n.t("widget-scan-hint"));
        let sem = self
            .semantic_key
            .as_ref()
            .and_then(|k| child_key(k, "toggle"))
            .map(|k| {
                WidgetSemantics::new(k, SemanticRole::Button).with_label(self.i18n.t_one(
                    "widget-scan-switch-result",
                    "pct",
                    &pct,
                ))
            });

        let preview = Tap::new(
            move || {
                let graphic = WidgetNode::vector_graphic(Arc::new(vg.clone())).with_style(Style {
                    width_percent: Some(100.0),
                    height: Some(view_h),
                    ..Style::empty()
                });
                let pill = WidgetNode::container(vec![
                    text_node(hint.clone(), 12.0, FontWeight::Medium, Color::white()),
                    text_node(pct.clone(), 12.0, FontWeight::Bold, accent),
                ])
                .with_style(Style {
                    layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::XS),
                    padding: Some(pad_xy(Spacing::SM, 6.0)),
                    background_color: Some(Color::rgba(15, 23, 42, 210)),
                    corner_radius: Some(Radius::PILL),
                    ..Style::empty()
                });
                WidgetNode::container(vec![
                    graphic,
                    WidgetNode::container(vec![pill]).with_style(Style {
                        position: Some(Position::Absolute),
                        layout: column(FlexAlign::End, FlexAlign::Center, 0.0),
                        width_percent: Some(100.0),
                        height: Some(view_h),
                        padding: Some(pad_all(Spacing::SM)),
                        ..Style::empty()
                    }),
                ])
                .with_style(Style {
                    layout: Some(LayoutMode::Stack(StackLayout::default())),
                    width_percent: Some(100.0),
                    height: Some(view_h),
                    background_color: Some(Color::rgb(16, 20, 28)),
                    corner_radius: Some(Radius::MD),
                    overflow: Some(Overflow::Clip),
                    border: Some(solid_border(1.0, with_alpha(accent, 90))),
                    ..Style::empty()
                })
            },
            Some(self.toggle_cb()),
            Style {
                width_percent: Some(100.0),
                ..Style::empty()
            },
        )
        .focusable(true)
        .semantics(sem);

        let footer = WidgetNode::container(vec![
            text_node(
                self.title.clone(),
                14.0,
                FontWeight::SemiBold,
                t.text_primary,
            ),
            text_node(
                self.i18n.t("widget-scan-preview-hint"),
                12.0,
                FontWeight::Normal,
                t.text_muted,
            ),
        ])
        .with_style(Style {
            layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::XS),
            ..Style::empty()
        });
        WidgetNode::container(vec![WidgetNode::component(preview), footer]).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, Spacing::SM),
            ..Style::empty()
        })
    }

    fn build_header(&self, t: ThemeTokens, accent: Color) -> WidgetNode {
        let mut head = Vec::new();
        if let Some(glyph) = &self.glyph {
            head.push(
                WidgetNode::container(vec![text_node(
                    glyph.clone(),
                    14.0,
                    FontWeight::Medium,
                    accent,
                )])
                .with_style(Style {
                    layout: row(FlexAlign::Center, FlexAlign::Center, 0.0),
                    width: Some(32.0),
                    height: Some(32.0),
                    corner_radius: Some(16.0),
                    background_color: Some(with_alpha(accent, 34)),
                    flex_shrink: Some(0.0),
                    ..Style::empty()
                }),
            );
        }
        let mut titles = vec![text_node(
            self.title.clone(),
            15.0,
            FontWeight::SemiBold,
            t.text_primary,
        )];
        if let Some(sub) = &self.subtitle {
            titles.push(text_node(
                sub.clone(),
                11.0,
                FontWeight::Normal,
                t.text_muted,
            ));
        }
        head.push(WidgetNode::container(titles).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, 2.0),
            flex_grow: Some(1.0),
            ..Style::empty()
        }));
        if let Some(badge) = &self.badge {
            head.push(
                WidgetNode::container(vec![text_node(
                    badge.clone(),
                    11.0,
                    FontWeight::SemiBold,
                    accent,
                )])
                .with_style(Style {
                    padding: Some(pad_xy(Spacing::XS, 3.0)),
                    background_color: Some(with_alpha(accent, 32)),
                    corner_radius: Some(Radius::PILL),
                    ..Style::empty()
                }),
            );
        }
        WidgetNode::container(head).with_style(Style {
            layout: row(FlexAlign::Start, FlexAlign::Center, Spacing::SM),
            ..Style::empty()
        })
    }

    pub(super) fn build_extracted(&self, t: ThemeTokens, accent: Color) -> WidgetNode {
        let mut body = vec![self.build_header(t, accent)];
        if !self.fields.is_empty() {
            let rows = self
                .fields
                .iter()
                .map(|f| {
                    WidgetNode::container(vec![
                        text_node(f.label.clone(), 11.0, FontWeight::Normal, t.text_muted),
                        text_node(
                            f.value.clone(),
                            12.0,
                            FontWeight::Medium,
                            if f.highlight { accent } else { t.text_primary },
                        ),
                    ])
                    .with_style(Style {
                        layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::XS),
                        padding: Some(pad_xy(Spacing::XS, 4.0)),
                        background_color: f.highlight.then_some(with_alpha(accent, 28)),
                        corner_radius: Some(Radius::SM),
                        ..Style::empty()
                    })
                })
                .collect();
            body.push(divider(t));
            body.push(WidgetNode::container(rows).with_style(Style {
                layout: column(FlexAlign::Start, FlexAlign::Stretch, 4.0),
                ..Style::empty()
            }));
        }
        if !self.items.is_empty() {
            let rows = self
                .items
                .iter()
                .map(|it| {
                    let mut left = vec![text_node(
                        it.title.clone(),
                        13.0,
                        FontWeight::Medium,
                        t.text_primary,
                    )];
                    if let Some(meta) = &it.meta {
                        left.push(text_node(
                            meta.clone(),
                            11.0,
                            FontWeight::Normal,
                            t.text_muted,
                        ));
                    }
                    WidgetNode::container(vec![
                        WidgetNode::container(left).with_style(Style {
                            layout: column(FlexAlign::Start, FlexAlign::Stretch, 1.0),
                            flex_grow: Some(1.0),
                            ..Style::empty()
                        }),
                        text_node(
                            it.amount.clone(),
                            13.0,
                            FontWeight::SemiBold,
                            t.text_primary,
                        ),
                    ])
                    .with_style(Style {
                        layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::SM),
                        ..Style::empty()
                    })
                })
                .collect();
            body.push(divider(t));
            body.push(WidgetNode::container(rows).with_style(Style {
                layout: column(FlexAlign::Start, FlexAlign::Stretch, Spacing::XS),
                ..Style::empty()
            }));
        }
        if let Some(total) = &self.total_value {
            let total_label = self
                .total_label
                .clone()
                .unwrap_or_else(|| self.i18n.t("widget-scan-total"));
            body.push(divider(t));
            body.push(
                WidgetNode::container(vec![
                    text_node(total_label, 13.0, FontWeight::SemiBold, t.text_primary),
                    text_node(total.clone(), 20.0, FontWeight::Bold, t.text_primary),
                ])
                .with_style(Style {
                    layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::SM),
                    ..Style::empty()
                }),
            );
        }
        let retake_label = self
            .retake_label
            .clone()
            .unwrap_or_else(|| self.i18n.t("widget-scan-retake"));
        let confirm_label = self
            .confirm_label
            .clone()
            .unwrap_or_else(|| self.i18n.t("widget-scan-confirm"));
        let retake_sem = self
            .semantic_key
            .as_ref()
            .and_then(|k| child_key(k, "retake"))
            .map(|k| {
                WidgetSemantics::new(k, SemanticRole::Button).with_label(retake_label.clone())
            });
        let confirm_sem = self
            .semantic_key
            .as_ref()
            .and_then(|k| child_key(k, "confirm"))
            .map(|k| {
                WidgetSemantics::new(k, SemanticRole::Button).with_label(confirm_label.clone())
            });
        body.push(
            WidgetNode::container(vec![
                pill_button(
                    retake_label,
                    t.surface_control,
                    t.text_primary,
                    Some(hairline_border(t, 110)),
                    Some(self.toggle_cb()),
                    retake_sem,
                ),
                pill_button(
                    confirm_label,
                    accent,
                    t.text_on_accent,
                    None,
                    self.on_confirm.clone(),
                    confirm_sem,
                ),
            ])
            .with_style(Style {
                layout: row(FlexAlign::SpaceBetween, FlexAlign::Center, Spacing::SM),
                padding: Some(pad_xy(0.0, Spacing::XXS)),
                ..Style::empty()
            }),
        );
        WidgetNode::container(body).with_style(Style {
            layout: column(FlexAlign::Start, FlexAlign::Stretch, Spacing::SM),
            ..Style::empty()
        })
    }
}
