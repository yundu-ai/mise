//! "买菜" (ShoppingList) screen — aisle-grouped checklist with one-tap checkmarks,
//! merged quantities, Reminders export via `MiseRuntime`, and responsive 1-2 column aisle grid.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{
    Border, BorderStyle, FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Style,
};
use ironside_reactivity::Signal;
use mise_core::{
    AdScreenContext, AisleCategory, NativeAdCard, NativeAdPlacement, NativeAdPolicy, Recipe,
    ShoppingAmountEntry, ShoppingListItem, build_shopping_list,
};
use mise_i18n::{FluentArgs, I18nContext};
use mise_runtime::{
    aisle_label, format_amount_compact, format_shopping_list_text_l10n, localize_native_ad_card,
};

use crate::adaptive::card_grid;
use crate::controls::{TapBox, TapPill, card_border, hairline_bottom};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{ControlSize, EditorialPalette, LayoutMetrics, Radius, Space, Typography};
use crate::views::native_ad_card;

pub fn shopping_list_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let items: Vec<ShoppingListItem> = if !snap.shopping_list.is_empty() {
        snap.shopping_list.clone()
    } else {
        let planned_pairs: Vec<(Recipe, f64)> = snap
            .meal_plan
            .iter()
            .filter_map(|e| {
                snap.recipes
                    .iter()
                    .find(|r| r.id == e.recipe_id)
                    .map(|r| (r.clone(), e.servings))
            })
            .collect();
        build_shopping_list(&planned_pairs, &[], 0)
    };
    let checked_count = items.iter().filter(|i| i.checked).count();
    let remaining = items.len().saturating_sub(checked_count);

    let export_chars = format_shopping_list_text_l10n(&items, &snap.i18n)
        .chars()
        .count();
    let mut summary_args = FluentArgs::new();
    summary_args.set("remaining", remaining as i64);
    summary_args.set("checked", checked_count as i64);
    let summary_row = WidgetNode::container(vec![
        WidgetNode::text(snap.i18n.t_args("shopping-summary", &summary_args))
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        TapPill::outlined(
            snap.i18n.t("shopping-export-btn"),
            palette.surface,
            palette.accent_terracotta,
            palette.divider,
            move || {
                sig.update(|st| st.export_reminders(export_chars));
            },
        ),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let mut sections = vec![summary_row];

    if items.is_empty() {
        sections.push(
            WidgetNode::container(vec![
                WidgetNode::text(snap.i18n.t("shopping-empty-title"))
                    .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                WidgetNode::text(snap.i18n.t("shopping-empty-desc"))
                    .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                TapPill::node(
                    snap.i18n.t("shopping-empty-cta"),
                    palette.accent_terracotta,
                    palette.timer_tray_fg,
                    move || sig.update(|st| st.screen = MiseScreen::MealPlan),
                ),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::SM,
                    ..FlexLayout::default()
                })),
                background_color: Some(palette.surface),
                border: Some(card_border(palette)),
                corner_radius: Some(Radius::LG),
                padding: Some(Insets::all(Space::LG)),
                width_percent: Some(100.0),
                ..Style::empty()
            }),
        );
    } else {
        let mut aisle_cards = Vec::new();
        for aisle in AisleCategory::ALL {
            let group: Vec<_> = items.iter().filter(|i| i.aisle == aisle).collect();
            if !group.is_empty() {
                aisle_cards.push(aisle_grouped_section(
                    sig, &items, aisle, &group, &snap.i18n, palette,
                ));
            }
        }
        let cols = if layout.uses_split_detail { 2 } else { 1 };
        sections.push(card_grid(aisle_cards, cols, layout.pane_gap));
    }

    if NativeAdPolicy::should_render_ad(
        snap.entitlement,
        AdScreenContext::ShoppingList,
        NativeAdPlacement::ShoppingListFooter,
    ) {
        let card = localize_native_ad_card(
            NativeAdCard::sponsored_sample(NativeAdPlacement::ShoppingListFooter),
            &snap.i18n,
        );
        sections.push(native_ad_card(&card, sig, &snap.i18n, palette));
    }

    WidgetNode::container(sections).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: layout.section_gap,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn aisle_grouped_section(
    sig: Signal<MiseUiState>,
    all_items: &[ShoppingListItem],
    aisle: AisleCategory,
    group: &[&ShoppingListItem],
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let header = WidgetNode::text(aisle_label(aisle, i18n))
        .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_secondary));

    let count = group.len();
    let rows: Vec<WidgetNode> = group
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let item_id = item.id;
            let display_name = item.ingredient_name.clone();
            let checked = item.checked;
            let amount_text = format_amounts(&item.amounts, i18n);
            let sources = collect_sources(&item.amounts, i18n);
            let is_last = idx + 1 == count;
            let fallback_list = all_items.to_vec();

            TapBox::node(
                move || {
                    let circle = WidgetNode::container(vec![
                        WidgetNode::text(if checked { "✓" } else { "" })
                            .with_style(Typography::CAPTION.with_color(palette.timer_tray_fg)),
                    ])
                    .with_style(Style {
                        layout: Some(LayoutMode::Flex(FlexLayout {
                            direction: FlexDirection::Row,
                            main_align: FlexAlign::Center,
                            cross_align: FlexAlign::Center,
                            gap: 0.0,
                        })),
                        width: Some(ControlSize::CHECKBOX_SIZE),
                        height: Some(ControlSize::CHECKBOX_SIZE),
                        corner_radius: Some(Radius::PILL),
                        background_color: Some(if checked {
                            palette.accent_sage
                        } else {
                            palette.surface
                        }),
                        border: Some(Border {
                            width: 1.5,
                            color: if checked {
                                palette.accent_sage
                            } else {
                                palette.divider
                            },
                            style: BorderStyle::Solid,
                        }),
                        flex_shrink: Some(0.0),
                        ..Style::empty()
                    });

                    let mut name_children =
                        vec![WidgetNode::text(display_name.clone()).with_style(
                            Typography::BODY.with_color(if checked {
                                palette.ink_secondary
                            } else {
                                palette.ink_primary
                            }),
                        )];
                    if !sources.is_empty() {
                        name_children.push(
                            WidgetNode::text(sources.clone())
                                .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
                        );
                    }

                    let name_col = WidgetNode::container(name_children).with_style(Style {
                        layout: Some(LayoutMode::Flex(FlexLayout {
                            direction: FlexDirection::Column,
                            cross_align: FlexAlign::Start,
                            gap: Space::XXS,
                            ..FlexLayout::default()
                        })),
                        flex_grow: Some(1.0),
                        ..Style::empty()
                    });

                    let amount = WidgetNode::text(amount_text.clone()).with_style(
                        Typography::CALLOUT_STRONG.with_color(if checked {
                            palette.ink_secondary
                        } else {
                            palette.ink_primary
                        }),
                    );

                    WidgetNode::container(vec![circle, name_col, amount]).with_style(Style {
                        layout: Some(LayoutMode::Flex(FlexLayout {
                            direction: FlexDirection::Row,
                            cross_align: FlexAlign::Center,
                            gap: Space::SM,
                            ..FlexLayout::default()
                        })),
                        width_percent: Some(100.0),
                        ..Style::empty()
                    })
                },
                Style {
                    padding: Some(Insets::new(Space::SM, Space::MD, Space::SM, Space::MD)),
                    min_height: Some(ControlSize::COOK_ACTION_HEIGHT),
                    border_sides: (!is_last).then(|| hairline_bottom(palette)),
                    width_percent: Some(100.0),
                    ..Style::empty()
                },
                move || {
                    sig.update(|st| {
                        if st.shopping_list.is_empty() {
                            st.shopping_list = fallback_list.clone();
                        }
                        st.toggle_shopping_item(item_id, !checked);
                    });
                },
            )
        })
        .collect();

    let group_box = WidgetNode::container(rows).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: 0.0,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        corner_radius: Some(Radius::LG),
        overflow: Some(Overflow::Clip),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    WidgetNode::container(vec![header, group_box]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn format_amounts(entries: &[ShoppingAmountEntry], i18n: &I18nContext) -> String {
    entries
        .iter()
        .map(|a| format_amount_compact(a, i18n))
        .collect::<Vec<_>>()
        .join(" + ")
}

fn collect_sources(entries: &[ShoppingAmountEntry], i18n: &I18nContext) -> String {
    let mut names = Vec::new();
    for entry in entries {
        for src in &entry.source_recipes {
            if !names.contains(src) {
                names.push(src.clone());
            }
        }
    }
    let sep = if i18n.is_zh() { "、" } else { ", " };
    names.join(sep)
}
