//! Zero-WebView native renderer for declarative `mise.ui_slot` plugin contributions
//! (`recipe_detail_footer`, `library_sidebar_tab`, `cook_session_overlay`).
//!
//! Strictly uses Mise's registered Light / Warm Charcoal Dark Design Tokens (`EditorialPalette`,
//! `Space`, `Radius`, `Typography`, `Elevation`) and dispatches every plugin button through the
//! capability-gated `MisePluginHost` + `KernelPluginBridge` boundary.

use ironside_core::component::{WidgetNode, WidgetSemantics};
use ironside_core::geometry::Insets;
use ironside_core::semantic::{SemanticKey, SemanticRole};
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};
use ironside_reactivity::Signal;
use ironside_widget::{Badge, Tone};
use mise_plugins::{ActiveUiSlotContribution, ButtonEmphasis, UiNode, UiSlotId};

use crate::controls::{TapPill, card_border};
use crate::persistence::dispatch_plugin_slot_action_in_state;
use crate::state::MiseUiState;
use crate::theme::{EditorialPalette, Elevation, Radius, Space, Typography};

/// Renders all active declarative contributions for `slot`, or returns `None` when empty
/// (ensuring zero stale placeholders when plugins deactivate, unload, or fail).
pub(crate) fn render_ui_slot_panel(
    slot: UiSlotId,
    contributions: &[ActiveUiSlotContribution],
    sig: Signal<MiseUiState>,
    palette: EditorialPalette,
) -> Option<WidgetNode> {
    if contributions.is_empty() {
        return None;
    }

    let slot_heading = match slot {
        UiSlotId::RecipeDetailFooter => "PLUGIN EXTENSIONS · RECIPE FOOTER",
        UiSlotId::LibrarySidebarTab => "PLUGIN EXTENSIONS · LIBRARY TOOLBOX",
        UiSlotId::CookSessionOverlay => "PLUGIN EXTENSIONS · COOK OVERLAY",
    };

    let mut cards = vec![
        WidgetNode::text(slot_heading)
            .with_style(Typography::CAPTION.with_color(palette.accent_terracotta)),
    ];

    for entry in contributions {
        cards.push(render_contribution_card(entry, sig.clone(), palette));
    }

    let slot_key = SemanticKey::new(format!("mise/plugin_slot/{}", slot.as_str()))
        .expect("valid plugin slot semantic key");

    Some(
        WidgetNode::container(cards)
            .with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Stretch,
                    gap: Space::XS,
                    ..FlexLayout::default()
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            })
            .semantics(
                WidgetSemantics::new(slot_key, SemanticRole::Region).with_label(slot_heading),
            ),
    )
}

fn render_contribution_card(
    entry: &ActiveUiSlotContribution,
    sig: Signal<MiseUiState>,
    palette: EditorialPalette,
) -> WidgetNode {
    let mut header_nodes = vec![
        WidgetNode::text(entry.contribution.title.clone())
            .with_style(Typography::TITLE_SM.with_color(palette.ink_primary)),
    ];
    if let Some(ref badge) = entry.contribution.badge {
        header_nodes.push(WidgetNode::component(
            Badge::new(badge.clone()).tone(Tone::Info),
        ));
    }

    let header = WidgetNode::container(header_nodes).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        width_percent: Some(100.0),
        ..Style::empty()
    });

    let mut body_nodes = vec![header];
    for node in &entry.contribution.nodes {
        body_nodes.push(render_ui_node(
            node,
            &entry.plugin_key,
            sig.clone(),
            palette,
        ));
    }

    if entry.island_authorized {
        if let Some(ref island) = entry.contribution.native_island {
            let label = island
                .title
                .clone()
                .unwrap_or_else(|| island.host_kind.clone());
            let island_key = SemanticKey::new(island.semantic_key.clone()).unwrap_or_else(|_| {
                SemanticKey::new("mise/plugin_slot/native_island").expect("fallback key")
            });
            body_nodes.push(
                WidgetNode::container(vec![
                    WidgetNode::text("NATIVE ISLAND")
                        .with_style(Typography::CAPTION.with_color(palette.accent_sage)),
                    WidgetNode::text(format!("{label} · {}", island.host_kind))
                        .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                ])
                .with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        cross_align: FlexAlign::Start,
                        gap: Space::XXS,
                        ..FlexLayout::default()
                    })),
                    background_color: Some(palette.surface),
                    border: Some(card_border(palette)),
                    corner_radius: Some(Radius::SM),
                    padding: Some(Insets::all(Space::SM)),
                    width_percent: Some(100.0),
                    ..Style::empty()
                })
                .semantics(
                    WidgetSemantics::new(island_key, SemanticRole::Region).with_label(label),
                ),
            );
        }
    }

    WidgetNode::container(body_nodes).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Start,
            gap: Space::SM,
            ..FlexLayout::default()
        })),
        background_color: Some(palette.surface_muted),
        border: Some(card_border(palette)),
        box_shadow: Some(Elevation::card(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::all(Space::MD)),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

fn render_ui_node(
    node: &UiNode,
    plugin_key: &str,
    sig: Signal<MiseUiState>,
    palette: EditorialPalette,
) -> WidgetNode {
    match node {
        UiNode::Card {
            title,
            subtitle,
            children,
        } => {
            let mut rows = vec![
                WidgetNode::text(title.clone())
                    .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_primary)),
            ];
            if let Some(sub) = subtitle {
                rows.push(
                    WidgetNode::text(sub.clone())
                        .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                );
            }
            if !children.is_empty() {
                let child_nodes: Vec<WidgetNode> = children
                    .iter()
                    .map(|c| render_ui_node(c, plugin_key, sig.clone(), palette))
                    .collect();
                rows.push(WidgetNode::container(child_nodes).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Row,
                        cross_align: FlexAlign::Start,
                        gap: Space::MD,
                        ..FlexLayout::default()
                    })),
                    flex_wrap: Some(FlexWrap::Wrap),
                    width_percent: Some(100.0),
                    ..Style::empty()
                }));
            }
            WidgetNode::container(rows).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XS,
                    ..FlexLayout::default()
                })),
                background_color: Some(palette.surface),
                border: Some(card_border(palette)),
                corner_radius: Some(Radius::SM),
                padding: Some(Insets::all(Space::SM)),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        }
        UiNode::Metric {
            label,
            value,
            caption,
        } => {
            let mut rows = vec![
                WidgetNode::text(label.to_uppercase())
                    .with_style(Typography::CAPTION.with_color(palette.ink_secondary)),
                WidgetNode::text(value.clone())
                    .with_style(Typography::TITLE_SM.with_color(palette.accent_terracotta)),
            ];
            if let Some(cap) = caption {
                rows.push(
                    WidgetNode::text(cap.clone())
                        .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                );
            }
            WidgetNode::container(rows).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XXS,
                    ..FlexLayout::default()
                })),
                ..Style::empty()
            })
        }
        UiNode::List { heading, items } => {
            let mut rows = Vec::new();
            if let Some(h) = heading {
                rows.push(
                    WidgetNode::text(h.clone())
                        .with_style(Typography::CALLOUT_STRONG.with_color(palette.ink_primary)),
                );
            }
            for item in items {
                rows.push(
                    WidgetNode::text(format!("• {item}"))
                        .with_style(Typography::CALLOUT.with_color(palette.ink_secondary)),
                );
            }
            WidgetNode::container(rows).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Column,
                    cross_align: FlexAlign::Start,
                    gap: Space::XXS,
                    ..FlexLayout::default()
                })),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        }
        UiNode::ActionButton {
            label,
            action,
            params,
            emphasis,
        } => {
            let pkey = plugin_key.to_string();
            let act = action.clone();
            let prm = params.clone();
            let on_click = move || {
                let pkey = pkey.clone();
                let act = act.clone();
                let prm = prm.clone();
                sig.update(move |st| {
                    dispatch_plugin_slot_action_in_state(st, &pkey, &act, prm.clone());
                });
            };
            let pill = match emphasis {
                ButtonEmphasis::Primary => TapPill::node(
                    label.clone(),
                    palette.accent_terracotta,
                    palette.timer_tray_fg,
                    on_click,
                ),
                ButtonEmphasis::Secondary => TapPill::node(
                    label.clone(),
                    palette.accent_sage,
                    palette.timer_tray_fg,
                    on_click,
                ),
                ButtonEmphasis::Quiet => TapPill::outlined(
                    label.clone(),
                    palette.surface,
                    palette.ink_primary,
                    palette.divider,
                    on_click,
                ),
            };
            WidgetNode::container(vec![pill]).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    cross_align: FlexAlign::Center,
                    gap: Space::XS,
                    ..FlexLayout::default()
                })),
                ..Style::empty()
            })
        }
    }
}
