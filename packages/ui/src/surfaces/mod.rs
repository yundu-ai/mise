//! Composite cards, sheets, overlays and navigation surfaces.
//!
//! Surfaces that wrap arbitrary caller content ([`GenerationCard`], [`SpiralBinder`],
//! [`WidgetTile`], [`TileGrid`]) are consuming builders turned into a `WidgetNode` with
//! `into_node()` / `WidgetNode::from`; purely data-driven ones ([`ExpandableStack`],
//! [`ReceiptCard`], [`PlateGrid`]) implement `Component`.

mod flex;
mod generation;
mod plates;
mod receipt;
mod spiral;
mod stack;
mod tap;
mod tile;

#[cfg(test)]
mod tests;

pub use generation::{
    AURORA_PALETTE, CardAction, GenerationCard, GenerationPhase, aurora_stops, aurora_vector,
    star_field, wrap_phase,
};
pub use plates::{PLATE_PLACEHOLDERS, PlateGrid, PlateItem, placeholder_color};
pub use receipt::ReceiptCard;
pub use spiral::{SpiralBinder, ring_positions};
pub use stack::{ExpandableStack, StackItem, toggled};
pub use tile::{TILE_CELL, TILE_GAP, TileGrid, TileSize, WidgetTile};
