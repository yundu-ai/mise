//! Borderless elevated recipe cards and compact Master-Detail rows for the Library view.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{
    FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Position, Style,
};
use ironside_reactivity::Signal;
use mise_core::{MealSlot, Recipe};
use mise_i18n::{FluentArgs, I18nContext};

use crate::controls::{TapBox, TapPill, photo_glass_badge};

use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{ControlSize, EditorialPalette, Elevation, Material, Radius, Space, Typography};

pub(super) fn editorial_recipe_card(
    sig: Signal<MiseUiState>,
    recipe: &Recipe,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let recipe_id = recipe.id;
    let i18n = &snap.i18n;
    let cover_id = snap.library_cover(recipe);
    let thumbnail = snap.thumbnail_only(recipe);
    let reserve_cover = cfg!(target_os = "ios")
        && snap.layout_metrics().is_compact()
        && snap.cover_key(recipe).is_some();
    let duration_label = recipe
        .total_duration_secs
        .map(|s| {
            let mut args = FluentArgs::new();
            args.set("mins", (s / 60).max(1) as i64);
            i18n.t_args("library-duration-mins", &args)
        })
        .unwrap_or_else(|| i18n.t("meal-duration-quick"));
    let mut meta_args = FluentArgs::new();
    meta_args.set("duration", duration_label);
    meta_args.set("servings", recipe.base_servings);
    let mut meta = i18n.t_args("library-card-meta", &meta_args);
    if snap.illustrated(recipe) {
        meta.push_str(&format!(" · {}", i18n.t("cover-generated")));
    }
    let quick_tonight_label = i18n.t("library-quick-tonight");
    let title = recipe.title.clone();
    let subtitle = recipe.subtitle.clone();

    TapBox::node(
        move || {
            if thumbnail {
                let thumb = cover_id.map(|id| {
                    WidgetNode::image_with_alt(id, title.clone()).with_style(Style {
                        background_color: Some(palette.surface_muted),
                        width: Some(80.0),
                        height: Some(60.0),
                        flex_shrink: Some(0.0),
                        corner_radius: Some(Radius::MD),
                        aspect_ratio: Some(4.0 / 3.0),
                        ..Style::empty()
                    })
                });
                let mut text_children = vec![
                    WidgetNode::text(title.clone())
                        .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                ];
                if let Some(sub) = &subtitle {
                    if !sub.trim().is_empty() {
                        text_children.push(
                            WidgetNode::text(sub.clone())
                                .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                        );
                    }
                }
                text_children.push(
                    WidgetNode::text(meta.clone())
                        .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
                );
                let text_col = WidgetNode::container(text_children).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        cross_align: FlexAlign::Start,
                        gap: Space::XXS,
                        ..FlexLayout::default()
                    })),
                    flex_grow: Some(1.0),
                    ..Style::empty()
                });
                let quick = TapPill::chip_outlined(
                    quick_tonight_label.clone(),
                    palette.surface_muted,
                    palette.accent_terracotta,
                    palette.glass_border,
                    move || {
                        sig.update(|st| {
                            let servings = st.kitchen_profile.default_servings();
                            if st.add_meal_plan(
                                &mise_runtime::local_day(0),
                                MealSlot::Dinner,
                                recipe_id,
                                servings,
                            ) {
                                st.screen = MiseScreen::MealPlan;
                            }
                        });
                    },
                );
                let mut row = Vec::new();
                row.extend(thumb);
                row.extend([text_col, quick]);
                return WidgetNode::container(row).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        main_align: FlexAlign::SpaceBetween,
                        cross_align: FlexAlign::Center,
                        gap: Space::SM,
                    })),
                    padding: Some(Insets::all(Space::SM)),
                    width_percent: Some(100.0),
                    ..Style::empty()
                });
            }

            let has_cover = reserve_cover || cover_id.is_some();
            let cover_block = has_cover.then(|| {
                let image = cover_id
                    .map_or_else(
                        || WidgetNode::container(vec![]),
                        |id| WidgetNode::image_with_alt(id, title.clone()),
                    )
                    .with_style(Style {
                        background_color: Some(palette.surface_muted),
                        width_percent: Some(100.0),
                        aspect_ratio: Some(4.0 / 3.0),
                        ..Style::empty()
                    });

                let top_overlay = WidgetNode::container(vec![
                    photo_glass_badge(meta.clone(), palette),
                    TapPill::photo_glass(quick_tonight_label.clone(), palette, move || {
                        sig.update(|st| {
                            let servings = st.kitchen_profile.default_servings();
                            if st.add_meal_plan(
                                &mise_runtime::local_day(0),
                                MealSlot::Dinner,
                                recipe_id,
                                servings,
                            ) {
                                st.screen = MiseScreen::MealPlan;
                            }
                        });
                    }),
                ])
                .with_style(Style {
                    position: Some(Position::Absolute),
                    inset: Some(Insets {
                        top: Some(Space::SM),
                        right: Some(Space::SM),
                        bottom: None,
                        left: Some(Space::SM),
                    }),
                    z_index: Some(2),
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        main_align: FlexAlign::SpaceBetween,
                        cross_align: FlexAlign::Center,
                        gap: Space::XS,
                    })),
                    ..Style::empty()
                });

                WidgetNode::container(vec![image, top_overlay]).with_style(Style {
                    position: Some(Position::Relative),
                    width_percent: Some(100.0),
                    aspect_ratio: Some(4.0 / 3.0),
                    overflow: Some(Overflow::Clip),
                    ..Style::empty()
                })
            });

            let mut text_children = vec![
                WidgetNode::text(title.clone())
                    .with_style(Typography::TITLE_MD.with_color(palette.ink_primary)),
            ];
            if let Some(sub) = &subtitle {
                if !sub.trim().is_empty() {
                    text_children.push(
                        WidgetNode::text(sub.clone())
                            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                    );
                }
            }
            if !has_cover {
                text_children.push(
                    WidgetNode::text(meta.clone())
                        .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
                );
            }

            let footer = WidgetNode::container(text_children).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XXS,
                    ..FlexLayout::default()
                })),
                padding: Some(Insets::new(Space::SM, Space::MD, Space::MD, Space::MD)),
                width_percent: Some(100.0),
                ..Style::empty()
            });

            WidgetNode::container(cover_block.into_iter().chain([footer]).collect()).with_style(
                Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        cross_align: FlexAlign::Stretch,
                        gap: 0.0,
                        ..FlexLayout::default()
                    })),
                    width_percent: Some(100.0),
                    ..Style::empty()
                },
            )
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
                st.screen = MiseScreen::RecipeDetail;
            });
        },
    )
}

pub(super) fn compact_master_row(
    sig: Signal<MiseUiState>,
    recipe: &Recipe,
    selected: bool,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let recipe_id = recipe.id;
    let cover_id = sig.with_untracked(|st| st.library_cover(recipe));
    let title = recipe.title.clone();
    let duration_label = recipe
        .total_duration_secs
        .map(|s| {
            let mut args = FluentArgs::new();
            args.set("mins", (s / 60).max(1) as i64);
            i18n.t_args("meal-duration-approx", &args)
        })
        .unwrap_or_else(|| i18n.t("meal-duration-quick"));
    let mut meta_args = FluentArgs::new();
    meta_args.set("duration", duration_label);
    meta_args.set("count", recipe.ingredients.len() as i64);
    let meta = i18n.t_args("library-master-meta", &meta_args);

    TapBox::node(
        move || {
            let thumb = cover_id
                .map(|id| WidgetNode::image_with_alt(id, title.clone()))
                .unwrap_or_else(|| WidgetNode::container(vec![]))
                .with_style(Style {
                    width: Some(ControlSize::THUMB_SIZE),
                    height: Some(ControlSize::THUMB_SIZE),
                    corner_radius: Some(Radius::MD),
                    flex_shrink: Some(0.0),
                    ..Style::empty()
                });
            let text_col = WidgetNode::container(vec![
                WidgetNode::text(title.clone()).with_style(Typography::TITLE_SM.with_color(
                    if selected {
                        palette.accent_terracotta
                    } else {
                        palette.ink_primary
                    },
                )),
                WidgetNode::text(meta.clone())
                    .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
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
            WidgetNode::container(vec![thumb, text_col]).with_style(Style {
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
            background_color: Some(if selected {
                palette.surface_glass
            } else {
                palette.surface
            }),
            border: selected.then(|| Material::glass_border(palette)),
            box_shadow: selected.then(|| Elevation::card(palette)),
            corner_radius: Some(Radius::LG),
            padding: Some(Insets::all(Space::SM)),
            min_height: Some(ControlSize::TOUCH_MIN_HEIGHT),
            width_percent: Some(100.0),
            ..Style::empty()
        },
        move || {
            sig.update(|st| st.select_recipe(recipe_id));
        },
    )
}
