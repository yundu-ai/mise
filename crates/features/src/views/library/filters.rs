use ironside_core::component::WidgetNode;
use ironside_core::style::{
    FlexAlign, FlexDirection, FlexLayout, FlexWrap, LayoutMode, Overflow, Style,
};
use ironside_reactivity::Signal;

use crate::controls::TapPill;
use crate::state::MiseUiState;
use crate::theme::{EditorialPalette, Space};

pub fn collection_filter_row(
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
        move || {
            sig.update(|st| {
                st.selected_collection_id = None;
                st.library_limit = MiseUiState::LIBRARY_BATCH;
                st.collections_expanded = false;
            })
        },
    ));

    let compact = snap.layout_metrics().is_compact();
    let mut categories: Vec<_> = snap.collections.iter().collect();
    let primary = ["主食", "炒菜", "蒸菜", "汤", "凉拌", "早餐"];
    if compact {
        categories.sort_by_key(|col| {
            primary
                .iter()
                .position(|&n| n == col.name)
                .unwrap_or(primary.len())
        });
    }
    let collapsed_count = if snap.viewport_width < 370.0 { 4 } else { 6 };
    let collapsible = compact && categories.len() > collapsed_count;
    if collapsible && !snap.collections_expanded {
        if let Some(index) = categories
            .iter()
            .position(|c| Some(c.id) == snap.selected_collection_id)
        {
            if index >= collapsed_count {
                categories.swap(index, collapsed_count - 1);
            }
        }
        categories.truncate(collapsed_count);
    }
    for col in categories {
        let cid = col.id;
        let active = snap.selected_collection_id == Some(cid);
        let count = snap
            .recipes
            .iter()
            .filter(|r| r.collection_ids.contains(&cid))
            .count();
        let label = if compact {
            format!("{} {count}", col.name)
        } else {
            col.name.clone()
        };
        pills.push(filter_chip(label, active, palette, move || {
            sig.update(|st| {
                st.selected_collection_id = Some(cid);
                st.library_limit = MiseUiState::LIBRARY_BATCH;
                st.collections_expanded = false;
            });
        }));
    }

    if collapsible {
        let label = if snap.collections_expanded {
            "library-collapse"
        } else {
            "library-categories"
        };
        pills.push(filter_chip(snap.i18n.t(label), false, palette, move || {
            sig.update(|s| s.collections_expanded = !s.collections_expanded)
        }));
    }

    // Single-row horizontal scrolling strip on phones when collapsed so filters never swallow 25% of the screen.
    let single_row_scroll = compact && !snap.collections_expanded;
    WidgetNode::container(pills).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Center,
            gap: Space::XS,
            ..FlexLayout::default()
        })),
        flex_wrap: Some(if single_row_scroll {
            FlexWrap::NoWrap
        } else {
            FlexWrap::Wrap
        }),
        overflow_x: single_row_scroll.then_some(Overflow::Auto),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

pub(super) fn filter_chip(
    label: String,
    active: bool,
    palette: EditorialPalette,
    on_tap: impl Fn() + 'static,
) -> WidgetNode {
    if active {
        TapPill::chip(label, palette.ink_primary, palette.canvas, on_tap)
    } else {
        TapPill::chip_outlined(
            label,
            palette.surface_glass,
            palette.ink_primary,
            palette.glass_border,
            on_tap,
        )
    }
}
