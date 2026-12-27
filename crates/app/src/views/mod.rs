//! GPU-rendered editorial views following `DESIGN.md` (Apple HIG primary language + M3
//! adaptive breakpoints & canonical layouts). Zero magic numbers: all spacing, radii,
//! typography, and control dimensions come from `crate::theme`.

mod chrome;
mod cooking;
mod detail;
mod drafts;
mod library;
mod plugins;

pub(crate) use chrome::{floating_dock_bar, global_timer_tray, header_bar, nav_bar};
pub(crate) use cooking::cook_session_view;
pub(crate) use detail::detail_view;
pub(crate) use drafts::draft_review_view;
pub(crate) use library::library_view;
pub(crate) use plugins::render_ui_slot_panel;
