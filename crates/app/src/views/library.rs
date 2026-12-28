//! Editorial magazine Recipe Library view:
//! - Clean collection filter pills (zero developer/import clutter on the home feed)
//! - Rich editorial Recipe cards with dish title, subtitle, duration/servings, and direct actions
//! - Sparse X/Twitter-style native in-feed sponsored card for Free tier (zero ads on Pro)
//! - Progressive disclosure: developer plugin toolbox mounts only when `developer_mode_visible()`

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_core::{
    AdScreenContext, MealPlanEntry, MealSlot, NativeAdCard, NativeAdPlacement, NativeAdPolicy,
    Recipe,
};
use mise_plugins::UiSlotId;

use crate::controls::{TapPill, card_border};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography};

pub(crate) fn library_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let mut sections = Vec::new();

    if !snap.collections.is_empty() {
        sections.push(build_collection_pills(sig, snap, palette));
    }

    let visible_recipes: Vec<&Recipe> = snap
        .recipes
        .iter()
        .filter(|r| match snap.selected_collection_id {
            Some(cid) => r.collection_ids.contains(&cid),
            None => true,
        })
        .collect();

    if visible_recipes.is_empty() {
        sections.push(
            WidgetNode::container(vec![
                WidgetNode::text("私房菜谱库还是空的")
                    .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                WidgetNode::text("去「收件箱」粘贴链接或导入菜谱包，3 秒把好菜收进私房库。")
                    .with_style(Typography::BODY.with_color(palette.ink_secondary)),
                TapPill::node(
                    "前往收件箱录入",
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
                box_shadow: Some(Elevation::card(palette)),
                corner_radius: Some(Radius::LG),
                padding: Some(Insets::all(Space::LG)),
                width_percent: Some(100.0),
                ..Style::empty()
            }),
        );
    } else {
        let show_ad = NativeAdPolicy::should_render_ad(
            snap.entitlement,
            AdScreenContext::Library,
            NativeAdPlacement::RecipeFeed,
        );
        for (idx, recipe) in visible_recipes.iter().enumerate() {
            sections.push(build_recipe_editorial_card(sig, recipe, palette));
            // Sparse X/Twitter-style in-feed sponsored card after the 2nd dish card.
            if show_ad && idx == 1 {
                let card = NativeAdCard::sponsored_sample(NativeAdPlacement::RecipeFeed);
                sections.push(crate::views::native_ad_card(&card, sig, palette));
            }
        }
    }

    if snap.developer_mode_visible() {
        if let Some(plugin_tab) = crate::views::render_ui_slot_panel(
            UiSlotId::LibrarySidebarTab,
            &snap.library_sidebar_slots,
            sig,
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

fn build_collection_pills(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let mut pills = Vec::new();
    let all_selected = snap.selected_collection_id.is_none();
    pills.push(if all_selected {
        TapPill::node(
            format!("全部 ({})", snap.recipes.len()),
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || sig.update(|st| st.selected_collection_id = None),
        )
    } else {
        TapPill::outlined(
            format!("全部 ({})", snap.recipes.len()),
            palette.surface,
            palette.ink_primary,
            palette.divider,
            move || sig.update(|st| st.selected_collection_id = None),
        )
    });

    for col in &snap.collections {
        let cid = col.id;
        let selected = snap.selected_collection_id == Some(cid);
        pills.push(if selected {
            TapPill::node(
                col.name.clone(),
                palette.accent_terracotta,
                palette.timer_tray_fg,
                move || sig.update(|st| st.selected_collection_id = Some(cid)),
            )
        } else {
            TapPill::outlined(
                col.name.clone(),
                palette.surface,
                palette.ink_primary,
                palette.divider,
                move || sig.update(|st| st.selected_collection_id = Some(cid)),
            )
        });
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

fn build_recipe_editorial_card(
    sig: Signal<MiseUiState>,
    recipe: &Recipe,
    palette: EditorialPalette,
) -> WidgetNode {
    let recipe_id = recipe.id;
    let duration_label = recipe
        .total_duration_secs
        .map(|s| format!("约 {} 分钟", (s / 60).max(1)))
        .unwrap_or_else(|| "家常快手".into());
    let meta = format!("{} · 基准 {} 人份", duration_label, recipe.base_servings);

    let mut content = vec![
        WidgetNode::text(meta).with_style(Typography::CAPTION.with_color(palette.accent_sage)),
        WidgetNode::text(recipe.title.clone())
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
    ];
    if let Some(sub) = &recipe.subtitle {
        if !sub.trim().is_empty() {
            content.push(
                WidgetNode::text(sub.clone())
                    .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
            );
        }
    }

    let actions = WidgetNode::container(vec![
        TapPill::node(
            "排入今晚",
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || {
                sig.update(|st| {
                    let servings = st.kitchen_profile.default_servings();
                    let pos = (st.meal_plan.len() + 1) as f64 * 1024.0;
                    if let Ok(entry) = MealPlanEntry::new(
                        "2026-12-28",
                        MealSlot::Dinner,
                        recipe_id,
                        servings,
                        pos,
                        2_000,
                    ) {
                        st.meal_plan.insert(0, entry);
                    }
                    st.screen = MiseScreen::MealPlan;
                });
            },
        ),
        TapPill::outlined(
            "查看配方",
            palette.surface_muted,
            palette.ink_primary,
            palette.divider,
            move || {
                sig.update(|st| {
                    st.select_recipe(recipe_id);
                    st.screen = MiseScreen::RecipeDetail;
                });
            },
        ),
        TapPill::outlined(
            "直接做菜",
            palette.surface,
            palette.accent_sage,
            palette.divider,
            move || {
                sig.update(|st| {
                    st.select_recipe(recipe_id);
                    st.screen = MiseScreen::Cooking;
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
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    });
    content.push(actions);

    WidgetNode::container(content).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::all(Space::MD)),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
