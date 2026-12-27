//! Canonical Supporting Pane layout for recipe detail:
//! - Live servings scaling via `mise_ui::inputs::AmountStepper` + `mise_core::scale_ingredients`
//! - Itemized ingredients supporting pane via `mise_ui::surfaces::ReceiptCard`
//! - Expandable cooking instructions primary pane via `mise_ui::surfaces::ExpandableStack`
//! - Kitchen flavour/style selector via `mise_ui::inputs::OptionTiles`

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use ironside_widget::Divider;
use mise_core::{CookSession, CookingTimer, scale_ingredients};
use mise_plugins::UiSlotId;
use mise_ui::inputs::{AmountStepper, OptionTiles, TileOption};
use mise_ui::surfaces::{ExpandableStack, ReceiptCard, StackItem};

use crate::controls::{TapPill, card_border};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography};

const FLAVOR_TILE_SIZE: f32 = 104.0;

pub(crate) fn detail_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let Some(recipe) = snap.selected_recipe() else {
        return WidgetNode::text("Select a recipe")
            .with_style(Typography::BODY.with_color(palette.ink_secondary));
    };

    let target_servings = snap.detail_servings.max(1.0);
    let rec_clone = recipe.clone();
    let sig_cook = sig.clone();
    let subtitle_text = recipe
        .subtitle
        .clone()
        .unwrap_or_else(|| format!("{} servings", recipe.base_servings));

    let servings_sig = Signal::new(target_servings);
    let sig_servings = sig.clone();
    let base_servings = recipe.base_servings;
    let servings_stepper = AmountStepper::new(servings_sig)
        .range(1.0, 12.0)
        .step(1.0)
        .format(|v| format!("{v:.0} 份"))
        .caption(move |_v| format!("Base: {base_servings:.0} 份"))
        .button_color(palette.surface_muted)
        .label("Target Servings")
        .semantic_key(SemanticKey::new("mise/detail/servings_stepper").expect("valid key"))
        .on_change(move |v| {
            sig_servings.update(|st| st.detail_servings = v);
        });

    let hero_left = WidgetNode::container(vec![
        WidgetNode::text(recipe.title.clone())
            .with_style(Typography::TITLE_LG.with_color(palette.ink_primary)),
        WidgetNode::text(subtitle_text)
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
        TapPill::cook_action(
            "Start CookSession",
            palette.accent_sage,
            palette.timer_tray_fg,
            move || {
                if let Ok(sess) = CookSession::start(&rec_clone, target_servings, 2_000) {
                    sig_cook.update(|st| {
                        st.active_sessions.push(sess);
                        st.active_cook_step = 0;
                        st.screen = MiseScreen::Cooking;
                    });
                }
            },
        ),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        flex_grow: Some(1.0),
        ..Style::empty()
    });

    let hero = WidgetNode::container(vec![hero_left, WidgetNode::component(servings_stepper)])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                main_align: FlexAlign::SpaceBetween,
                cross_align: FlexAlign::Center,
                gap: Space::MD,
            })),
            flex_wrap: Some(FlexWrap::Wrap),
            width_percent: Some(100.0),
            ..Style::empty()
        });

    let scaled = scale_ingredients(&recipe.ingredients, recipe.base_servings, target_servings)
        .unwrap_or_default();
    let total_mins: u32 = recipe
        .steps
        .iter()
        .filter_map(|s| s.suggested_duration_secs)
        .sum::<u32>()
        / 60;

    let mut receipt = ReceiptCard::new("PREP LIST")
        .subtitle(recipe.title.clone())
        .glyph("✎")
        .meta("Servings", format!("{target_servings:.0}x"))
        .meta("Est. Active Time", format!("{total_mins} min"))
        .background(palette.surface_muted)
        .semantic_key(SemanticKey::new("mise/detail/ingredients_receipt").expect("valid key"));

    for item in &scaled {
        let name = item.name.clone();
        let amount = match (item.scaled_quantity, item.unit.as_deref()) {
            (Some(q), Some(u)) => format!("{q:.0}{u}"),
            (Some(q), None) => format!("{q:.0}"),
            (None, _) => "少许".into(),
        };
        receipt = receipt.line(name, amount);
    }
    receipt = receipt
        .summary("Ingredients", format!("{} items", scaled.len()))
        .total("Ready to Cook", format!("{} steps", recipe.steps.len()))
        .footer("Mise Local-First", "Auto-scaled");
    if !layout.uses_split_detail {
        // Single-column detail: the receipt fills the hero card's content width.
        receipt = receipt
            .width(layout.viewport_width - layout.page_margin * 2.0 - layout.card_padding * 2.0);
    }

    let ingredients_pane =
        WidgetNode::container(vec![WidgetNode::component(receipt)]).with_style(Style {
            width_percent: (!layout.uses_split_detail).then_some(100.0),
            flex_grow: layout.uses_split_detail.then_some(1.0),
            flex_basis: layout.uses_split_detail.then_some(0.0),
            ..Style::empty()
        });

    let stack_items: Vec<StackItem> = recipe
        .steps
        .iter()
        .enumerate()
        .map(|(idx, step)| {
            let dur_label = step
                .suggested_duration_secs
                .map(|s| format!("{}m", (s / 60).max(1)))
                .unwrap_or_else(|| "flex".into());
            let instruction = step.instruction.clone();
            let dur_secs = step.suggested_duration_secs;
            let sig_step_timer = sig.clone();
            let step_title = format!("Step {}", idx + 1);
            let timer_label = format!("Step {} · {}", idx + 1, recipe.title);
            StackItem::new(step_title, dur_label, move || {
                let mut rows = vec![
                    WidgetNode::text(instruction.clone())
                        .with_style(Typography::BODY.with_color(palette.ink_primary)),
                ];
                if let Some(secs) = dur_secs {
                    let s = sig_step_timer.clone();
                    let label = timer_label.clone();
                    rows.push(TapPill::node(
                        format!("+ {}m Timer", (secs / 60).max(1)),
                        palette.accent_terracotta,
                        palette.timer_tray_fg,
                        move || {
                            if let Ok(timer) = CookingTimer::start(&label, secs, None, None, 2_500)
                            {
                                s.update(|st| st.tray_timers.push(timer));
                            }
                        },
                    ));
                }
                WidgetNode::container(rows).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        cross_align: FlexAlign::Start,
                        gap: Space::SM,
                        ..FlexLayout::default()
                    })),
                    ..Style::empty()
                })
            })
            .glyph(format!("{:02}", idx + 1))
        })
        .collect();

    let expanded_sig = Signal::new(snap.expanded_step);
    let sig_expand = sig.clone();
    let steps_stack = ExpandableStack::new(stack_items, expanded_sig)
        .on_toggle(move |next| {
            sig_expand.update(|st| st.expanded_step = next);
        })
        .semantic_key(SemanticKey::new("mise/detail/steps_stack").expect("valid key"));

    let steps_pane = WidgetNode::container(vec![
        WidgetNode::text("INSTRUCTIONS")
            .with_style(Typography::CAPTION.with_color(palette.accent_sage)),
        WidgetNode::component(steps_stack),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        padding: Some(Insets::all(Space::XS)),
        width_percent: (!layout.uses_split_detail).then_some(100.0),
        flex_grow: layout.uses_split_detail.then_some(1.5),
        flex_basis: layout.uses_split_detail.then_some(0.0),
        ..Style::empty()
    });

    let body = WidgetNode::container(vec![ingredients_pane, steps_pane]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: if layout.uses_split_detail {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            gap: layout.pane_gap,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let flavor_sig = Signal::new(snap.flavor_profile);
    let sig_flavor = sig.clone();
    let flavor_tiles = OptionTiles::new(
        vec![
            TileOption::new("Classic").subtitle("Balanced").glyph("★"),
            TileOption::new("Light Oil")
                .subtitle("Weeknight")
                .glyph("◌"),
            TileOption::new("Extra Heat")
                .subtitle("Bold spice")
                .glyph("♨"),
            TileOption::new("Rich Sauce")
                .subtitle("For rice")
                .glyph("◈"),
        ],
        flavor_sig,
    )
    .columns(if layout.is_compact() { 2 } else { 4 })
    .tile_size(FLAVOR_TILE_SIZE)
    .accent_color(palette.accent_terracotta)
    .on_change(move |idx| {
        sig_flavor.update(|st| st.flavor_profile = idx);
    })
    .semantic_key(SemanticKey::new("mise/detail/flavor_tiles").expect("valid key"));

    let flavor_section = WidgetNode::container(vec![
        WidgetNode::text("KITCHEN STYLE")
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
        WidgetNode::component(flavor_tiles),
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
    });

    let mut sections = vec![hero, WidgetNode::component(Divider::horizontal()), body];

    if let Some(ref nutrition) = recipe.nutrition {
        if !nutrition.is_empty() {
            sections.push(WidgetNode::component(Divider::horizontal()));
            sections.push(build_nutrition_section(nutrition, palette));
        }
    }

    sections.push(WidgetNode::component(Divider::horizontal()));
    sections.push(flavor_section);

    if let Some(footer_slot) = crate::views::render_ui_slot_panel(
        UiSlotId::RecipeDetailFooter,
        &snap.detail_footer_slots,
        sig,
        palette,
    ) {
        sections.push(WidgetNode::component(Divider::horizontal()));
        sections.push(footer_slot);
    }

    WidgetNode::container(sections).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(layout.card_insets()),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_nutrition_section(
    nutrition: &mise_core::NutritionProfile,
    palette: EditorialPalette,
) -> WidgetNode {
    let mut facts = Vec::new();
    if let Some(ref basis) = nutrition.serving_size {
        facts.push(format!("Serving: {basis}"));
    }
    if let Some(kcal) = nutrition.calories_kcal {
        facts.push(format!("{kcal:.0} kcal"));
    }
    if let Some(p) = nutrition.protein_g {
        facts.push(format!("Protein {p:.1}g"));
    }
    if let Some(f) = nutrition.fat_g {
        facts.push(format!("Fat {f:.1}g"));
    }
    if let Some(c) = nutrition.carbohydrate_g {
        facts.push(format!("Carbs {c:.1}g"));
    }
    if let Some(na) = nutrition.sodium_mg {
        facts.push(format!("Sodium {na:.0}mg"));
    }

    WidgetNode::container(vec![
        WidgetNode::text("NUTRITION PROFILE")
            .with_style(Typography::CAPTION.with_color(palette.accent_sage)),
        WidgetNode::text(facts.join(" · "))
            .with_style(Typography::CALLOUT.with_color(palette.ink_primary)),
    ])
    .with_style(Style {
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
