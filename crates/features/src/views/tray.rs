//! Persistent compact floating `CookingTimer` tray shared across Desktop and Mobile shells.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Style};

use crate::icons::{MiseIcon, icon_node};
use crate::state::MiseUiState;
use crate::theme::{EditorialPalette, Elevation, Radius, Space, Typography};

/// Compact floating timer banner displayed while any cooking timer is actively visible.
pub fn global_timer_tray(snap: &MiseUiState, palette: EditorialPalette) -> WidgetNode {
    let summary = snap
        .tray_timers
        .iter()
        .map(|t| {
            let secs = t.remaining_ms / 1_000;
            format!("{} {:02}:{:02}", t.label, secs / 60, secs % 60)
        })
        .collect::<Vec<_>>()
        .join("  ·  ");

    let caption = WidgetNode::container(vec![
        icon_node(MiseIcon::Clock, palette.timer_tray_fg, 15.0),
        WidgetNode::text(snap.i18n.t("tray-timer-running"))
            .with_style(Typography::CAPTION.with_color(palette.timer_tray_fg)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XXS,
            ..FlexLayout::default()
        })),
        ..Style::empty()
    });

    WidgetNode::container(vec![
        caption,
        WidgetNode::text(summary)
            .with_style(Typography::CALLOUT_STRONG.with_color(palette.timer_tray_fg)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::SM,
        })),
        flex_wrap: Some(FlexWrap::Wrap),
        background_color: Some(palette.timer_tray_bg),
        box_shadow: Some(Elevation::floating_tray(palette)),
        corner_radius: Some(Radius::LG),
        padding: Some(Insets::new(Space::SM, Space::MD, Space::SM, Space::MD)),
        margin: Some(Insets::new(Space::XXS, Space::MD, Space::XS, Space::MD)),
        flex_shrink: Some(0.0),
        ..Style::empty()
    })
}
