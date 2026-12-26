//! Data visualisation controls built on Ironside vector primitives.

mod bars;
pub mod bubble_pack;
mod bubbles;
pub mod circular_gauge;
mod dots;
mod gauge;
mod pack;
mod paint;

#[cfg(test)]
mod tests;

pub use bars::{BarColors, MiniBarChart};
pub use bubble_pack::{
    BubbleItem as HierarchyBubbleItem, BubblePackChart, BubblePlacement, pack_bubbles,
};
pub use bubbles::{BubbleItem, BubblePack};
pub use circular_gauge::{CircularGauge, GaugeVariant};
pub use dots::{DotColors, DotMeter, DotState};
pub use gauge::{GaugeRing, GaugeStyle};
pub use pack::{PackedCircle, hit_test, pack_circles};
