//! Floating overlays: action fans, verification sheets, scan frames, docks and pagers.

mod dock;
mod fan;
mod pager;
mod paint;
mod scan;
mod stagger;
mod tap;
mod verify;

#[cfg(test)]
mod tests;

pub use dock::{DockItem, FloatingDock};
pub use fan::{ActionFan, FanAction};
pub use pager::{PageDirection, PageEntry, PagedArrows, next_index};
pub use scan::{ScanFrame, corner_paths, scan_band_top};
pub use stagger::{stagger_ease, stagger_offset};
pub use verify::{CheckStep, StepState, VerificationSheet, completed, progress_label};
