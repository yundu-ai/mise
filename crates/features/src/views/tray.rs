//! Dynamic-Island-inspired compact floating dark-glass `CookingTimer` pill shared across
//! Desktop and Mobile shells.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style};

use crate::icons::{MiseIcon, mise_icon_node};
use crate::state::MiseUiState;
use crate::theme::{EditorialPalette, Elevation, Material, Radius, Space, Typography};

/// Compact centered floating dark-glass timer pill displayed while any cooking timer is active.
pub fn global_timer_tray(snap: &MiseUiState, palette: EditorialPalette) -> WidgetNode {
    let summary = snap
        .tray_timers
        .iter()
        .map(|t| {
            let secs = t.remaining_ms / 1_000;
            format!("{} {:02}:{:02}", t.label, secs / 60, secs % 60)
        })
        .collect::<Vec<_>>()
        .join(" · ");

    let pulse_dot = WidgetNode::container(vec![]).with_style(Style {
        background_color: Some(palette.accent_terracotta),
        corner_radius: Some(Radius::PILL),
        width: Some(Space::XS),
        height: Some(Space::XS),
        flex_shrink: Some(0.0),
        ..Style::empty()
    });

    let leading = WidgetNode::container(vec![
        pulse_dot,
        mise_icon_node(MiseIcon::Timer, 15.0, palette.timer_tray_fg),
        WidgetNode::text(snap.i18n.t("tray-timer-running"))
            .with_style(Typography::CAPTION.with_color(palette.photo_ink_muted)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        ..Style::empty()
    });

    let pill = WidgetNode::container(vec![
        leading,
        WidgetNode::text(summary)
            .with_style(Typography::CALLOUT_STRONG.with_color(palette.timer_tray_fg)),
    ])
    .with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: Space::MD,
        })),
        background_color: Some(palette.timer_tray_bg),
        border: Some(Material::glass_border(palette)),
        backdrop_blur: Some(Material::BLUR_CHROME),
        box_shadow: Some(Elevation::floating_tray(palette)),
        corner_radius: Some(Radius::PILL),
        padding: Some(Insets::new(Space::SM, Space::MD, Space::SM, Space::MD)),
        ..Style::empty()
    });

    WidgetNode::container(vec![pill]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::Center,
            cross_align: FlexAlign::Center,
            gap: 0.0,
        })),
        padding: Some(Insets::new(Space::XXS, Space::MD, Space::XS, Space::MD)),
        width_percent: Some(100.0),
        flex_shrink: Some(0.0),
        ..Style::empty()
    })
}
