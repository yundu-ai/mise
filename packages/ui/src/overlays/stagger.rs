//! Staggered fan-out motion curve used by [`super::ActionFan`].

use crate::vector::unit;

/// Fraction of the open animation used to stagger tile start times.
const STAGGER_SPAN: f32 = 0.35;
/// Horizontal distance (px per index from the row centre) a tile travels while fanning out.
const FAN_SPREAD: f32 = 48.0;
/// Vertical distance (px) a tile rises from while fanning out.
const FAN_DROP: f32 = 24.0;

/// Eased (`0.0..=1.0`) appearance of tile `index` of `count` at overall `progress`.
pub fn stagger_ease(index: usize, count: usize, progress: f32) -> f32 {
    let count = count.max(1);
    let index = index.min(count - 1);
    let delay = if count > 1 {
        STAGGER_SPAN * index as f32 / (count - 1) as f32
    } else {
        0.0
    };
    let local = unit((unit(progress) - delay) / (1.0 - STAGGER_SPAN));
    1.0 - (1.0 - local).powi(3)
}

/// Translation `(dx, dy)` of tile `index` of `count` at `progress` (`0` = collapsed, `1` = rest).
///
/// Tiles start gathered towards the row centre and slightly raised, then settle at `(0, 0)`
/// one after another.
pub fn stagger_offset(index: usize, count: usize, progress: f32) -> (f32, f32) {
    let remaining = 1.0 - stagger_ease(index, count, progress);
    if remaining <= 0.0 {
        return (0.0, 0.0);
    }
    let mid = (count.max(1) - 1) as f32 * 0.5;
    let dx = (mid - index.min(count.max(1) - 1) as f32) * FAN_SPREAD * remaining;
    (dx, -FAN_DROP * remaining)
}
