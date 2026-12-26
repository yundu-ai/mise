//! Fractional ordering helpers for conflict-free reordering of list items.

/// Computes a deterministic midpoint position between optional neighbors.
pub fn position_between(prev: Option<f64>, next: Option<f64>) -> f64 {
    match (prev, next) {
        (None, None) => 1024.0,
        (Some(p), None) => p + 1024.0,
        (None, Some(n)) => n - 1024.0,
        (Some(p), Some(n)) => (p + n) * 0.5,
    }
}
