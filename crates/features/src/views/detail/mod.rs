//! Refined Recipe Detail screen (Soft-Glass & Warm Stone Material):
//! - Full-bleed rounded dish hero with floating smoked-glass collection tags
//! - Clean CTA row + borderless elevated ingredients & step cards
//! - Supporting Pane layout on wide standalone viewports (Ingredients left + Steps right)

mod export;
mod plan;
mod servings;
use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{
    FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Position, Style,
};
use ironside_reactivity::Signal;
use mise_core::scale_ingredients;
use mise_i18n::FluentArgs;
use mise_plugins::UiSlotId;
use servings::compact_servings_stepper;

use crate::controls::{PrimaryCta, TapPill, hairline_bottom, photo_glass_badge};
use crate::state::MiseUiState;
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography,
};
use crate::views::render_ui_slot_panel;

/// Standalone Recipe Detail view (uses side-by-side Supporting Pane on wide viewports).
pub fn detail_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    build_detail(sig, snap, palette, layout, false)
}

/// Recipe Detail pane embedded inside a Master-Detail split container.
pub fn detail_view_embedded(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    build_detail(sig, snap, palette, layout, true)
}

fn build_detail(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
    embedded: bool,
) -> WidgetNode {
    let i18n = &snap.i18n;
    let Some(recipe) = snap.selected_recipe() else {
        return WidgetNode::text(i18n.t("detail-empty-selection"))
            .with_style(Typography::BODY.with_color(palette.ink_secondary));
    };

    let recipe_id = recipe.id;
    let target_servings = snap.detail_servings.max(0.5);
    let cover_id = snap.library_cover(recipe);
    let total_mins: u32 = recipe.total_duration_secs.unwrap_or_else(|| {
        recipe
            .steps
            .iter()
            .filter_map(|s| s.suggested_duration_secs)
            .sum()
    }) / 60;
    let time_label = if total_mins > 0 {
        let mut args = FluentArgs::new();
        args.set("mins", total_mins as i64);
        i18n.t_args("meal-duration-approx", &args)
    } else {
        i18n.t("meal-duration-quick")
    };

    let mut labels: Vec<_> = snap
        .collections
        .iter()
        .filter(|c| recipe.collection_ids.contains(&c.id))
        .map(|c| c.name.clone())
        .collect();
    if snap.illustrated(recipe) {
        labels.push(i18n.t("cover-generated"));
    }

    let thumbnail = snap.thumbnail_only(recipe);
    let cover = cover_id.map(|cover_id| {
        let image = WidgetNode::image_with_alt(cover_id, recipe.title.clone()).with_style(Style {
            width_percent: Some(100.0),
            aspect_ratio: Some(4.0 / 3.0),
            ..Style::empty()
        });
        let mut children = vec![image];
        if !thumbnail && !labels.is_empty() {
            children.push(
                WidgetNode::container(vec![photo_glass_badge(labels.join(" · "), palette)])
                    .with_style(Style {
                        position: Some(Position::Absolute),
                        inset: Some(Insets {
                            top: Some(Space::MD),
                            right: None,
                            bottom: None,
                            left: Some(Space::MD),
                        }),
                        z_index: Some(2),
                        ..Style::empty()
                    }),
            );
        }
        WidgetNode::container(children).with_style(Style {
            position: Some(Position::Relative),
            width: thumbnail.then_some(112.0),
            flex_shrink: Some(0.0),
            width_percent: (!thumbnail).then_some(100.0),
            aspect_ratio: Some(4.0 / 3.0),
            corner_radius: Some(Radius::XL),
            box_shadow: (!thumbnail).then(|| Elevation::card(palette)),
            overflow: Some(Overflow::Clip),
            ..Style::empty()
        })
    });

    let mut header_children = vec![
        WidgetNode::text(recipe.title.clone())
            .with_style(Typography::DISPLAY.with_color(palette.ink_primary)),
    ];
    if let Some(sub) = &recipe.subtitle {
        if !sub.trim().is_empty() {
            header_children.push(
                WidgetNode::text(sub.clone())
                    .with_style(Typography::BODY.with_color(palette.ink_secondary)),
            );
        }
    }
    if (thumbnail || cover.is_none()) && !labels.is_empty() {
        header_children.insert(
            0,
            WidgetNode::text(labels.join(" · "))
                .with_style(Typography::CALLOUT_STRONG.with_color(palette.accent_terracotta)),
        );
    }
    let mut summary_args = FluentArgs::new();
    summary_args.set("duration", time_label);
    summary_args.set("ingredients", recipe.ingredients.len() as i64);
    summary_args.set("steps", recipe.steps.len() as i64);
    header_children.push(
        WidgetNode::text(i18n.t_args("detail-meta-summary", &summary_args))
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
    );

    let title_block = WidgetNode::container(header_children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::XXS,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let action_buttons = vec![
        WidgetNode::container(vec![PrimaryCta::node(
            i18n.t("meal-start-cooking"),
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || {
                sig.update(|st| st.start_cooking(recipe_id, target_servings));
            },
        )])
        .with_style(Style {
            flex_grow: Some(1.0),
            ..Style::empty()
        }),
        TapPill::chip_outlined(
            i18n.t("meal-schedule"),
            palette.surface_glass,
            palette.ink_primary,
            palette.glass_border,
            move || {
                sig.update(|st| {
                    st.plan_open = !st.plan_open;
                });
            },
        ),
    ];

    let action_row = WidgetNode::container(action_buttons).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: if layout.viewport_width >= 365.0 {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            cross_align: FlexAlign::Center,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let ingredients_header = WidgetNode::container(vec![
        WidgetNode::text(i18n.t("detail-ingredients-heading"))
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        compact_servings_stepper(sig, target_servings, i18n, palette),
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

    let scaled = scale_ingredients(&recipe.ingredients, recipe.base_servings, target_servings)
        .unwrap_or_default();
    let ing_count = scaled.len();
    let ing_rows: Vec<WidgetNode> = scaled
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let amount = mise_runtime::format_ingredient_amount(
                item.scaled_quantity,
                item.unit.as_deref(),
                item.note.as_deref(),
                i18n,
            );
            let is_last = idx + 1 == ing_count;
            WidgetNode::container(vec![
                WidgetNode::text(item.name.clone())
                    .with_style(Typography::BODY.with_color(palette.ink_primary)),
                WidgetNode::text(amount)
                    .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_secondary)),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::SpaceBetween,
                    cross_align: FlexAlign::Center,
                    gap: Space::SM,
                })),
                padding: Some(Insets::new(Space::SM, Space::MD, Space::SM, Space::MD)),
                border_sides: (!is_last).then(|| hairline_bottom(palette)),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        })
        .collect();

    let ingredients_group = WidgetNode::container(ing_rows).with_style(Style {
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

    let mut ingredient_sections = vec![ingredients_header];
    ingredient_sections.extend(super::drafts::review_notices(recipe, snap, palette));
    ingredient_sections.push(ingredients_group);
    let ingredients_column = WidgetNode::container(ingredient_sections).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let step_cards: Vec<WidgetNode> = recipe
        .steps
        .iter()
        .enumerate()
        .map(|(idx, step)| {
            let badge = WidgetNode::container(vec![
                WidgetNode::text(format!("{}", idx + 1))
                    .with_style(Typography::CALLOUT_STRONG.with_color(palette.accent_terracotta)),
            ])
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::Center,
                    cross_align: FlexAlign::Center,
                    gap: 0.0,
                })),
                background_color: Some(palette.accent_tint),
                corner_radius: Some(Radius::PILL),
                width: Some(Space::LG),
                height: Some(Space::LG),
                flex_shrink: Some(0.0),
                ..Style::empty()
            });

            let mut step_body = vec![
                WidgetNode::text(step.instruction.clone())
                    .with_style(Typography::BODY.with_color(palette.ink_primary)),
            ];
            if let Some(secs) = step.suggested_duration_secs {
                let mins = (secs / 60).max(1);
                let mut label_args = FluentArgs::new();
                label_args.set("step", (idx + 1) as i64);
                label_args.set("title", recipe.title.as_str());
                let label = i18n.t_args("detail-step-timer-label", &label_args);
                let mut btn_args = FluentArgs::new();
                btn_args.set("mins", mins as i64);
                step_body.push(TapPill::chip_outlined(
                    i18n.t_args("detail-start-timer", &btn_args),
                    palette.surface_muted,
                    palette.accent_sage,
                    palette.glass_border,
                    move || {
                        sig.update(|st| {
                            if let Some(id) = st.selected_recipe_id {
                                st.start_cooking(id, st.detail_servings);
                                if st.screen == crate::MiseScreen::Cooking {
                                    st.active_cook_step = idx;
                                    st.start_step_timer(&label, secs);
                                }
                            }
                        });
                    },
                ));
            }

            let step_col = WidgetNode::container(step_body).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XS,
                    ..FlexLayout::default()
                })),
                flex_grow: Some(1.0),
                ..Style::empty()
            });

            WidgetNode::container(vec![badge, step_col]).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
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

    let steps_section = WidgetNode::container(
        std::iter::once(
            WidgetNode::text(i18n.t("detail-steps-heading"))
                .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        )
        .chain(step_cards)
        .collect(),
    )
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let body_section = if !embedded && layout.uses_split_detail {
        let support_pane = WidgetNode::container(vec![ingredients_column]).with_style(Style {
            width: Some(ControlSize::DETAIL_SUPPORT_PANE_WIDTH),
            flex_shrink: Some(0.0),
            ..Style::empty()
        });
        let primary_pane = WidgetNode::container(vec![steps_section]).with_style(Style {
            flex_grow: Some(1.0),
            flex_shrink: Some(1.0),
            flex_basis: Some(0.0),
            ..Style::empty()
        });
        WidgetNode::container(vec![support_pane, primary_pane]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Start,
                gap: layout.pane_gap,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        })
    } else {
        WidgetNode::container(vec![ingredients_column, steps_section]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: layout.section_gap,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        })
    };

    let mut page_sections = Vec::new();
    if thumbnail && cover.is_some() {
        page_sections.push(
            WidgetNode::container(cover.into_iter().chain([title_block]).collect()).with_style(
                Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        cross_align: FlexAlign::Center,
                        gap: Space::MD,
                        ..Default::default()
                    })),
                    width_percent: Some(100.0),
                    ..Style::empty()
                },
            ),
        );
    } else {
        page_sections.extend(cover);
        page_sections.push(title_block);
    }
    page_sections.push(action_row);
    if snap.plan_open {
        page_sections.push(WidgetNode::component(plan::Schedule { sig, palette }));
    }
    page_sections.push(body_section);
    if let Some(raw) = &snap.recipe_source {
        page_sections.push(
            WidgetNode::text(format!("{}\n{}", i18n.t("draft-source"), raw))
                .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        );
    }
    if cfg!(any(target_os = "macos", target_os = "ios")) && snap.runtime.is_some() {
        page_sections.push(export::section(sig, snap, palette, recipe_id));
    }
    if snap.developer_mode_visible()
        && let Some(footer_slot) = render_ui_slot_panel(
            UiSlotId::RecipeDetailFooter,
            &snap.detail_footer_slots,
            sig,
            i18n,
            palette,
        )
    {
        page_sections.push(footer_slot);
    }

    let max_w = if !embedded && layout.uses_split_detail {
        None
    } else {
        Some(ControlSize::READING_MAX_WIDTH)
    };

    WidgetNode::container(page_sections).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: layout.section_gap,
            ..FlexLayout::default()
        })),
        max_width: max_w,
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
