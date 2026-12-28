//! Shared adaptive multi-column grid and two-pane Master-Detail primitives reused by both
//! `DesktopShell` (macOS/Win/Linux) and `MobileShell` on iPad landscape (`uses_split_detail`).

use ironside_core::component::WidgetNode;
use ironside_core::style::{FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Style};

use crate::controls::hairline_right;
use crate::theme::{ControlSize, EditorialPalette, LayoutMetrics};

/// Lays out `items` into equal-width rows of `columns` (1 on Compact, 2 on Medium/Expanded,
/// 3 on Large/ExtraLarge), padding partial trailing rows with invisible flex spacers so cards
/// maintain uniform aspect ratios without asymmetric stretching.
pub fn card_grid(items: Vec<WidgetNode>, columns: usize, gap: f32) -> WidgetNode {
    let cols = columns.max(1);
    if cols == 1 {
        return WidgetNode::container(items).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Column,
                cross_align: FlexAlign::Stretch,
                gap,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        });
    }

    let mut rows = Vec::new();
    let mut iter = items.into_iter();
    loop {
        let mut row_cells = Vec::with_capacity(cols);
        for _ in 0..cols {
            if let Some(item) = iter.next() {
                row_cells.push(WidgetNode::container(vec![item]).with_style(Style {
                    layout: Some(LayoutMode::Flex(FlexLayout {
                        direction: FlexDirection::Column,
                        cross_align: FlexAlign::Stretch,
                        gap: 0.0,
                        ..FlexLayout::default()
                    })),
                    flex_grow: Some(1.0),
                    flex_shrink: Some(1.0),
                    flex_basis: Some(0.0),
                    ..Style::empty()
                }));
            }
        }
        if row_cells.is_empty() {
            break;
        }
        while row_cells.len() < cols {
            row_cells.push(WidgetNode::container(vec![]).with_style(Style {
                flex_grow: Some(1.0),
                flex_shrink: Some(1.0),
                flex_basis: Some(0.0),
                ..Style::empty()
            }));
        }
        rows.push(WidgetNode::container(row_cells).with_style(Style {
            layout: Some(LayoutMode::Flex(FlexLayout {
                direction: FlexDirection::Row,
                cross_align: FlexAlign::Start,
                gap,
                ..FlexLayout::default()
            })),
            width_percent: Some(100.0),
            ..Style::empty()
        }));
    }

    WidgetNode::container(rows).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}

/// Canonical two-pane Master-Detail split container shared by Desktop windows and iPad landscape.
/// Keeps a fixed-width scrollable master list on the leading side and an expanding detail pane on
/// the trailing side separated by a 1pt editorial hairline divider.
pub fn master_detail_split(
    master: WidgetNode,
    detail: WidgetNode,
    layout: LayoutMetrics,
    palette: EditorialPalette,
) -> WidgetNode {
    let master_pane = WidgetNode::container(vec![master]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: layout.card_gap,
            ..FlexLayout::default()
        })),
        width: Some(ControlSize::MASTER_PANE_WIDTH),
        flex_shrink: Some(0.0),
        padding: Some(layout.master_pane_insets()),
        border_sides: Some(hairline_right(palette)),
        ..Style::empty()
    });

    let detail_pane = WidgetNode::container(vec![detail]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            cross_align: FlexAlign::Stretch,
            gap: layout.section_gap,
            ..FlexLayout::default()
        })),
        flex_grow: Some(1.0),
        flex_shrink: Some(1.0),
        flex_basis: Some(0.0),
        overflow_x: Some(Overflow::Clip),
        ..Style::empty()
    });

    WidgetNode::container(vec![master_pane, detail_pane]).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            cross_align: FlexAlign::Start,
            gap: layout.pane_gap,
            ..FlexLayout::default()
        })),
        width_percent: Some(100.0),
        ..Style::empty()
    })
}
