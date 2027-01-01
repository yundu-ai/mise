//! Ingredients and concurrent timer panels for the immersive `CookSession` view.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_core::{CookingTimer, Recipe, scale_ingredients};
use mise_i18n::{FluentArgs, I18nContext};
use mise_ui::{CircularGauge, GaugeVariant};

use crate::controls::{TapPill, hairline_bottom};
use crate::icons::{MiseIcon, mise_icon_node};
use crate::state::MiseUiState;
use crate::theme::{EditorialPalette, Elevation, Material, Radius, Space, Typography};

#[allow(clippy::too_many_arguments)]
pub(super) fn build_ingredients_panel(
    sig: Signal<MiseUiState>,
    recipe: &Recipe,
    referenced: &[mise_core::IngredientLineId],
    servings: f64,
    show_all: bool,
    wide: bool,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let scaled =
        scale_ingredients(&recipe.ingredients, recipe.base_servings, servings).unwrap_or_default();
    let has_links = scaled.iter().any(|line| referenced.contains(&line.id));
    let visible: Vec<_> = scaled
        .iter()
        .filter(|line| !has_links || show_all || referenced.contains(&line.id))
        .collect();

    let mut srv_args = FluentArgs::new();
    srv_args.set("servings", servings);
    let mut header = vec![
        WidgetNode::text(i18n.t_args("cook-ingredients-strip", &srv_args))
            .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
    ];
    if has_links && scaled.len() > visible.len() || (has_links && show_all) {
        header.push(TapPill::chip_outlined(
            i18n.t(if show_all {
                "cook-hide-all-ingredients"
            } else {
                "cook-show-all-ingredients"
            }),
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            move || sig.update(|st| st.cook_show_all_ingredients = !st.cook_show_all_ingredients),
        ));
    }

    if wide {
        let count = visible.len();
        let rows: Vec<WidgetNode> = visible
            .into_iter()
            .enumerate()
            .map(|(i, ing)| {
                let qty = mise_runtime::format_ingredient_amount(
                    ing.scaled_quantity,
                    ing.unit.as_deref(),
                    ing.note.as_deref(),
                    i18n,
                );
                WidgetNode::container(vec![
                    WidgetNode::text(ing.name.clone())
                        .with_style(Typography::BODY.with_color(palette.ink_primary)),
                    WidgetNode::text(qty)
                        .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_secondary)),
                ])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        main_align: FlexAlign::SpaceBetween,
                        cross_align: FlexAlign::Center,
                        gap: Space::SM,
                    })),
                    padding: Some(Insets::new(Space::SM, 0.0, Space::SM, 0.0)),
                    border_sides: (i + 1 < count).then(|| hairline_bottom(palette)),
                    width_percent: Some(100.0),
                    ..Style::empty()
                })
            })
            .collect();
        let mut children = header;
        children.extend(rows);
        return WidgetNode::container(children).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: Space::XS,
                ..FlexLayout::default()
            })),
            background_color: Some(palette.surface),
            box_shadow: Some(Elevation::card(palette)),
            inset_shadow: Some(Material::glass_highlight(palette)),
            corner_radius: Some(Radius::XL),
            padding: Some(Insets::all(Space::LG)),
            width_percent: Some(100.0),
            ..Style::empty()
        });
    }

    let chips: Vec<WidgetNode> = visible
        .into_iter()
        .map(|ing| {
            let qty = mise_runtime::format_ingredient_amount(
                ing.scaled_quantity,
                ing.unit.as_deref(),
                ing.note.as_deref(),
                i18n,
            );
            WidgetNode::container(vec![
                WidgetNode::text(format!("{} · {qty}", ing.name))
                    .with_style(Typography::CAPTION.with_color(palette.ink_primary)),
            ])
            .with_style(Style {
                background_color: Some(palette.surface_muted),
                corner_radius: Some(Radius::PILL),
                padding: Some(Insets::new(Space::XXS, Space::SM, Space::XXS, Space::SM)),
                ..Style::empty()
            })
        })
        .collect();
    let mut children = header;
    children.push(WidgetNode::container(chips).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    }));
    WidgetNode::container(children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

pub(super) fn build_timer_row(
    sig: Signal<MiseUiState>,
    timer: &CookingTimer,
    show_return: bool,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let id = timer.id;
    let rem = timer.remaining_ms.div_ceil(1_000);
    let progress = if timer.total_duration_ms > 0 {
        (timer.remaining_ms as f32 / timer.total_duration_ms as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let time_text = format!("{:02}:{:02}", rem / 60, rem % 60);
    let gauge = WidgetNode::component(
        CircularGauge::new(progress)
            .variant(GaugeVariant::DotRingTimer)
            .size(Space::XXL + Space::MD)
            .display_value(time_text.clone())
            .accent(if rem == 0 {
                palette.accent_sage
            } else {
                palette.accent_terracotta
            })
            .secondary_accent(palette.accent_sage)
            .semantic_key(SemanticKey::new("mise/cook/timer_gauge").expect("valid key")),
    );
    let readout = WidgetNode::container(vec![
        WidgetNode::container(vec![
            gauge,
            WidgetNode::container(vec![
                WidgetNode::container(vec![
                    mise_icon_node(MiseIcon::Timer, 18.0, palette.accent_terracotta),
                    WidgetNode::text(i18n.t_one(
                        if rem == 0 {
                            "cook-timer-completed"
                        } else {
                            "cook-timer-running"
                        },
                        "label",
                        &timer.label,
                    ))
                    .with_style(Typography::CALLOUT_STRONG.with_color(palette.timer_tray_fg)),
                ])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        cross_align: FlexAlign::Center,
                        gap: Space::XS,
                        ..FlexLayout::default()
                    })),
                    ..Style::empty()
                }),
                WidgetNode::text(time_text).with_style(Style {
                    flex_shrink: Some(0.0),
                    ..Typography::TITLE_LG.with_color(palette.timer_tray_fg)
                }),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XXS,
                    ..FlexLayout::default()
                })),
                flex_grow: Some(1.0),
                ..Style::empty()
            }),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: Space::MD,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        }),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
        })),
        background_color: Some(palette.timer_tray_bg),
        border: Some(Material::glass_border(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::all(Space::MD)),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let mut actions = Vec::new();
    if show_return && timer.session_id.is_some() {
        actions.push(TapPill::cook_action(
            i18n.t("cook-timer-return"),
            palette.accent_sage,
            palette.timer_tray_fg,
            move || sig.update(|st| st.open_timer(id)),
        ));
    }
    actions.push(TapPill::cook_action(
        i18n.t(if rem == 0 {
            "cook-timer-dismiss"
        } else {
            "cook-timer-cancel"
        }),
        palette.surface_muted,
        palette.ink_primary,
        move || sig.update(|st| st.cancel_timer(id)),
    ));

    WidgetNode::container(vec![
        readout,
        WidgetNode::container(actions).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: Space::SM,
                ..FlexLayout::default()
            })),
            flex_wrap: Some(FlexWrap::Wrap),
            ..Style::empty()
        }),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
