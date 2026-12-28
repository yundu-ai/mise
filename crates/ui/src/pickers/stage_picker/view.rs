//! Stage vector silhouette generation and [`StagePicker`] view rendering.

use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::semantic::{
    SemanticKey, SemanticRole, SemanticState, StrokeLineCap, StrokeLineJoin, VectorColor,
    VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{Color, CursorShape, FlexAlign, FontWeight, Style};
use ironside_widget::ThemeTokens;

use crate::theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, mix_color, pad_all, pad_xy,
    soft_shadow, solid_border, with_alpha,
};

use super::stepper::{AmountStepper, TapTarget};
use super::{StagePicker, StageVariant};

/// Generates a stylized vector silhouette for the centred showcase stage.
pub fn build_stage_vector(
    variant: &StageVariant,
    opened: bool,
    tokens: ThemeTokens,
) -> VectorGraphicData {
    let accent = variant.accent.unwrap_or(tokens.accent_primary);
    let soft = mix_color(
        tokens.surface_panel,
        accent,
        if opened { 0.34 } else { 0.18 },
    );
    let lift = if opened { -8.0 } else { 0.0 };
    let mut primitives = vec![
        VectorPrimitive::Circle {
            cx: 110.0,
            cy: 74.0,
            r: if opened { 60.0 } else { 52.0 },
            fill: Some(VectorColor::fixed(soft)),
            stroke: Some(VectorColor::fixed(with_alpha(
                accent,
                if opened { 140 } else { 80 },
            ))),
            stroke_width: Some(1.5),
            stroke_linecap: None,
            stroke_linejoin: None,
            label: Some("stage_halo".into()),
        },
        VectorPrimitive::Ellipse {
            cx: 110.0,
            cy: 126.0,
            rx: 56.0,
            ry: 9.0,
            fill: Some(VectorColor::fixed(with_alpha(Color::black(), 28))),
            stroke: None,
            stroke_width: None,
            stroke_linecap: None,
            stroke_linejoin: None,
            label: Some("stage_shadow".into()),
        },
    ];
    if variant.id.contains("plane") {
        primitives.push(VectorPrimitive::Polygon {
            points: vec![
                [56.0, 76.0 + lift],
                [164.0, 44.0 + lift],
                [122.0, 108.0 + lift],
                [108.0, 82.0 + lift],
            ],
            fill: Some(VectorColor::fixed(accent)),
            stroke: Some(VectorColor::fixed(tokens.text_on_accent)),
            stroke_width: Some(1.5),
            stroke_linecap: Some(StrokeLineCap::Round),
            stroke_linejoin: Some(StrokeLineJoin::Round),
            label: Some("plane_body".into()),
        });
    } else if variant.id.contains("envelope") || variant.id.contains("card") {
        primitives.push(VectorPrimitive::Rect {
            x: 62.0,
            y: 52.0 + lift,
            width: 96.0,
            height: 60.0,
            rx: Some(10.0),
            ry: Some(10.0),
            fill: Some(VectorColor::fixed(accent)),
            stroke: Some(VectorColor::fixed(tokens.text_on_accent)),
            stroke_width: Some(1.5),
            stroke_linecap: None,
            stroke_linejoin: None,
            label: Some("envelope_body".into()),
        });
        primitives.push(VectorPrimitive::Polyline {
            points: vec![
                [66.0, 56.0 + lift],
                [110.0, if opened { 28.0 } else { 86.0 + lift }],
                [154.0, 56.0 + lift],
            ],
            fill: None,
            stroke: Some(VectorColor::fixed(tokens.text_on_accent)),
            stroke_width: Some(2.0),
            stroke_linecap: Some(StrokeLineCap::Round),
            stroke_linejoin: Some(StrokeLineJoin::Round),
            label: Some("envelope_flap".into()),
        });
    } else {
        primitives.push(VectorPrimitive::Polygon {
            points: vec![
                [110.0, 34.0 + lift],
                [150.0, 74.0 + lift],
                [110.0, 114.0 + lift],
                [70.0, 74.0 + lift],
            ],
            fill: Some(VectorColor::fixed(accent)),
            stroke: Some(VectorColor::fixed(tokens.text_on_accent)),
            stroke_width: Some(1.5),
            stroke_linecap: Some(StrokeLineCap::Round),
            stroke_linejoin: Some(StrokeLineJoin::Round),
            label: Some("emblem".into()),
        });
    }
    VectorGraphicData {
        title: variant.label.clone(),
        description: variant.model_asset.clone(),
        view_box: [0.0, 0.0, 220.0, 148.0],
        primitives,
    }
}

impl Component for StagePicker {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        let tokens = active_tokens();
        let active_idx = self
            .selected
            .get()
            .min(self.variants.len().saturating_sub(1));
        let opened = self.opened.get();
        let active_variant = self.variants.get(active_idx).cloned();
        let accent = active_variant
            .as_ref()
            .and_then(|v| v.accent)
            .unwrap_or(tokens.accent_primary);

        let fmt = Rc::clone(&self.formatter);
        let mut stepper = AmountStepper::new(self.value)
            .range(self.min, self.max)
            .step(self.step)
            .formatter(move |v| fmt(v));
        if let Some(sub) = &self.subtitle {
            let sub = Rc::clone(sub);
            stepper = stepper.subtitle_formatter(move |v| sub(v));
        }

        let mut stage_children = Vec::new();
        if let Some(variant) = &active_variant {
            stage_children.push(
                WidgetNode::vector_graphic(Arc::new(build_stage_vector(variant, opened, tokens)))
                    .with_style(Style::new().size(220.0, 148.0)),
            );
            let status_text = if opened {
                self.i18n.t("widget-stage-opened")
            } else {
                self.i18n.t("widget-stage-preview")
            };
            let mut badges = vec![
                WidgetNode::text(status_text).with_style(
                    Style::new()
                        .font_size(11.0)
                        .font_weight(FontWeight::SemiBold)
                        .color(accent),
                ),
            ];
            if let Some(asset) = &variant.model_asset {
                let short = asset.rsplit('/').next().unwrap_or(asset.as_str());
                badges.push(
                    WidgetNode::text(format!("3D · {short}"))
                        .with_style(Style::new().font_size(11.0).color(tokens.text_muted)),
                );
            }
            stage_children.push(
                WidgetNode::container(badges).with_style(
                    Style::new()
                        .flex_row()
                        .main_align(FlexAlign::Center)
                        .cross_align(FlexAlign::Center)
                        .gap(Spacing::XS)
                        .padding(pad_xy(Spacing::SM, Spacing::XXS))
                        .radius(Radius::PILL)
                        .bg(with_alpha(accent, 22)),
                ),
            );
        }
        let stage = WidgetNode::container(stage_children).with_style(
            Style::new()
                .flex_col()
                .main_align(FlexAlign::Center)
                .cross_align(FlexAlign::Center)
                .gap(Spacing::XS)
                .width_percent(100.0)
                .min_height(196.0)
                .padding(pad_all(Spacing::MD))
                .radius(Radius::XL)
                .bg(tokens.surface_panel)
                .border_styled(solid_border(1.0, with_alpha(accent, 65)))
                .shadow(soft_shadow(8.0, 24.0, 18))
                .transition(Motion::SPRING.duration_ms, Motion::SPRING.easing),
        );

        let cards: Vec<WidgetNode> = self
            .variants
            .iter()
            .enumerate()
            .map(|(idx, variant)| {
                let is_sel = idx == active_idx;
                let c_accent = variant.accent.unwrap_or(tokens.accent_primary);
                let (sel_sig, open_sig, label, subtitle) = (
                    self.selected,
                    self.opened,
                    variant.label.clone(),
                    variant.subtitle.clone(),
                );
                let mut card =
                    TapTarget::node(
                        move || {
                            let mut parts = vec![
                                WidgetNode::text(label.clone()).with_style(
                                    Style::new()
                                        .font_size(13.0)
                                        .font_weight(if is_sel {
                                            FontWeight::SemiBold
                                        } else {
                                            FontWeight::Medium
                                        })
                                        .color(if is_sel {
                                            tokens.text_title
                                        } else {
                                            tokens.text_primary
                                        }),
                                ),
                            ];
                            if let Some(sub) = &subtitle {
                                parts.push(WidgetNode::text(sub.clone()).with_style(
                                    Style::new().font_size(11.0).color(tokens.text_muted),
                                ));
                            }
                            WidgetNode::container(parts).with_style(
                                Style::new()
                                    .flex_col()
                                    .main_align(FlexAlign::Center)
                                    .cross_align(FlexAlign::Start)
                                    .gap(2.0)
                                    .padding(pad_xy(Spacing::SM, Spacing::XS))
                                    .radius(Radius::MD)
                                    .bg(if is_sel {
                                        with_alpha(c_accent, 26)
                                    } else {
                                        tokens.surface_control
                                    })
                                    .border_styled(if is_sel {
                                        solid_border(1.5, c_accent)
                                    } else {
                                        hairline_border(tokens, 50)
                                    })
                                    .cursor(CursorShape::Pointer)
                                    .transition(Motion::PRESS.duration_ms, Motion::PRESS.easing)
                                    .on_press(Style::new().opacity(0.76))
                                    .flex_shrink(0.0),
                            )
                        },
                        Some(Rc::new(move || {
                            if sel_sig.set_if_changed(idx) {
                                open_sig.set(false);
                            }
                        })),
                    );
                if let Some(parent) = &self.semantic_key {
                    if let Ok(key) = SemanticKey::new(format!("{}/variant-{idx}", parent.as_str()))
                    {
                        card = card.semantics(
                            WidgetSemantics::new(key, SemanticRole::Button)
                                .with_label(variant.label.clone())
                                .with_state(SemanticState {
                                    selected: is_sel,
                                    ..SemanticState::default()
                                }),
                        );
                    }
                }
                card
            })
            .collect();

        let strip = WidgetNode::container(cards).with_style(
            Style::new()
                .flex_row()
                .main_align(FlexAlign::Start)
                .cross_align(FlexAlign::Stretch)
                .gap(Spacing::XS)
                .width_percent(100.0),
        );
        let btn_text = if opened {
            self.opened_label
                .clone()
                .unwrap_or_else(|| self.i18n.t("widget-stage-opened-collapse"))
        } else {
            self.submit_label
                .clone()
                .unwrap_or_else(|| self.i18n.t("widget-stage-open"))
        };
        let (open_sig, val_sig, cb) = (self.opened, self.value, self.on_submit.clone());
        let submit_btn = TapTarget::node(
            move || {
                WidgetNode::container(vec![
                    WidgetNode::text(btn_text.clone()).with_style(
                        Style::new()
                            .font_size(15.0)
                            .font_weight(FontWeight::SemiBold)
                            .color(tokens.text_on_accent),
                    ),
                ])
                .with_style(
                    Style::new()
                        .flex_row()
                        .main_align(FlexAlign::Center)
                        .cross_align(FlexAlign::Center)
                        .width_percent(100.0)
                        .height(46.0)
                        .radius(Radius::PILL)
                        .bg(accent)
                        .cursor(CursorShape::Pointer)
                        .transition(Motion::SPRING.duration_ms, Motion::SPRING.easing)
                        .on_press(Style::new().opacity(0.76)),
                )
            },
            Some(Rc::new(move || {
                let next_opened = !open_sig.get_untracked();
                open_sig.set(next_opened);
                if let (Some(f), Some(v)) = (&cb, &active_variant) {
                    f(active_idx, v, val_sig.get_untracked(), next_opened);
                }
            })),
        );

        let mut root = WidgetNode::container(vec![
            WidgetNode::component(stepper),
            stage,
            strip,
            submit_btn,
        ])
        .with_style(
            Style::new()
                .flex_col()
                .main_align(FlexAlign::Start)
                .cross_align(FlexAlign::Stretch)
                .gap(Spacing::MD)
                .width_percent(100.0),
        );
        if let Some(key) = &self.semantic_key {
            root = root.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Region)
                    .with_label("Stage picker")
                    .with_state(SemanticState {
                        expanded: Some(opened),
                        ..SemanticState::default()
                    }),
            );
        }
        root
    }
}
