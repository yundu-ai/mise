//! Immersive `CookSession` kitchen focus view:
//! - Session & countdown circular gauges via `mise_ui::charts::GaugeRing`
//! - Hands-free step-by-step paging via `mise_ui::overlays::PagedArrows`
//! - Custom timer dial via `mise_ui::inputs::ArcDial`

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::semantic::SemanticKey;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use ironside_widget::{Badge, Divider, Tone};
use mise_core::CookingTimer;
use mise_plugins::UiSlotId;
use mise_ui::charts::{GaugeRing, GaugeStyle};
use mise_ui::inputs::ArcDial;
use mise_ui::overlays::{PageEntry, PagedArrows};

use crate::controls::{TapPill, card_border};
use crate::state::MiseUiState;
use crate::theme::{
    ControlSize, EditorialPalette, Elevation, LayoutMetrics, Radius, Space, Typography,
};

const GAUGE_SIZE: f32 = 108.0;
const DIAL_WIDTH_COMPACT: f32 = 280.0;
const DIAL_WIDTH_WIDE: f32 = 360.0;

pub(crate) fn cook_session_view(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let gauges = build_gauges_row(snap, palette);
    let step_pager = build_step_pager(sig.clone(), snap, palette);
    let timer_dial = build_timer_dial(sig.clone(), snap, palette, layout);

    let mut children = vec![
        WidgetNode::component(Badge::new("Active Dishes").tone(Tone::Success)),
        WidgetNode::text("Hands-Free Kitchen Focus")
            .with_style(Typography::TITLE_MD.with_color(palette.ink_primary)),
        gauges,
    ];
    if let Some(overlay_slot) = crate::views::render_ui_slot_panel(
        UiSlotId::CookSessionOverlay,
        &snap.cook_overlay_slots,
        sig,
        palette,
    ) {
        children.push(WidgetNode::component(Divider::horizontal()));
        children.push(overlay_slot);
    }
    children.extend([
        WidgetNode::component(Divider::horizontal()),
        step_pager,
        WidgetNode::component(Divider::horizontal()),
        timer_dial,
    ]);

    WidgetNode::container(children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: Space::MD,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(layout.card_insets()),
        max_width: Some(ControlSize::READING_MAX_WIDTH),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_gauges_row(snap: &MiseUiState, palette: EditorialPalette) -> WidgetNode {
    let mut ring_nodes = Vec::new();

    if let Some(session) = snap.active_sessions.first() {
        let total_steps = snap
            .selected_recipe()
            .map(|r| r.steps.len())
            .unwrap_or(1)
            .max(1);
        let current = (snap.active_cook_step + 1).min(total_steps);
        let frac = current as f32 / total_steps as f32;
        let progress_ring = GaugeRing::new(frac, format!("{current}/{total_steps}"))
            .caption("Steps")
            .style(GaugeStyle::Arc)
            .size(GAUGE_SIZE)
            .fill_color(palette.accent_sage)
            .track_color(palette.surface_muted)
            .semantic_key(SemanticKey::new("mise/cooking/step_gauge").expect("valid key"));
        ring_nodes.push(WidgetNode::component(progress_ring));

        let servings_ring = GaugeRing::new(1.0, format!("{:.0}x", session.target_servings))
            .caption("Servings")
            .style(GaugeStyle::Ring)
            .size(GAUGE_SIZE)
            .fill_color(palette.accent_terracotta)
            .track_color(palette.surface_muted)
            .knob(false)
            .semantic_key(SemanticKey::new("mise/cooking/servings_gauge").expect("valid key"));
        ring_nodes.push(WidgetNode::component(servings_ring));
    }

    if let Some(timer) = snap.tray_timers.first() {
        let rem_secs = timer.remaining_ms / 1_000;
        let total_secs = (timer.total_duration_ms / 1_000).max(1);
        let frac = (rem_secs as f32 / total_secs as f32).clamp(0.0, 1.0);
        let timer_ring = GaugeRing::new(frac, format!("{:02}:{:02}", rem_secs / 60, rem_secs % 60))
            .caption(timer.label.clone())
            .style(GaugeStyle::Dotted)
            .size(GAUGE_SIZE)
            .fill_color(palette.accent_terracotta)
            .track_color(palette.divider)
            .semantic_key(SemanticKey::new("mise/cooking/timer_gauge").expect("valid key"));
        ring_nodes.push(WidgetNode::component(timer_ring));
    }

    if ring_nodes.is_empty() {
        return WidgetNode::text("Start a CookSession from any recipe to track progress")
            .with_style(Typography::CALLOUT.with_color(palette.ink_secondary));
    }

    WidgetNode::container(ring_nodes).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::Start,
            cross_align: FlexAlign::Center,
            gap: Space::LG,
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn build_step_pager(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let pages: Vec<PageEntry> = match snap.selected_recipe() {
        Some(recipe) if !recipe.steps.is_empty() => recipe
            .steps
            .iter()
            .enumerate()
            .map(|(idx, step)| {
                let caption = format!(
                    "Step {} of {} · {}",
                    idx + 1,
                    recipe.steps.len(),
                    recipe.title
                );
                let text = step.instruction.clone();
                let dur = step
                    .suggested_duration_secs
                    .map(|s| format!("Suggested: {} min", (s / 60).max(1)))
                    .unwrap_or_else(|| "Visual cue · no fixed timer".into());
                PageEntry::new(caption, move || {
                    WidgetNode::container(vec![
                        WidgetNode::text(text.clone())
                            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
                        WidgetNode::text(dur.clone())
                            .with_style(Typography::CALLOUT.with_color(palette.accent_sage)),
                    ])
                    .with_style(Style {
                        layout: Some(LayoutMode::Flex(FlexLayout {
                            direction: FlexDirection::Column,
                            cross_align: FlexAlign::Center,
                            gap: Space::XS,
                            ..FlexLayout::default()
                        })),
                        background_color: Some(palette.surface_muted),
                        corner_radius: Some(Radius::MD),
                        padding: Some(Insets::all(Space::MD)),
                        width_percent: Some(100.0),
                        ..Style::empty()
                    })
                })
            })
            .collect(),
        _ => vec![PageEntry::new("No active steps", move || {
            WidgetNode::text("Select a recipe from Library to step through instructions.")
                .with_style(Typography::BODY.with_color(palette.ink_secondary))
        })],
    };

    let page_sig = Signal::new(snap.active_cook_step.min(pages.len().saturating_sub(1)));
    let pager = PagedArrows::new(pages, page_sig)
        .accent_color(palette.accent_terracotta)
        .on_change(move |idx| {
            sig.update(|st| st.active_cook_step = idx);
        })
        .semantic_key(SemanticKey::new("mise/cooking/step_pager").expect("valid key"));

    WidgetNode::component(pager)
}

fn build_timer_dial(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
) -> WidgetNode {
    let mins = snap.timer_dial_mins.clamp(1.0, 60.0);
    let dial_sig = Signal::new(mins);
    let sig_dial = sig.clone();
    let dial_width = if layout.is_compact() {
        DIAL_WIDTH_COMPACT
    } else {
        DIAL_WIDTH_WIDE
    };

    let dial = ArcDial::new(dial_sig)
        .range(1.0, 60.0)
        .step(1.0)
        .major_every(5)
        .width(dial_width)
        .format(|v| format!("{v:.0}m"))
        .subtitle(|v| format!("{} seconds · drag or use arrow keys", (v * 60.0) as u32))
        .pointer_color(palette.accent_terracotta)
        .label("Kitchen Timer Duration")
        .on_change(move |v| {
            sig_dial.update(|st| st.timer_dial_mins = v);
        })
        .semantic_key(SemanticKey::new("mise/cooking/timer_dial").expect("valid key"));

    let duration_secs = (mins.round() as u32).max(1) * 60;
    let start_label = format!("+ Start {:.0}m Timer", mins.round());
    let sig_timer = sig;

    WidgetNode::container(vec![
        WidgetNode::text("QUICK KITCHEN TIMER")
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
        WidgetNode::component(dial),
        TapPill::cook_action(
            start_label,
            palette.accent_terracotta,
            palette.timer_tray_fg,
            move || {
                if let Ok(timer) = CookingTimer::start("Simmer", duration_secs, None, None, 3_000) {
                    sig_timer.update(|st| st.tray_timers.push(timer));
                }
            },
        ),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
