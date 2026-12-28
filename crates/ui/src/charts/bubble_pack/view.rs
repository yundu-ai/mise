//! Vector primitive rendering, drill-down UI, and linked detail rows for [`BubblePackChart`].

use std::rc::Rc;
use std::sync::Arc;

use ironside_core::component::{BuildContext, Component, WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{
    SemanticKey, SemanticRole, VectorColor, VectorGraphicData, VectorPrimitive,
};
use ironside_core::style::{
    Color, CursorShape, FlexAlign, FlexDirection, FlexLayout, FontWeight, LayoutMode, Overflow,
    Position, StackAlign, StackLayout, Style,
};
use ironside_reactivity::Signal;
use ironside_widget::{ThemeTokens, interactive};

use crate::theme::{
    Motion, Radius, Spacing, active_tokens, hairline_border, mix_color, pad_all, pad_xy,
    soft_shadow, solid_border, with_alpha,
};

use super::layout::{pack_bubbles, resolve_level};
use super::{BubbleItem, BubblePackChart};

impl BubblePackChart {
    /// Builds vector primitives for the active hierarchy level.
    pub fn build_vector_data(
        &self,
        active_id: Option<&str>,
        tokens: ThemeTokens,
    ) -> VectorGraphicData {
        let (level, highlighted, _, level_label, _) = resolve_level(&self.items, active_id);
        let placements = pack_bubbles(level, self.width, self.height, self.padding);
        let mut primitives = Vec::with_capacity(placements.len() * 2);

        for (idx, p) in placements.iter().enumerate().filter(|(_, p)| p.r > 0.0) {
            let base = p.color.unwrap_or_else(|| palette_color(idx, tokens));
            let is_sel = highlighted == Some(p.id.as_str());
            let dimmed = highlighted.is_some() && !is_sel;
            let fill = if dimmed {
                with_alpha(mix_color(base, tokens.surface_panel, 0.58), 165)
            } else if is_sel {
                mix_color(base, Color::white(), 0.14)
            } else {
                with_alpha(base, 230)
            };
            let stroke = if is_sel {
                Color::white()
            } else {
                with_alpha(base, if dimmed { 70 } else { 140 })
            };
            primitives.push(VectorPrimitive::Circle {
                cx: p.cx,
                cy: p.cy,
                r: p.r,
                fill: Some(VectorColor::fixed(fill)),
                stroke: Some(VectorColor::fixed(stroke)),
                stroke_width: Some(if is_sel { 2.5 } else { 1.0 }),
                stroke_linecap: None,
                stroke_linejoin: None,
                label: Some(format!("bubble:{}", p.id)),
            });
            if is_sel && p.r > 8.0 {
                primitives.push(VectorPrimitive::Circle {
                    cx: p.cx,
                    cy: p.cy,
                    r: p.r + 3.0,
                    fill: None,
                    stroke: Some(VectorColor::fixed(with_alpha(base, 140))),
                    stroke_width: Some(1.5),
                    stroke_linecap: None,
                    stroke_linejoin: None,
                    label: Some(format!("halo:{}", p.id)),
                });
            }
        }
        let summary = level
            .iter()
            .map(|i| format!("{} {}", i.label, format_value(i.value)))
            .collect::<Vec<_>>()
            .join(", ");
        VectorGraphicData {
            title: level_label
                .or(self.title.as_deref())
                .unwrap_or("Bubble pack")
                .to_string(),
            description: Some(summary),
            view_box: [0.0, 0.0, self.width, self.height],
            primitives,
        }
    }

    fn build_header(
        &self,
        tokens: ThemeTokens,
        sig: &Signal<Option<String>>,
        is_drilled: bool,
        back_target: Option<String>,
        level_label: Option<&str>,
    ) -> Option<WidgetNode> {
        let mut children = Vec::new();
        if is_drilled {
            let mut back = WidgetNode::text(self.i18n.t("widget-back-chevron")).with_style(Style {
                padding: Some(pad_xy(Spacing::XS, Spacing::XXS)),
                corner_radius: Some(Radius::PILL),
                background_color: Some(tokens.surface_control),
                border: Some(hairline_border(tokens, 110)),
                color: Some(tokens.text_primary),
                font_size: Some(12.0),
                font_weight: Some(FontWeight::Medium),
                cursor: Some(CursorShape::Pointer),
                transition: Some(Motion::PRESS),
                ..Style::empty()
            });
            if let Some(key) = child_key(self.semantic_key.as_ref(), "back") {
                back = back.semantics(
                    WidgetSemantics::new(key, SemanticRole::Button)
                        .with_label(self.i18n.t("widget-back")),
                );
            }
            children.push(bind_select(back, sig, &self.on_select, back_target));
        }
        let heading = match (self.title.as_deref(), level_label) {
            (Some(t), Some(sub)) => format!("{t} · {sub}"),
            (Some(t), None) => t.to_string(),
            (None, Some(sub)) => sub.to_string(),
            (None, None) => String::new(),
        };
        if !heading.is_empty() {
            children.push(label_node(
                heading,
                14.0,
                FontWeight::SemiBold,
                tokens.text_title,
            ));
        }
        (!children.is_empty()).then(|| {
            WidgetNode::container(children).with_style(Style {
                layout: flex_mode(
                    FlexDirection::Row,
                    FlexAlign::Start,
                    FlexAlign::Center,
                    Spacing::XS,
                ),
                ..Style::empty()
            })
        })
    }

    fn build_row(
        &self,
        idx: usize,
        item: &BubbleItem,
        highlighted: Option<&str>,
        tokens: ThemeTokens,
        sig: &Signal<Option<String>>,
    ) -> WidgetNode {
        let swatch = item.color.unwrap_or_else(|| palette_color(idx, tokens));
        let is_sel = highlighted == Some(item.id.as_str());
        let mut label_col = vec![label_node(
            &item.label,
            13.0,
            FontWeight::Medium,
            tokens.text_primary,
        )];
        if let Some(sub) = &item.subtitle {
            label_col.push(label_node(sub, 11.0, FontWeight::Normal, tokens.text_muted));
        }
        let val_text = if item.children.is_empty() {
            format_value(item.value)
        } else {
            format!("{} ›", format_value(item.value))
        };
        let dot = WidgetNode::container(Vec::new()).with_style(Style {
            width: Some(10.0),
            height: Some(10.0),
            corner_radius: Some(Radius::PILL),
            background_color: Some(swatch),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        let info = WidgetNode::container(label_col).with_style(Style {
            layout: flex_mode(
                FlexDirection::Column,
                FlexAlign::Center,
                FlexAlign::Start,
                1.0,
            ),
            flex_grow: Some(1.0),
            ..Style::empty()
        });
        let mut row = WidgetNode::container(vec![
            dot,
            info,
            label_node(
                val_text,
                13.0,
                FontWeight::SemiBold,
                if is_sel { swatch } else { tokens.text_primary },
            ),
        ])
        .with_style(Style {
            layout: flex_mode(
                FlexDirection::Row,
                FlexAlign::Start,
                FlexAlign::Center,
                Spacing::XS,
            ),
            padding: Some(pad_xy(Spacing::SM, Spacing::XS)),
            corner_radius: Some(Radius::SM),
            background_color: Some(if is_sel {
                with_alpha(swatch, 34)
            } else {
                with_alpha(tokens.surface_control, 120)
            }),
            border: Some(if is_sel {
                solid_border(1.0, with_alpha(swatch, 150))
            } else {
                hairline_border(tokens, 60)
            }),
            cursor: Some(CursorShape::Pointer),
            transition: Some(Motion::PRESS),
            ..Style::empty()
        });
        if let Some(key) = child_key(
            self.semantic_key.as_ref(),
            &format!("row:{}", sanitize_segment(&item.id)),
        ) {
            row = row.semantics(
                WidgetSemantics::new(key, SemanticRole::Button)
                    .with_label(item.label.clone())
                    .with_value(format_value(item.value)),
            );
        }
        bind_select(row, sig, &self.on_select, Some(item.id.clone()))
    }
}

impl Component for BubblePackChart {
    fn build(&self, ctx: &mut BuildContext) -> WidgetNode {
        let tokens = active_tokens();
        let sig = self
            .selected
            .unwrap_or_else(|| ctx.use_state("bubble_pack.selected", || Signal::new(None)));
        let active_id = sig.get();
        let (level, highlighted, back_target, level_label, is_drilled) =
            resolve_level(&self.items, active_id.as_deref());
        let placements = pack_bubbles(level, self.width, self.height, self.padding);
        let vg = self.build_vector_data(active_id.as_deref(), tokens);
        let summary = vg.description.clone().unwrap_or_default();

        let mut canvas_children =
            vec![WidgetNode::vector_graphic(Arc::new(vg)).with_style(Style {
                width: Some(self.width),
                height: Some(self.height),
                ..Style::empty()
            })];
        for (p, item) in placements
            .iter()
            .zip(level.iter())
            .filter(|(p, _)| p.r >= 6.0)
        {
            let dimmed = highlighted.is_some() && highlighted != Some(item.id.as_str());
            let inner = if p.r >= 22.0 {
                vec![label_node(
                    &item.label,
                    (p.r * 0.24).clamp(9.0, 14.0),
                    FontWeight::SemiBold,
                    with_alpha(tokens.text_on_accent, if dimmed { 150 } else { 255 }),
                )]
            } else {
                Vec::new()
            };
            let hit = WidgetNode::container(inner).with_style(Style {
                layout: flex_mode(
                    FlexDirection::Column,
                    FlexAlign::Center,
                    FlexAlign::Center,
                    1.0,
                ),
                position: Some(Position::Absolute),
                inset: Some(Insets::new(Some(p.cy - p.r), None, None, Some(p.cx - p.r))),
                width: Some(p.r * 2.0),
                height: Some(p.r * 2.0),
                corner_radius: Some(Radius::PILL),
                overflow: Some(Overflow::Clip),
                cursor: Some(CursorShape::Pointer),
                ..Style::empty()
            });
            canvas_children.push(bind_select(
                hit,
                &sig,
                &self.on_select,
                Some(item.id.clone()),
            ));
        }
        let canvas = WidgetNode::container(canvas_children).with_style(Style {
            layout: Some(LayoutMode::Stack(StackLayout {
                align: StackAlign::TopStart,
            })),
            width: Some(self.width),
            height: Some(self.height),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });

        let mut body = Vec::new();
        if let Some(header) = self.build_header(tokens, &sig, is_drilled, back_target, level_label)
        {
            body.push(header);
        }
        body.push(canvas);
        if !level.is_empty() {
            let rows = level
                .iter()
                .enumerate()
                .map(|(i, it)| self.build_row(i, it, highlighted, tokens, &sig))
                .collect();
            body.push(WidgetNode::container(rows).with_style(Style {
                layout: flex_mode(
                    FlexDirection::Column,
                    FlexAlign::Start,
                    FlexAlign::Stretch,
                    Spacing::XXS,
                ),
                ..Style::empty()
            }));
        }
        let mut root = WidgetNode::container(body).with_style(Style {
            layout: flex_mode(
                FlexDirection::Column,
                FlexAlign::Start,
                FlexAlign::Stretch,
                Spacing::SM,
            ),
            padding: Some(pad_all(Spacing::MD)),
            background_color: Some(tokens.surface_panel),
            border: Some(hairline_border(tokens, 90)),
            corner_radius: Some(Radius::LG),
            box_shadow: Some(soft_shadow(6.0, 20.0, 26)),
            ..Style::empty()
        });
        if let Some(key) = &self.semantic_key {
            let label = self.title.clone().unwrap_or_else(|| "Bubble pack".into());
            root = root.semantics(
                WidgetSemantics::new(key.clone(), SemanticRole::Figure)
                    .with_label(label)
                    .with_value(summary),
            );
        }
        root
    }
}

fn palette_color(index: usize, tokens: ThemeTokens) -> Color {
    let p = [
        tokens.accent_primary,
        tokens.status_success,
        tokens.status_warning,
        tokens.border_focus,
        tokens.status_danger,
        mix_color(tokens.accent_primary, tokens.status_success, 0.5),
    ];
    p[index % p.len()]
}

fn sanitize_segment(raw: &str) -> String {
    let s: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect();
    if s.is_empty() || s == "." || s == ".." {
        "node".to_string()
    } else {
        s
    }
}

fn child_key(base: Option<&SemanticKey>, suffix: &str) -> Option<SemanticKey> {
    SemanticKey::new(format!("{}/{suffix}", base?.as_str())).ok()
}

fn format_value(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    if (value - value.round()).abs() < 0.01 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

fn flex_mode(
    direction: FlexDirection,
    main_align: FlexAlign,
    cross_align: FlexAlign,
    gap: f32,
) -> Option<LayoutMode> {
    Some(LayoutMode::Flex(FlexLayout {
        direction,
        main_align,
        cross_align,
        gap,
    }))
}

fn label_node(text: impl Into<String>, size: f32, weight: FontWeight, color: Color) -> WidgetNode {
    WidgetNode::text(text).with_style(Style {
        font_size: Some(size),
        font_weight: Some(weight),
        color: Some(color),
        ..Style::empty()
    })
}

fn bind_select(
    node: WidgetNode,
    sig: &Signal<Option<String>>,
    cb: &Option<Rc<dyn Fn(Option<String>)>>,
    target: Option<String>,
) -> WidgetNode {
    let (sig, cb) = (*sig, cb.clone());
    interactive(node)
        .on_click(move || {
            sig.set(target.clone());
            if let Some(f) = &cb {
                f(target.clone());
            }
        })
        .into_node()
}
