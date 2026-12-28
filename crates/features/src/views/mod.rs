//! Pure shared business feature views (Desktop & Mobile navigation chrome live in their own shells).

mod capture_sync;
mod cooking;
mod detail;
mod drafts;
mod editor;
mod library;
mod meal_plan;
mod native_ad;
mod onboarding;
mod plugins;
mod shopping;
mod tray;

use ironside_core::component::WidgetNode;
use ironside_reactivity::Signal;

use crate::state::{AnimClockState, MiseScreen, MiseUiState};
use crate::theme::{EditorialPalette, LayoutMetrics};

pub use capture_sync::inbox_and_sync_view;
pub use cooking::cook_session_view;
pub use detail::{detail_view, detail_view_embedded};
pub use drafts::draft_review_view;
pub use editor::recipe_editor_view;
pub use library::{library_master_detail_view, library_view};
pub use meal_plan::meal_plan_view;
pub use native_ad::native_ad_card;
pub use onboarding::onboarding_screen;
pub use plugins::render_ui_slot_panel;
pub use shopping::shopping_list_view;
pub use tray::global_timer_tray;

/// Dispatches the active screen body using the shared business feature views.
///
/// When `allow_master_detail` is `true` and `layout.uses_split_detail` holds (Desktop split mode
/// or iPad landscape), `Library` and `RecipeDetail` render inside the shared two-pane Master-Detail
/// workspace so browsing never loses list context.
pub fn render_screen_content(
    sig: Signal<MiseUiState>,
    anim: Signal<AnimClockState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
    allow_master_detail: bool,
) -> WidgetNode {
    match snap.screen {
        MiseScreen::Library => {
            if allow_master_detail && layout.uses_split_detail && snap.desktop_split_library {
                library_master_detail_view(sig, snap, palette, layout)
            } else {
                library_view(sig, snap, palette, layout)
            }
        }
        MiseScreen::RecipeDetail => {
            if allow_master_detail && layout.uses_split_detail {
                library_master_detail_view(sig, snap, palette, layout)
            } else {
                detail_view(sig, snap, palette, layout)
            }
        }
        MiseScreen::Cooking => cook_session_view(sig, snap, palette, layout),
        MiseScreen::EditRecipe => recipe_editor_view(sig, palette, layout),
        MiseScreen::DraftReview => draft_review_view(sig, anim, snap, palette, layout),
        MiseScreen::MealPlan => meal_plan_view(sig, snap, palette, layout),
        MiseScreen::Shopping => shopping_list_view(sig, snap, palette, layout),
        MiseScreen::InboxSync => inbox_and_sync_view(sig, snap, palette, layout),
    }
}
