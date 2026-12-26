use ironside_core::component::WidgetNode;
use ironside_core::style::{Color, GridTrack};

use super::{
    PlateGrid, PlateItem, ReceiptCard, SpiralBinder, StackItem, TileGrid, TileSize,
    placeholder_color, ring_positions, toggled,
};

#[test]
fn toggle_opens_switches_and_collapses() {
    assert_eq!(toggled(None, 2), Some(2));
    assert_eq!(toggled(Some(1), 2), Some(2));
    assert_eq!(toggled(Some(2), 2), None);
}

#[test]
fn stack_item_builder() {
    let item = StackItem::new("Flight", "SFO → HND", WidgetNode::empty).glyph("✈");
    assert_eq!(item.glyph.as_deref(), Some("✈"));
    assert!(matches!((item.body)(), WidgetNode::Empty));
}

#[test]
fn receipt_counts_sections_and_summarises() {
    let bare = ReceiptCard::new("Shop");
    assert_eq!(bare.section_count(), 1);
    let full = ReceiptCard::new("Nordlit Coffee")
        .subtitle("214 Harbor St")
        .meta("Nov 18, 2026", "9:42 AM")
        .meta("Order #2231", "Table 6")
        .line("Flat white", "$4.50")
        .line("Oat cappuccino", "$5.25")
        .summary("Subtotal", "$17.50")
        .total("Total", "$18.90")
        .footer("Visa •••• 4821", "Auth 049812");
    assert_eq!(full.section_count(), 6);
    assert_eq!(
        full.accessible_value(),
        "Nordlit Coffee, 2 items, Total $18.90"
    );
}

#[test]
fn ring_positions_are_even_and_inset() {
    let xs = ring_positions(200.0, 4);
    assert_eq!(xs.len(), 4);
    assert!(xs[0] > 0.0 && xs[3] < 200.0);
    let d = xs[1] - xs[0];
    assert!(xs.windows(2).all(|w| (w[1] - w[0] - d).abs() < 1e-4));
    assert!((xs[0] + xs[3] - 200.0).abs() < 1e-4, "symmetric");
    assert!(ring_positions(200.0, 0).is_empty());
    assert!(ring_positions(f32::NAN, 3).is_empty());
}

#[test]
fn binder_draws_hole_and_loop_per_ring() {
    let vg = SpiralBinder::new(WidgetNode::empty())
        .rings(7)
        .width(280.0)
        .build_ring_data(Color::white(), Color::black());
    assert_eq!(vg.primitives.len(), 14);
    assert_eq!(vg.view_box[2], 280.0);
}

#[test]
fn tile_sizes_span_cells() {
    assert_eq!(TileSize::Small.dimensions(100.0, 10.0), (100.0, 100.0));
    assert_eq!(TileSize::Medium.dimensions(100.0, 10.0), (210.0, 100.0));
    assert_eq!(TileSize::Wide.span(), (4, 1));
    let grid = TileGrid::new(Vec::new())
        .columns(0)
        .gap(f32::NAN)
        .cell(80.0)
        .columns(4);
    let layout = grid.layout();
    assert_eq!(layout.columns, vec![GridTrack::Px(80.0); 4]);
    assert_eq!(layout.column_gap, super::TILE_GAP);
}

#[test]
fn plate_grid_columns_and_placeholders() {
    let grid = PlateGrid::new(vec![PlateItem::new("Gimbap").subtitle("Had 5 times")])
        .columns(0)
        .plate_size(f32::INFINITY);
    assert_eq!(grid.layout().columns.len(), 1);
    assert_eq!(
        placeholder_color(0),
        placeholder_color(super::PLATE_PLACEHOLDERS.len())
    );
    assert_ne!(placeholder_color(0), placeholder_color(1));
}
