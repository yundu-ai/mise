//! GPU-rendered editorial views following `DESIGN.md` (Apple HIG primary language + M3
//! adaptive breakpoints & canonical layouts). Zero magic numbers: all spacing, radii,
//! typography, and control dimensions come from `crate::theme`.

mod capture_sync;
mod chrome;
mod cooking;
mod detail;
mod drafts;
mod household;
mod library;
mod native_ad;
mod plugins;

pub(crate) use capture_sync::inbox_and_sync_view;
pub(crate) use chrome::{floating_dock_bar, global_timer_tray, header_bar, nav_bar};
pub(crate) use cooking::cook_session_view;
pub(crate) use detail::detail_view;
pub(crate) use drafts::draft_review_view;
pub(crate) use household::{meal_plan_view, onboarding_screen, shopping_list_view};
pub(crate) use library::library_view;
pub(crate) use native_ad::native_ad_card;
pub(crate) use plugins::render_ui_slot_panel;
