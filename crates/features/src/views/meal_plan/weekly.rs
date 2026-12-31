//! Compact vertical schedule list (iPhone) and horizontal multi-day dinner board (Mac / iPad).

use std::collections::BTreeSet;

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Style};
use ironside_reactivity::Signal;
use mise_core::MealSlot;
use mise_i18n::FluentArgs;

use crate::adaptive::card_grid;
use crate::controls::{TapBox, TapPill, hairline_bottom};
use crate::icons::{MiseIcon, mise_icon_node};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography,
};

pub(super) fn horizontal_board(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let mut dates: BTreeSet<String> = snap.meal_plan.iter().map(|e| e.date.clone()).collect();
    for offset in 0..5 {
        dates.insert(mise_runtime::local_day(offset));
    }
    let ordered_dates: Vec<String> = dates.into_iter().take(7).collect();

    let day_cards: Vec<WidgetNode> = ordered_dates
        .into_iter()
        .map(|day| {
            let entries: Vec<_> = snap.meal_plan.iter().filter(|e| e.date == day).collect();
            let mut body = vec![
                WidgetNode::text(day.clone())
                    .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
            ];
            if entries.is_empty() {
                body.push(
                    WidgetNode::text(i18n.t("meal-day-empty"))
                        .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                );
                body.push(TapPill::chip_outlined(
                    i18n.t("meal-add-btn"),
                    palette.surface_muted,
                    palette.ink_primary,
                    palette.divider,
                    move || sig.update(|st| st.screen = MiseScreen::Library),
                ));
            } else {
                for entry in entries {
                    let recipe = snap.recipes.iter().find(|r| r.id == entry.recipe_id);
                    let title = recipe
                        .map(|r| r.title.clone())
                        .unwrap_or_else(|| i18n.t("meal-untitled-recipe"));
                    let thumb = recipe.and_then(|r| snap.library_cover(r));
                    let rid = entry.recipe_id;
                    let eid = entry.id;
                    let servings = entry.servings;
                    let date_copy = entry.date.clone();

                    let mut meta_args = FluentArgs::new();
                    let duration = recipe
                        .and_then(|r| r.total_duration_secs)
                        .map(|s| {
                            let mut a = FluentArgs::new();
                            a.set("mins", (s / 60).max(1) as i64);
                            i18n.t_args("meal-duration-approx", &a)
                        })
                        .unwrap_or_else(|| i18n.t("meal-duration-quick"));
                    meta_args.set("duration", duration);
                    meta_args.set("servings", servings);
                    let meta = i18n.t_args("meal-meta-line", &meta_args);

                    let dish_card =
                        TapBox::node(
                            move || {
                                let mut items = Vec::new();
                                if let Some(img) = thumb {
                                    items.push(
                                        WidgetNode::image_with_alt(img, title.clone()).with_style(
                                            Style {
                                                width_percent: Some(100.0),
                                                aspect_ratio: Some(4.0 / 3.0),
                                                corner_radius: Some(Radius::MD),
                                                ..Style::empty()
                                            },
                                        ),
                                    );
                                }
                                items.push(WidgetNode::text(title.clone()).with_style(
                                    Typography::TITLE_SM.with_color(palette.ink_primary),
                                ));
                                items.push(WidgetNode::text(meta.clone()).with_style(
                                    Typography::CAPTION.with_color(palette.ink_secondary),
                                ));
                                WidgetNode::container(items).with_style(Style {
                                    layout: Some(LayoutMode::Flex(FlexLayout {
                                        direction: FlexDirection::Column,
                                        cross_align: FlexAlign::Start,
                                        gap: Space::XXS,
                                        ..FlexLayout::default()
                                    })),
                                    width_percent: Some(100.0),
                                    ..Style::empty()
                                })
                            },
                            Style {
                                width_percent: Some(100.0),
                                ..Style::empty()
                            },
                            move || {
                                sig.update(|st| {
                                    st.select_recipe(rid);
                                    st.editing_meal = Some(eid);
                                    st.plan_open = true;
                                    st.detail_servings = servings;
                                    st.screen = MiseScreen::RecipeDetail;
                                });
                            },
                        );

                    let dec_date = date_copy.clone();
                    let inc_date = date_copy;
                    let stepper = WidgetNode::container(vec![
                        TapPill::chip_outlined(
                            "-",
                            palette.surface_muted,
                            palette.ink_primary,
                            palette.divider,
                            move || {
                                let next = (servings - 1.0).max(1.0);
                                if (next - servings).abs() > f64::EPSILON {
                                    sig.update(|st| {
                                        st.revise_meal_servings(eid, &dec_date, rid, next);
                                    });
                                }
                            },
                        ),
                        TapPill::chip_outlined(
                            "+",
                            palette.surface_muted,
                            palette.ink_primary,
                            palette.divider,
                            move || {
                                let next = (servings + 1.0).min(24.0);
                                sig.update(|st| {
                                    st.revise_meal_servings(eid, &inc_date, rid, next);
                                });
                            },
                        ),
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

                    body.push(dish_card);
                    body.push(stepper);
                }
            }
            WidgetNode::container(body).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::SM,
                    ..FlexLayout::default()
                })),
                background_color: Some(palette.surface),
                box_shadow: Some(Elevation::card(palette)),
                corner_radius: Some(Radius::XL),
                padding: Some(Insets::all(Space::MD)),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        })
        .collect();

    let cols = if layout.viewport_width >= 1100.0 {
        4
    } else if layout.viewport_width >= 840.0 {
        3
    } else {
        2
    };

    let header = WidgetNode::container(vec![
        WidgetNode::text(i18n.t("meal-weekly-heading"))
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
    ])
    .with_style(Style {
        width_percent: Some(100.0),
        ..Style::empty()
    });

    WidgetNode::container(vec![header, card_grid(day_cards, cols, Space::SM)]).with_style(Style {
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

pub(super) fn compact_list(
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
            move || sig.update(|st| st.screen = MiseScreen::Library),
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
                row_args.set("date", entry.date.as_str());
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
