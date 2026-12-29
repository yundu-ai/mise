//! "今天" (MealPlan) screen — immersive photographic "今晚吃什么" Hero card with bottom scrim
//! overlay + borderless warm-stone weekly dinner schedule.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{
    FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Position, Style,
};
use ironside_reactivity::Signal;
use mise_core::{MealSlot, Recipe};
use mise_i18n::FluentArgs;

use crate::adaptive::card_grid;
use crate::controls::{PrimaryCta, TapBox, TapPill, hairline_bottom, photo_glass_badge};
use crate::icons::{MiseIcon, mise_icon_node};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Material, Radius, Space, Typography,
};

pub fn meal_plan_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let today = mise_runtime::local_day(0);
    let mut dinners = mise_runtime::dinners_on(&snap.meal_plan, &today).peekable();
    let mut cards = Vec::new();
    if dinners.peek().is_none() {
        if let Some(recipe) = snap.recipes.first() {
            cards.push(tonight_hero_card(
                sig,
                recipe,
                snap.kitchen_profile.default_servings(),
                false,
                snap,
                palette,
            ));
        }
    } else {
        for entry in dinners {
            if let Some(recipe) = snap.recipes.iter().find(|r| r.id == entry.recipe_id) {
                cards.push(tonight_hero_card(
                    sig,
                    recipe,
                    entry.servings,
                    true,
                    snap,
                    palette,
                ));
            }
        }
    }
    let weekly = weekly_grouped_list(sig, snap, palette);
    let i18n = &snap.i18n;
    let top_content = if cards.is_empty() {
        weekly
    } else {
        let cols = if layout.uses_split_detail { 2 } else { 1 };
        let tonight = card_grid(cards, 1, layout.pane_gap);
        card_grid(vec![tonight, weekly], cols, layout.pane_gap)
    };

    let item_count = snap.shopping_list.len();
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
                WidgetNode::container(vec![
                    mise_icon_node(MiseIcon::Shopping, 18.0, palette.accent_terracotta),
                    WidgetNode::text(shop_label.clone())
                        .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_primary)),
                ])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        cross_align: FlexAlign::Center,
                        gap: Space::SM,
                        ..FlexLayout::default()
                    })),
                    ..Style::empty()
                }),
                mise_icon_node(MiseIcon::ChevronRight, 18.0, palette.ink_secondary),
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
            box_shadow: Some(Elevation::card(palette)),
            corner_radius: Some(Radius::XL),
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
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let cover_id = snap
        .library_cover(recipe)
        .filter(|_| !snap.thumbnail_only(recipe));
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
    meta_args.set("servings", servings);
    let mut meta_text = i18n.t_args("meal-meta-line", &meta_args);
    if snap.illustrated(recipe) {
        meta_text.push_str(&format!(" · {}", i18n.t("cover-generated")));
    }
    let pill_label = format!("{badge_text} · {meta_text}");
    let cta_label = i18n.t("meal-start-cooking");

    TapBox::node(
        move || {
            let mut layers = Vec::new();
            if let Some(id) = cover_id {
                let image = WidgetNode::image_with_alt(id, title.clone()).with_style(Style {
                    width_percent: Some(100.0),
                    aspect_ratio: Some(4.0 / 3.0),
                    ..Style::empty()
                });

                let top_badge =
                    WidgetNode::container(vec![photo_glass_badge(pill_label.clone(), palette)])
                        .with_style(Style {
                            position: Some(Position::Absolute),
                            inset: Some(Insets {
                                top: Some(Space::MD),
                                right: Some(Space::MD),
                                bottom: None,
                                left: Some(Space::MD),
                            }),
                            z_index: Some(2),
                            ..Style::empty()
                        });

                let mut overlay_text = vec![
                    WidgetNode::text(title.clone())
                        .with_style(Typography::TITLE_LG.with_color(palette.photo_ink)),
                ];
                if let Some(sub) = &subtitle {
                    if !sub.trim().is_empty() {
                        overlay_text.push(
                            WidgetNode::text(sub.clone()).with_style(
                                Typography::CALLOUT.with_color(palette.photo_ink_muted),
                            ),
                        );
                    }
                }
                let bottom_scrim = WidgetNode::container(overlay_text).with_style(Style {
                    position: Some(Position::Absolute),
                    inset: Some(Insets {
                        top: None,
                        right: Some(0.0),
                        bottom: Some(0.0),
                        left: Some(0.0),
                    }),
                    z_index: Some(2),
                    background_gradient: Some(Material::photo_bottom_scrim()),
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        cross_align: FlexAlign::Start,
                        gap: Space::XXS,
                        ..FlexLayout::default()
                    })),
                    padding: Some(Insets::new(Space::XL, Space::MD, Space::MD, Space::MD)),
                    ..Style::empty()
                });

                layers.push(
                    WidgetNode::container(vec![image, top_badge, bottom_scrim]).with_style(Style {
                        position: Some(Position::Relative),
                        width_percent: Some(100.0),
                        aspect_ratio: Some(4.0 / 3.0),
                        overflow: Some(Overflow::Clip),
                        ..Style::empty()
                    }),
                );
            } else {
                let mut text_only = vec![
                    WidgetNode::text(pill_label.clone())
                        .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
                    WidgetNode::text(title.clone())
                        .with_style(Typography::TITLE_LG.with_color(palette.ink_primary)),
                ];
                if let Some(sub) = &subtitle {
                    if !sub.trim().is_empty() {
                        text_only.push(
                            WidgetNode::text(sub.clone())
                                .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                        );
                    }
                }
                layers.push(WidgetNode::container(text_only).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        cross_align: FlexAlign::Start,
                        gap: Space::XXS,
                        ..FlexLayout::default()
                    })),
                    padding: Some(Insets::new(Space::MD, Space::MD, 0.0, Space::MD)),
                    width_percent: Some(100.0),
                    ..Style::empty()
                }));
            }

            layers.push(
                WidgetNode::container(vec![PrimaryCta::node(
                    cta_label.clone(),
                    palette.accent_terracotta,
                    palette.timer_tray_fg,
                    move || sig.update(|st| st.start_cooking(recipe_id, servings)),
                )])
                .with_style(Style {
                    padding: Some(Insets::all(Space::MD)),
                    width_percent: Some(100.0),
                    ..Style::empty()
                }),
            );

            WidgetNode::container(layers).with_style(Style {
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
            box_shadow: Some(Elevation::card(palette)),
            inset_shadow: Some(Material::glass_highlight(palette)),
            corner_radius: Some(Radius::XL),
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
        TapPill::chip_outlined(
            i18n.t("meal-add-btn"),
            palette.surface_glass,
            palette.accent_terracotta,
            palette.glass_border,
            move || {
                sig.update(|st| {
                    st.screen = MiseScreen::Library;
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
                let day_label = entry.date.as_str();
                let slot_label = match entry.slot {
                    MealSlot::Breakfast => i18n.t("meal-slot-breakfast"),
                    MealSlot::Lunch => i18n.t("meal-slot-lunch"),
                    MealSlot::Dinner => i18n.t("meal-slot-dinner"),
                };
                let rid = entry.recipe_id;
                let id = entry.id;
                let servings = entry.servings;
                let is_last = idx + 1 == count;
                let mut row_args = FluentArgs::new();
                row_args.set("date", day_label);
                row_args.set("slot", slot_label);
                row_args.set("servings", servings);
                let meta_str = i18n.t_args("meal-row-meta", &row_args);
                let thumb_id = recipe.and_then(|r| snap.library_cover(r));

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
                                        height: Some(ControlSize::THUMB_SIZE * 0.75),
                                        corner_radius: Some(Radius::MD),
                                        flex_shrink: Some(0.0),
                                        ..Style::empty()
                                    },
                                ),
                            );
                        }
                        row_items.push(text_col);
                        row_items.push(mise_icon_node(
                            MiseIcon::ChevronRight,
                            18.0,
                            palette.ink_secondary,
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
                            st.editing_meal = Some(id);
                            st.plan_open = true;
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
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::XL),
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
