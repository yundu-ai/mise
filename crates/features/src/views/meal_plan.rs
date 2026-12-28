//! "今天" (MealPlan) screen — editorial "今晚吃什么" Hero photo card + weekly dinner schedule.
//! Adapts from stacked phone layout (Compact) to balanced two-column layout on Desktop & iPad.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Style};
use ironside_reactivity::Signal;
use mise_core::{MealSlot, Recipe, build_shopping_list};
use mise_i18n::{FluentArgs, I18nContext};

use crate::adaptive::card_grid;
use crate::controls::{PrimaryCta, TapBox, TapPill, card_border, hairline_bottom};
use crate::media::cover_image_for_recipe;
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography,
};

pub fn meal_plan_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let tonight_entry = snap.meal_plan.first();
    let tonight_recipe: Option<&Recipe> = tonight_entry
        .and_then(|e| snap.recipes.iter().find(|r| r.id == e.recipe_id))
        .or_else(|| snap.recipes.first());

    let weekly = weekly_grouped_list(sig, snap, palette);

    let i18n = &snap.i18n;
    let top_content = if let Some(recipe) = tonight_recipe {
        let servings = tonight_entry
            .map(|e| e.servings)
            .unwrap_or_else(|| snap.kitchen_profile.default_servings());
        let hero = tonight_hero_card(
            sig,
            recipe,
            servings,
            tonight_entry.is_some(),
            i18n,
            palette,
        );
        let cols = if layout.uses_split_detail { 2 } else { 1 };
        card_grid(vec![hero, weekly], cols, layout.pane_gap)
    } else {
        weekly
    };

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
    let item_count = build_shopping_list(&planned_pairs, &[], 0).len();
    let shop_label = if item_count > 0 {
        i18n.t_count("meal-view-shopping", item_count as i64)
    } else {
        i18n.t("meal-pick-recipes")
    };
    let target_screen = if item_count > 0 {
        MiseScreen::Shopping
    } else {
        MiseScreen::Library
    };

    let shopping_link = TapBox::node(
        move || {
            WidgetNode::container(vec![
                WidgetNode::text(shop_label.clone())
                    .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_primary)),
                WidgetNode::text("›")
                    .with_style(Typography::TITLE_MD.with_color(palette.ink_secondary)),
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
            })
        },
        Style {
            background_color: Some(palette.surface),
            border: Some(card_border(palette)),
            corner_radius: Some(Radius::LG),
            padding: Some(Insets::all(Space::MD)),
            width_percent: Some(100.0),
            ..Style::empty()
        },
        move || sig.update(|st| st.screen = target_screen),
    );

    WidgetNode::container(vec![top_content, shopping_link]).with_style(Style {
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

fn tonight_hero_card(
    sig: Signal<MiseUiState>,
    recipe: &Recipe,
    servings: f64,
    is_planned: bool,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let cover_id = cover_image_for_recipe(recipe);
    let recipe_id = recipe.id;
    let title = recipe.title.clone();
    let subtitle = recipe.subtitle.clone();
    let duration_label = recipe
        .total_duration_secs
        .map(|s| {
            let mut args = FluentArgs::new();
            args.set("mins", (s / 60).max(1) as i64);
            i18n.t_args("meal-duration-approx", &args)
        })
        .unwrap_or_else(|| i18n.t("meal-duration-quick"));
    let badge_text = if is_planned {
        i18n.t("meal-tonight-badge")
    } else {
        i18n.t("meal-tonight-badge-pick")
    };
    let mut meta_args = FluentArgs::new();
    meta_args.set("duration", duration_label);
    meta_args.set("servings", servings.round().max(1.0) as i64);
    let meta_text = i18n.t_args("meal-meta-line", &meta_args);
    let cta_label = i18n.t("meal-start-cooking");

    TapBox::node(
        move || {
            let cover = WidgetNode::image_with_alt(cover_id, title.clone()).with_style(Style {
                width_percent: Some(100.0),
                height: Some(ControlSize::HERO_IMAGE_HEIGHT),
                ..Style::empty()
            });

            let top_meta = WidgetNode::container(vec![
                WidgetNode::container(vec![
                    WidgetNode::text(badge_text.clone())
                        .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
                ])
                .with_style(Style {
                    background_color: Some(palette.surface_muted),
                    corner_radius: Some(Radius::XS),
                    padding: Some(Insets::new(Space::XXS, Space::XS, Space::XXS, Space::XS)),
                    ..Style::empty()
                }),
                WidgetNode::text(meta_text.clone())
                    .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    cross_align: FlexAlign::Center,
                    gap: Space::XS,
                    ..FlexLayout::default()
                })),
                ..Style::empty()
            });

            let mut body_children = vec![
                top_meta,
                WidgetNode::text(title.clone())
                    .with_style(Typography::TITLE_LG.with_color(palette.ink_primary)),
            ];
            if let Some(sub) = &subtitle {
                if !sub.trim().is_empty() {
                    body_children.push(
                        WidgetNode::text(sub.clone())
                            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                    );
                }
            }

            body_children.push(PrimaryCta::node(
                cta_label.clone(),
                palette.accent_terracotta,
                palette.timer_tray_fg,
                move || sig.update(|st| st.start_cooking(recipe_id, servings)),
            ));

            let info_block = WidgetNode::container(body_children).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::SM,
                    ..FlexLayout::default()
                })),
                padding: Some(Insets::all(Space::MD)),
                width_percent: Some(100.0),
                ..Style::empty()
            });

            WidgetNode::container(vec![cover, info_block]).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Stretch,
                    gap: 0.0,
                    ..FlexLayout::default()
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        },
        Style {
            background_color: Some(palette.surface),
            border: Some(card_border(palette)),
            box_shadow: Some(Elevation::card(palette)),
            corner_radius: Some(Radius::LG),
            overflow: Some(Overflow::Clip),
            width_percent: Some(100.0),
            ..Style::empty()
        },
        move || {
            sig.update(|st| {
                st.select_recipe(recipe_id);
                st.detail_servings = servings;
                st.screen = MiseScreen::RecipeDetail;
            });
        },
    )
}

fn weekly_grouped_list(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let section_header = WidgetNode::container(vec![
        WidgetNode::text(i18n.t("meal-weekly-heading"))
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        TapPill::outlined(
            i18n.t("meal-add-btn"),
            palette.surface,
            palette.accent_terracotta,
            palette.divider,
            move || {
                sig.update(|st| {
                    if let Some(next_id) = st
                        .recipes
                        .get(st.meal_plan.len() % st.recipes.len().max(1))
                        .map(|r| r.id)
                    {
                        let servings = st.kitchen_profile.default_servings();
                        let day = 28 + (st.meal_plan.len() % 4);
                        let date = format!("2026-12-{day:02}");
                        st.add_meal_plan(&date, MealSlot::Dinner, next_id, servings);
                    }
                });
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

    let rows: Vec<WidgetNode> = if snap.meal_plan.is_empty() {
        vec![
            WidgetNode::container(vec![
                WidgetNode::text(i18n.t("meal-empty-title"))
                    .with_style(Typography::BODY.with_color(palette.ink_secondary)),
                WidgetNode::text(i18n.t("meal-empty-desc"))
                    .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XXS,
                    ..FlexLayout::default()
                })),
                padding: Some(Insets::all(Space::MD)),
                ..Style::empty()
            }),
        ]
    } else {
        let count = snap.meal_plan.len();
        snap.meal_plan
            .iter()
            .enumerate()
            .map(|(idx, entry)| {
                let recipe = snap.recipes.iter().find(|r| r.id == entry.recipe_id);
                let title_str = recipe
                    .map(|r| r.title.clone())
                    .unwrap_or_else(|| i18n.t("meal-untitled-recipe"));
                let day_label = entry.date.get(5..).unwrap_or(entry.date.as_str());
                let slot_label = match entry.slot {
                    MealSlot::Breakfast => i18n.t("meal-slot-breakfast"),
                    MealSlot::Lunch => i18n.t("meal-slot-lunch"),
                    MealSlot::Dinner => i18n.t("meal-slot-dinner"),
                };
                let rid = entry.recipe_id;
                let servings = entry.servings;
                let is_last = idx + 1 == count;
                let mut row_args = FluentArgs::new();
                row_args.set("date", day_label);
                row_args.set("slot", slot_label);
                row_args.set("servings", servings.round().max(1.0) as i64);
                let meta_str = i18n.t_args("meal-row-meta", &row_args);
                let thumb_id = recipe.map(cover_image_for_recipe);

                TapBox::node(
                    move || {
                        let text_col = WidgetNode::container(vec![
                            WidgetNode::text(title_str.clone())
                                .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                            WidgetNode::text(meta_str.clone())
                                .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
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
                        });

                        let mut row_items = Vec::new();
                        if let Some(img_id) = thumb_id {
                            row_items.push(
                                WidgetNode::image_with_alt(img_id, title_str.clone()).with_style(
                                    Style {
                                        width: Some(ControlSize::THUMB_SIZE),
                                        height: Some(ControlSize::THUMB_SIZE),
                                        corner_radius: Some(Radius::SM),
                                        flex_shrink: Some(0.0),
                                        ..Style::empty()
                                    },
                                ),
                            );
                        }
                        row_items.push(text_col);
                        row_items
                            .push(WidgetNode::text("›").with_style(
                                Typography::TITLE_MD.with_color(palette.ink_secondary),
                            ));

                        WidgetNode::container(row_items).with_style(Style {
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
                        padding: Some(Insets::all(Space::SM)),
                        border_sides: (!is_last).then(|| hairline_bottom(palette)),
                        width_percent: Some(100.0),
                        ..Style::empty()
                    },
                    move || {
                        sig.update(|st| {
                            st.select_recipe(rid);
                            st.detail_servings = servings;
                            st.screen = MiseScreen::RecipeDetail;
                        });
                    },
                )
            })
            .collect()
    };

    let list_card = WidgetNode::container(rows).with_style(Style {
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

    WidgetNode::container(vec![section_header, list_card]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
