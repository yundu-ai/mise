//! "买菜" (ShoppingList) screen — borderless warm-stone aisle-grouped checklist with vector
//! checkmarks, merged quantities, frosted Reminders export, and responsive 1-2 column grid.

mod rows;
use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_core::{
    AdScreenContext, AisleCategory, NativeAdCard, NativeAdPlacement, NativeAdPolicy, Recipe,
    build_shopping_list,
};
use mise_i18n::FluentArgs;
use mise_runtime::{aisle_label, localize_native_ad_card};
use mise_ui::{CircularGauge, GaugeVariant, ReceiptCard};
use rows::aisle_grouped_section;
use std::rc::Rc;

use crate::adaptive::card_grid;
use crate::controls::TapPill;
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography};
use crate::views::native_ad_card;

pub fn shopping_list_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let fallback = (snap.runtime.is_none() && snap.shopping_list.is_empty()).then(|| {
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
        Rc::new(build_shopping_list(&planned_pairs, &[], 0))
    });
    let items = fallback.as_deref().unwrap_or(&snap.shopping_list);
    let checked_count = items.iter().filter(|i| i.checked && !i.in_pantry).count();
    let remaining = items.iter().filter(|i| !i.checked && !i.in_pantry).count();

    let mut summary_args = FluentArgs::new();
    summary_args.set("remaining", remaining as i64);
    summary_args.set("checked", checked_count as i64);
    let total_needed = checked_count + remaining;
    let summary_text = WidgetNode::text(snap.i18n.t_args("shopping-summary", &summary_args))
        .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_secondary));
    let summary_leading = if total_needed > 0 {
        let ratio = checked_count as f32 / total_needed as f32;
        let gauge = WidgetNode::component(
            CircularGauge::new(ratio)
                .variant(GaugeVariant::OpenArcProgress)
                .size(Space::XXL + Space::LG)
                .display_value(format!("{checked_count}/{total_needed}"))
                .accent(if remaining == 0 {
                    palette.accent_sage
                } else {
                    palette.accent_terracotta
                })
                .secondary_accent(palette.accent_sage)
                .semantic_key(SemanticKey::new("mise/shopping/progress_gauge").expect("valid key")),
        );
        WidgetNode::container(vec![gauge, summary_text]).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Center,
                gap: Space::SM,
                ..FlexLayout::default()
            })),
            ..Style::empty()
        })
    } else {
        summary_text
    };
    let mut header = vec![summary_leading];
    if remaining > 0 && !cfg!(target_env = "ohos") {
        header.push(TapPill::chip_outlined(
            snap.i18n.t(if snap.export_pending {
                "export-pending"
            } else {
                "shopping-export-btn"
            }),
            palette.surface_glass,
            palette.accent_terracotta,
            palette.glass_border,
            move || {
                sig.update(MiseUiState::export_reminders);
            },
        ));
    }
    let summary_row = WidgetNode::container(header).with_style(Style {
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
    let mut actions = vec![];
    if remaining > 0 {
        actions.push(TapPill::chip_outlined(
            snap.i18n.t("shopping-share"),
            palette.surface_glass,
            palette.accent_terracotta,
            palette.glass_border,
            move || {
                sig.update(|s| {
                    s.share_copy();
                })
            },
        ));
    }

    if snap.runtime.is_some() && items.iter().any(|item| !item.is_manual) {
        actions.push(TapPill::chip(
            snap.i18n.t(if snap.shopping_options {
                "shopping-done"
            } else {
                "shopping-organize"
            }),
            palette.surface,
            palette.ink_primary,
            move || sig.update(|st| st.shopping_options = !st.shopping_options),
        ));
    }
    if let Some((id, previous)) = snap.last_purchase
        && items
            .iter()
            .any(|item| item.id == id && item.checked != previous && !item.in_pantry)
    {
        actions.push(TapPill::chip(
            snap.i18n.t("shopping-undo"),
            palette.surface,
            palette.ink_primary,
            move || sig.update(MiseUiState::undo_shopping_check),
        ));
    }
    if !actions.is_empty() {
        let count = actions.len();
        sections.push(card_grid(actions, count, Space::XS));
    }

    if items.is_empty() {
        sections.push(
            WidgetNode::container(vec![
                WidgetNode::text(snap.i18n.t("shopping-empty-title"))
                    .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                WidgetNode::text(snap.i18n.t("shopping-empty-desc"))
                    .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                TapPill::chip(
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
                box_shadow: Some(Elevation::card(palette)),
                corner_radius: Some(Radius::XL),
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
                    sig,
                    fallback.clone(),
                    aisle,
                    &group,
                    snap,
                    palette,
                ));
            }
        }
        let cols = if layout.uses_split_detail { 2 } else { 1 };
        sections.push(card_grid(aisle_cards, cols, layout.pane_gap));

        if remaining == 0 && checked_count > 0 {
            let mut receipt = ReceiptCard::new(snap.i18n.t("nav-shopping"))
                .subtitle(mise_runtime::local_day(0))
                .background(palette.surface)
                .semantic_key(SemanticKey::new("mise/shopping/receipt").expect("valid key"));
            for aisle in AisleCategory::ALL {
                let bought = items
                    .iter()
                    .filter(|i| i.aisle == aisle && i.checked && !i.in_pantry)
                    .count();
                if bought > 0 {
                    receipt = receipt.line(aisle_label(aisle, &snap.i18n), format!("{bought}"));
                }
            }
            receipt = receipt.total(
                snap.i18n.t("shopping-done"),
                format!("{checked_count}/{total_needed}"),
            );
            sections.push(WidgetNode::component(receipt));
        }
    }

    if snap.commerce_preview()
        && NativeAdPolicy::should_render_ad(
            snap.entitlement,
            AdScreenContext::ShoppingList,
            NativeAdPlacement::ShoppingListFooter,
        )
    {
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
