//! Canonical Feed layout for the personal recipe library:
//! - Home-menu dish showcase via `mise_ui::surfaces::PlateGrid`
//! - Kitchen rhythm dashboard via `WidgetTile` + `TileGrid`, `MiniBarChart`, and `DotMeter`
//! - Cuisine breakdown (`BubblePack`) + cook-log journal (`SpiralBinder` wrapping `MonthCalendar`)

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use mise_core::{AdScreenContext, NativeAdCard, NativeAdPlacement, NativeAdPolicy};
use mise_plugins::UiSlotId;
use mise_ui::charts::{BubbleItem, BubblePack, DotMeter, DotState, MiniBarChart};
use mise_ui::inputs::{MonthCalendar, Weekday};
use mise_ui::surfaces::{
    PlateGrid, PlateItem, SpiralBinder, TILE_GAP, TileGrid, TileSize, WidgetTile,
};

use crate::controls::{TapPill, card_border};
use crate::persistence::{import_bundle_in_state, reload_starter_pack_in_state};
use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography};

/// Plate diameter in points; large enough to read as a dish, small enough for 2 columns at 390pt.
const PLATE_SIZE: f32 = 128.0;
const TILE_CELL_COMPACT: f32 = 160.0;
const TILE_CELL_WIDE: f32 = 220.0;
const CHART_W: f32 = 260.0;
const CHART_H: f32 = 96.0;
const BUBBLE_SIZE: f32 = 220.0;
const BINDER_WIDTH_COMPACT: f32 = 344.0;
const BINDER_WIDTH_WIDE: f32 = 368.0;

pub(crate) fn library_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let toolbar = build_library_toolbar(sig.clone(), snap, palette);

    if snap.recipes.is_empty() {
        return WidgetNode::container(vec![
            toolbar,
            WidgetNode::text("No recipes yet — import a .mise bundle or reload the StarterPack.")
                .with_style(Typography::BODY.with_color(palette.ink_secondary)),
        ])
        .with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap: layout.section_gap,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        });
    }

    let plates_section = build_plate_grid(sig.clone(), snap, layout);
    let overview_tiles = build_overview_tiles(sig.clone(), palette, layout);
    let insights_row = build_insights_row(sig.clone(), snap, palette, layout);

    let mut sections = vec![toolbar];
    // Progressive disclosure (ADR-0008): hide developer plugin toolbox for mainstream C1/A users.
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
    sections.push(plates_section);
    if NativeAdPolicy::should_render_ad(
        snap.entitlement,
        AdScreenContext::Library,
        NativeAdPlacement::RecipeFeed,
    ) {
        let card = NativeAdCard::sponsored_sample(NativeAdPlacement::RecipeFeed);
        sections.push(crate::views::native_ad_card(&card, sig, palette));
    }
    sections.push(overview_tiles);
    sections.push(insights_row);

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

fn build_library_toolbar(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let sig_import = sig.clone();
    let sig_reload = sig;
    let collection_summary = if snap.collections.is_empty() {
        format!("共 {} 道私房菜谱", snap.recipes.len())
    } else {
        let names: Vec<&str> = snap
            .collections
            .iter()
            .take(4)
            .map(|c| c.name.as_str())
            .collect();
        format!(
            "{} 道菜谱 · {} 个合集（{}）",
            snap.recipes.len(),
            snap.collections.len(),
            names.join("、")
        )
    };

    let controls_row = WidgetNode::container(vec![
        WidgetNode::container(vec![
            WidgetNode::text("本地私房库")
                .with_style(Typography::CAPTION.with_color(palette.accent_sage)),
            WidgetNode::text(collection_summary)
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
        }),
        WidgetNode::container(vec![
            TapPill::outlined(
                "导入菜谱包",
                palette.surface,
                palette.ink_primary,
                palette.divider,
                move || {
                    sig_import.update(|st| import_bundle_in_state(st, None));
                },
            ),
            TapPill::node(
                "重载预置菜谱",
                palette.accent_sage,
                palette.timer_tray_fg,
                move || {
                    sig_reload.update(reload_starter_pack_in_state);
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
            ..Style::empty()
        }),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let mut nodes = vec![controls_row];
    if let Some(ref banner) = snap.status_banner {
        nodes.push(
            WidgetNode::text(banner.clone())
                .with_style(Typography::CALLOUT.with_color(palette.accent_terracotta)),
        );
    }

    WidgetNode::container(nodes).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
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

fn build_plate_grid(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    layout: LayoutMetrics,
) -> WidgetNode {
    let items = snap
        .recipes
        .iter()
        .map(|r| {
            PlateItem::new(r.title.clone()).subtitle(format!(
                "{} ingredients · {} steps",
                r.ingredients.len(),
                r.steps.len()
            ))
        })
        .collect();
    let ids: Vec<_> = snap.recipes.iter().map(|r| r.id).collect();
    let grid = PlateGrid::new(items)
        .columns(layout.feed_columns + 1)
        .plate_size(PLATE_SIZE)
        .on_select(move |index| {
            let Some(&rid) = ids.get(index) else {
                return;
            };
            sig.update(|st| {
                st.select_recipe(rid);
                st.screen = MiseScreen::RecipeDetail;
            });
        });

    WidgetNode::container(vec![WidgetNode::component(grid)]).with_style(Style {
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_overview_tiles(
    sig: Signal<MiseUiState>,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let cell = if layout.is_compact() {
        // Two cells plus one gap span the page width minus its margins.
        ((layout.viewport_width - layout.page_margin * 2.0 - TILE_GAP) / 2.0).max(TILE_CELL_COMPACT)
    } else {
        TILE_CELL_WIDE
    };
    let grid_cols = if layout.is_compact() { 2 } else { 4 };

    let weekly_bars = MiniBarChart::new(vec![
        ("M".into(), 1.0),
        ("T".into(), 2.0),
        ("W".into(), 1.0),
        ("T".into(), 0.0),
        ("F".into(), 2.0),
        ("S".into(), 3.0),
        ("S".into(), 1.0),
    ])
    .highlight(5)
    .size(CHART_W, CHART_H)
    .bar_color(palette.surface_muted)
    .highlight_color(palette.accent_terracotta)
    .semantic_key(SemanticKey::new("mise/library/weekly_bars").expect("valid key"));

    let sig_cook = sig.clone();
    let rhythm_tile = WidgetTile::new(WidgetNode::component(weekly_bars))
        .title("10 dishes · this week")
        .caption("Peak cooking day: Sat (3 dishes)")
        .accent_action("Cook", move || {
            sig_cook.update(|s| s.screen = MiseScreen::Cooking);
        })
        .size(TileSize::Medium)
        .cell(cell, TILE_GAP)
        .background(palette.surface)
        .semantic_key(SemanticKey::new("mise/library/rhythm_tile").expect("valid key"))
        .into_node();

    let prep_dots = DotMeter::new(vec![
        DotState::Filled,
        DotState::Filled,
        DotState::Filled,
        DotState::Filled,
        DotState::Filled,
        DotState::Accent,
        DotState::Empty,
    ])
    .filled_color(palette.accent_sage)
    .accent_color(palette.accent_terracotta)
    .empty_color(palette.divider)
    .legend(vec![
        ("Cooked".into(), DotState::Filled),
        ("Today".into(), DotState::Accent),
        ("Planned".into(), DotState::Empty),
    ])
    .semantic_key(SemanticKey::new("mise/library/prep_dots").expect("valid key"));

    let sig_draft = sig;
    let meal_tile = WidgetTile::new(WidgetNode::component(prep_dots))
        .title("5 of 7 days cooked")
        .caption("Weekly kitchen streak on track")
        .accent_action("AI Plan", move || {
            sig_draft.update(|s| s.screen = MiseScreen::DraftReview);
        })
        .size(TileSize::Medium)
        .cell(cell, TILE_GAP)
        .background(palette.surface)
        .semantic_key(SemanticKey::new("mise/library/meal_tile").expect("valid key"))
        .into_node();

    let tile_grid = TileGrid::new(vec![rhythm_tile, meal_tile])
        .columns(grid_cols)
        .cell(cell)
        .gap(TILE_GAP)
        .into_node();

    WidgetNode::container(vec![
        WidgetNode::text("KITCHEN RHYTHM")
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
        tile_grid,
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
    })
}

fn build_insights_row(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let cuisine_items = vec![
        BubbleItem::new("Sichuan", "4 dishes", 4.0).color(palette.accent_terracotta),
        BubbleItem::new("Home Stew", "3 dishes", 3.0).color(palette.accent_sage),
        BubbleItem::new("Baking", "2 dishes", 2.0).color(palette.ink_secondary),
        BubbleItem::new("Japanese", "2 dishes", 2.0).color(palette.timer_tray_bg),
    ];
    let selected_note = match snap.selected_bubble {
        Some(0) => "Sichuan · bold spices & wok-hei weeknight staples",
        Some(1) => "Home Stew · slow-simmered comfort bowls",
        Some(2) => "Baking · Basque cheesecake & sourdough notes",
        Some(3) => "Japanese · dashi-forward quick rice bowls",
        _ => "Tap any bubble to inspect your cookbook flavour balance",
    };

    let sig_bubble = sig.clone();
    let bubbles = BubblePack::new(cuisine_items)
        .size(BUBBLE_SIZE, BUBBLE_SIZE)
        .selected(snap.selected_bubble)
        .envelope_color(palette.surface_muted)
        .text_color(palette.timer_tray_fg)
        .on_select(move |idx| {
            sig_bubble.update(|st| {
                st.selected_bubble = if st.selected_bubble == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            });
        })
        .semantic_key(SemanticKey::new("mise/library/cuisine_bubbles").expect("valid key"));

    let bubble_card = WidgetNode::container(vec![
        WidgetNode::text("FLAVOUR PROFILE")
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
        WidgetNode::text("Cookbook Breakdown")
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
        WidgetNode::component(bubbles),
        WidgetNode::text(selected_note)
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::all(Space::MD)),
        flex_grow: layout.uses_split_detail.then_some(1.0),
        width_percent: (!layout.uses_split_detail).then_some(100.0),
        ..Style::empty()
    });

    let selected_day_sig = Signal::new(snap.selected_log_day);
    let sig_day = sig;
    let calendar = MonthCalendar::new(2026, 12)
        .today(2026, 12, 26)
        .selected(selected_day_sig)
        .marked(snap.logged_days.clone())
        .badges(vec![
            ((2026, 12, 25), "2x".into()),
            ((2026, 12, 26), "1x".into()),
        ])
        .week_start(Weekday::Monday)
        .accent_color(palette.accent_terracotta)
        .on_select(move |day| {
            sig_day.update(|st| st.selected_log_day = Some(day));
        })
        .semantic_key(SemanticKey::new("mise/library/cook_calendar").expect("valid key"));

    let day_caption = match snap.selected_log_day {
        Some((y, m, d)) if snap.logged_days.contains(&(y, m, d)) => {
            format!("{y}-{m:02}-{d:02} · Cooked 川味麻婆豆腐 (CookLog saved)")
        }
        Some((y, m, d)) => format!("{y}-{m:02}-{d:02} · No cook log yet"),
        None => "Select a day to review CookLog history".into(),
    };

    let binder_content = WidgetNode::container(vec![
        WidgetNode::text("COOK LOG JOURNAL")
            .with_style(Typography::CAPTION.with_color(palette.accent_sage)),
        WidgetNode::component(calendar),
        WidgetNode::text(day_caption)
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        ..Style::empty()
    });

    let binder_width = if layout.is_compact() {
        BINDER_WIDTH_COMPACT
    } else {
        BINDER_WIDTH_WIDE
    };
    let binder = SpiralBinder::new(binder_content)
        .width(binder_width)
        .paper_color(palette.surface)
        .ring_color(palette.ink_secondary)
        .into_node();

    WidgetNode::container(vec![bubble_card, binder]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: if layout.uses_split_detail {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            cross_align: FlexAlign::Start,
            gap: layout.pane_gap,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
