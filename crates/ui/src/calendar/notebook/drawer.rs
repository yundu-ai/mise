//! Inline weekly detail drawer rendered directly under the active week row.

use ironside_core::component::WidgetNode;
use ironside_core::style::{FlexAlign, FontWeight, Style};
use ironside_widget::ThemeTokens;
use mise_i18n::{I18nContext, format_date_short};

use crate::theme::{Motion, Radius, Spacing, pad_all, pad_xy, solid_border, with_alpha};

use super::NotebookDay;

pub(super) fn render_drawer(
    month: u32,
    day: &NotebookDay,
    summary: String,
    i18n: &I18nContext,
    t: ThemeTokens,
) -> WidgetNode {
    let mut items = vec![
        WidgetNode::container(vec![
            WidgetNode::text(format_date_short(month, day.day, i18n.locale())).with_style(
                Style::new()
                    .font_size(13.0)
                    .font_weight(FontWeight::Bold)
                    .color(t.text_title),
            ),
            WidgetNode::text(summary).with_style(Style::new().font_size(12.0).color(t.text_muted)),
        ])
        .with_style(
            Style::new()
                .flex_row()
                .main_align(FlexAlign::SpaceBetween)
                .cross_align(FlexAlign::Center)
                .gap(Spacing::XS),
        ),
    ];

    if day.events.is_empty() {
        items.push(
            WidgetNode::text(i18n.t("widget-notebook-empty-day"))
                .with_style(Style::new().font_size(12.0).color(t.text_muted)),
        );
    } else {
        for event in &day.events {
            let mut text_col = vec![
                WidgetNode::text(event.title.clone()).with_style(
                    Style::new()
                        .font_size(13.0)
                        .font_weight(FontWeight::Medium)
                        .color(t.text_primary),
                ),
            ];
            if let Some(detail) = &event.detail {
                text_col.push(
                    WidgetNode::text(detail.clone())
                        .with_style(Style::new().font_size(11.0).color(t.text_muted)),
                );
            }
            let mut row = vec![
                WidgetNode::empty().with_style(
                    Style::new()
                        .size(8.0, 8.0)
                        .radius(Radius::PILL)
                        .bg(event.accent.unwrap_or(t.accent_primary))
                        .flex_shrink(0.0),
                ),
                WidgetNode::container(text_col).with_style(
                    Style::new()
                        .flex_col()
                        .main_align(FlexAlign::Center)
                        .cross_align(FlexAlign::Start)
                        .gap(1.0)
                        .flex_grow(1.0),
                ),
            ];
            if let Some(val) = &event.value_text {
                row.push(
                    WidgetNode::text(val.clone()).with_style(
                        Style::new()
                            .font_size(12.0)
                            .font_weight(FontWeight::SemiBold)
                            .color(t.text_primary),
                    ),
                );
            }
            items.push(
                WidgetNode::container(row).with_style(
                    Style::new()
                        .flex_row()
                        .main_align(FlexAlign::Start)
                        .cross_align(FlexAlign::Center)
                        .gap(Spacing::XS)
                        .padding(pad_xy(Spacing::XS, Spacing::XXS))
                        .radius(Radius::SM)
                        .bg(t.surface_panel),
                ),
            );
        }
    }
    WidgetNode::container(items).with_style(
        Style::new()
            .flex_col()
            .main_align(FlexAlign::Start)
            .cross_align(FlexAlign::Stretch)
            .gap(Spacing::XS)
            .padding(pad_all(Spacing::SM))
            .radius(Radius::MD)
            .bg(t.surface_control)
            .border_styled(solid_border(1.0, with_alpha(t.accent_primary, 75)))
            .transition(Motion::SPRING.duration_ms, Motion::SPRING.easing),
    )
}
