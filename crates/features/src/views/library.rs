//! "菜谱" (Library) feature views:
//! - `library_view`: responsive 1-col (phone) / 2-3 col editorial photo grid (Desktop & iPad)
//! - `library_master_detail_view`: two-pane Master-Detail workspace shared by Desktop & iPad landscape

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{
    Border, BorderStyle, FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Overflow,
    Style,
};
use ironside_reactivity::Signal;
use mise_core::{
    AdScreenContext, MealSlot, NativeAdCard, NativeAdPlacement, NativeAdPolicy, Recipe,
};
use mise_i18n::{FluentArgs, I18nContext};
use mise_plugins::UiSlotId;

use crate::adaptive::{card_grid, master_detail_split};
use crate::controls::{TapBox, TapPill, card_border};
use crate::media::cover_image_for_recipe;
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography,
};
use crate::views::{detail_view_embedded, native_ad_card, render_ui_slot_panel};

/// Responsive Library feed: 1 column on Compact phones, 2-3 columns on tablets & desktops.
pub fn library_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let mut sections = Vec::new();
    if !snap.collections.is_empty() {
        sections.push(collection_filter_row(sig, snap, palette));
    }

    let visible = filtered_recipes(snap);
    if visible.is_empty() {
        sections.push(empty_library_card(sig, &snap.i18n, palette));
    } else {
        let show_ad = NativeAdPolicy::should_render_ad(
            snap.entitlement,
            AdScreenContext::Library,
            NativeAdPlacement::RecipeFeed,
        );
        let img_height = if layout.feed_columns > 1 {
            ControlSize::GRID_CARD_IMAGE_HEIGHT
        } else {
            ControlSize::CARD_IMAGE_HEIGHT
        };
        let cards: Vec<WidgetNode> = visible
            .iter()
            .map(|recipe| editorial_recipe_card(sig, recipe, img_height, &snap.i18n, palette))
            .collect();
        sections.push(card_grid(cards, layout.feed_columns, layout.pane_gap));

        if show_ad {
            let card = mise_runtime::localize_native_ad_card(
                NativeAdCard::sponsored_sample(NativeAdPlacement::RecipeFeed),
                &snap.i18n,
            );
            sections.push(native_ad_card(&card, sig, &snap.i18n, palette));
        }
    }

    if snap.developer_mode_visible() {
        if let Some(plugin_tab) = render_ui_slot_panel(
            UiSlotId::LibrarySidebarTab,
            &snap.library_sidebar_slots,
            sig,
            &snap.i18n,
            palette,
        ) {
            sections.push(plugin_tab);
        }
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

/// Two-pane Master-Detail view shared by Desktop and iPad landscape (`layout.uses_split_detail`).
pub fn library_master_detail_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let mut master_children = Vec::new();
    if !snap.collections.is_empty() {
        master_children.push(collection_filter_row(sig, snap, palette));
    }

    let visible = filtered_recipes(snap);
    if visible.is_empty() {
        master_children.push(empty_library_card(sig, &snap.i18n, palette));
    } else {
        for recipe in &visible {
            let selected = snap.selected_recipe_id == Some(recipe.id);
            master_children.push(compact_master_row(
                sig, recipe, selected, &snap.i18n, palette,
            ));
        }
    }

    if snap.developer_mode_visible() {
        if let Some(plugin_tab) = render_ui_slot_panel(
            UiSlotId::LibrarySidebarTab,
            &snap.library_sidebar_slots,
            sig,
            &snap.i18n,
            palette,
        ) {
            master_children.push(plugin_tab);
        }
    }

    let master = WidgetNode::container(master_children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let detail = detail_view_embedded(sig, snap, palette, layout);
    master_detail_split(master, detail, layout, palette)
}

fn filtered_recipes(snap: &MiseUiState) -> Vec<&Recipe> {
    snap.recipes
        .iter()
        .filter(|r| match snap.selected_collection_id {
            Some(cid) => r.collection_ids.contains(&cid),
            None => true,
        })
        .collect()
}

fn empty_library_card(
    sig: Signal<MiseUiState>,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    WidgetNode::container(vec![
        WidgetNode::text(i18n.t("library-empty-title"))
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::text(i18n.t("library-empty-desc"))
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        TapPill::node(
            i18n.t("library-empty-cta"),
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || sig.update(|st| st.screen = MiseScreen::InboxSync),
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
    })
}

fn collection_filter_row(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let mut pills = Vec::new();
    let all_active = snap.selected_collection_id.is_none();
    pills.push(filter_chip(
        snap.i18n
            .t_count("library-all-chip", snap.recipes.len() as i64),
        all_active,
        palette,
        move || sig.update(|st| st.selected_collection_id = None),
    ));

    for col in &snap.collections {
        let cid = col.id;
        let active = snap.selected_collection_id == Some(cid);
        pills.push(filter_chip(col.name.clone(), active, palette, move || {
            sig.update(|st| st.selected_collection_id = Some(cid));
        }));
    }

    WidgetNode::container(pills).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn filter_chip(
    label: String,
    active: bool,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    if active {
        TapPill::node(label, palette.ink_primary, palette.canvas, on_tap)
    } else {
        TapPill::outlined(
            label,
            palette.surface,
            palette.ink_primary,
            palette.divider,
            on_tap,
        )
    }
}

fn editorial_recipe_card(
    sig: Signal<MiseUiState>,
    recipe: &Recipe,
    image_height: f32,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let recipe_id = recipe.id;
    let cover_id = cover_image_for_recipe(recipe);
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
    meta_args.set("servings", recipe.base_servings.round().max(1.0) as i64);
    let meta = i18n.t_args("library-card-meta", &meta_args);
    let quick_tonight_label = i18n.t("library-quick-tonight");
    let title = recipe.title.clone();
    let subtitle = recipe.subtitle.clone();

    TapBox::node(
        move || {
            let cover = WidgetNode::image_with_alt(cover_id, title.clone()).with_style(Style {
                width_percent: Some(100.0),
                height: Some(image_height),
                ..Style::empty()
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

            let quick_plan = TapPill::outlined(
                quick_tonight_label.clone(),
                palette.surface_muted,
                palette.accent_terracotta,
                palette.divider,
                move || {
                    sig.update(|st| {
                        let servings = st.kitchen_profile.default_servings();
                        st.add_meal_plan("2026-12-28", MealSlot::Dinner, recipe_id, servings);
                        st.screen = MiseScreen::MealPlan;
                    });
                },
            );

            let footer = WidgetNode::container(vec![text_col, quick_plan]).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    main_align: FlexAlign::SpaceBetween,
                    cross_align: FlexAlign::Center,
                    gap: Space::SM,
                })),
                padding: Some(Insets::all(Space::MD)),
                width_percent: Some(100.0),
                ..Style::empty()
            });

            WidgetNode::container(vec![cover, footer]).with_style(Style {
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
                st.screen = MiseScreen::RecipeDetail;
            });
        },
    )
}

fn compact_master_row(
    sig: Signal<MiseUiState>,
    recipe: &Recipe,
    selected: bool,
    i18n: &I18nContext,
    palette: EditorialPalette,
) -> WidgetNode {
    let recipe_id = recipe.id;
    let cover_id = cover_image_for_recipe(recipe);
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
    let border = if selected {
        Border {
            width: 2.0,
            color: palette.accent_terracotta,
            style: BorderStyle::Solid,
        }
    } else {
        card_border(palette)
    };

    TapBox::node(
        move || {
            let thumb = WidgetNode::image_with_alt(cover_id, title.clone()).with_style(Style {
                width: Some(ControlSize::THUMB_SIZE),
                height: Some(ControlSize::THUMB_SIZE),
                corner_radius: Some(Radius::SM),
                flex_shrink: Some(0.0),
                ..Style::empty()
            });
            let text_col = WidgetNode::container(vec![
                WidgetNode::text(title.clone())
                    .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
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
                palette.surface_muted
            } else {
                palette.surface
            }),
            border: Some(border),
            corner_radius: Some(Radius::MD),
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
