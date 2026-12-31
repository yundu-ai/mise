//! Each active timer is independently addressable, including on narrow screens.

use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Style};
use ironside_reactivity::Signal;

use crate::controls::{TapPill, hairline_top};
use crate::state::MiseUiState;
use crate::theme::{ControlSize, EditorialPalette, Space};

pub fn global_timer_tray(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
) -> WidgetNode {
    let rows = snap
        .tray_timers
        .iter()
        .map(|timer| {
            let id = timer.id;
            let secs = timer.remaining_ms.div_ceil(1000);
            let label = format!("{:02}:{:02} · {}", secs / 60, secs % 60, timer.label);
            let open = TapPill::chip(
                label,
                palette.timer_tray_bg,
                palette.timer_tray_fg,
                move || sig.update(|st| st.open_timer(id)),
            );
            let close = TapPill::chip(
                snap.i18n.t(if secs == 0 {
                    "cook-timer-dismiss"
                } else {
                    "cook-timer-cancel"
                }),
                palette.surface_muted,
                palette.ink_primary,
                move || sig.update(|st| st.cancel_timer(id)),
            );
            WidgetNode::container(vec![open, close]).with_style(Style {
                layout: Some(LayoutMode::Flex(FlexLayout {
                    direction: FlexDirection::Row,
                    cross_align: FlexAlign::Center,
                    main_align: FlexAlign::Center,
                    gap: Space::SM,
                })),
                flex_shrink: Some(0.0),
                width_percent: Some(100.0),
                ..Style::empty()
            })
        })
        .collect();
    WidgetNode::container(rows).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        overflow_y: Some(Overflow::Auto),
        max_height: Some(ControlSize::TOUCH_MIN_HEIGHT * 2.0 + Space::MD),
        background_color: Some(palette.canvas),
        border_sides: Some(hairline_top(palette)),
        padding: Some(Insets::new(Space::XS, Space::MD, Space::XS, Space::MD)),
        width_percent: Some(100.0),
        flex_shrink: Some(0.0),
        ..Style::empty()
    })
}
