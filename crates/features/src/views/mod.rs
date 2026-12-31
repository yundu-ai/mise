//! Pure shared business feature views (Desktop & Mobile navigation chrome live in their own shells).

// Android has no native view embedder, so use engine-drawn controls there.
#[cfg(not(target_os = "android"))]
pub(super) trait PlatformNative: Sized {
    fn platform_native(self) -> Self;
}

#[cfg(not(target_os = "android"))]
macro_rules! impl_platform_native {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl PlatformNative for $ty {
                fn platform_native(self) -> Self {
                    self.native()
                }
            }
        )+
    };
}

#[cfg(not(target_os = "android"))]
impl_platform_native!(
    ironside_widget::TextInput,
    ironside_widget::NumberInput,
    ironside_widget::DatePicker,
    ironside_widget::Select,
    ironside_widget::Switch,
    ironside_widget::SearchBar,
    ironside_widget::MediaPicker
);

#[cfg(target_os = "android")]
pub(super) trait PlatformNative: Sized {
    fn platform_native(self) -> Self {
        self
    }
}

#[cfg(target_os = "android")]
impl<T> PlatformNative for T {}

mod capture_sync;
mod cooking;
mod detail;
mod drafts;
mod editor;
mod library;
mod meal_plan;
mod native_ad;
mod onboarding;
mod paywall;
mod plugins;
mod shopping;
mod tray;

use ironside_core::component::WidgetNode;
use ironside_reactivity::Signal;

use crate::state::{MiseScreen, MiseUiState};
use crate::theme::{EditorialPalette, LayoutMetrics};

pub use capture_sync::inbox_and_sync_view;
pub use cooking::cook_session_view;
pub use detail::{detail_view, detail_view_embedded};
pub use drafts::draft_review_view;
pub use editor::recipe_editor_view;
pub use library::{
    collection_filter_row, library_feed, library_master_detail_view,
    library_master_detail_view_with_filters, library_search_bar, library_view,
    library_view_with_filters,
};
pub use meal_plan::meal_plan_view;
pub use native_ad::native_ad_card;
pub use onboarding::onboarding_screen;
pub use paywall::paywall_view;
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
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
    allow_master_detail: bool,
) -> WidgetNode {
    render_screen_content_with_chrome(sig, snap, palette, layout, allow_master_detail, true)
}

pub fn render_screen_content_with_chrome(
    sig: Signal<MiseUiState>,
    snap: &MiseUiState,
    palette: EditorialPalette,
    layout: LayoutMetrics,
    allow_master_detail: bool,
    show_collection_chips: bool,
) -> WidgetNode {
    match snap.screen {
        MiseScreen::Library => {
            if allow_master_detail && layout.uses_split_detail && snap.desktop_split_library {
                library_master_detail_view_with_filters(
                    sig,
                    snap,
                    palette,
                    layout,
                    show_collection_chips,
                )
            } else {
                library_view_with_filters(sig, snap, palette, layout, show_collection_chips)
            }
        }
        MiseScreen::RecipeDetail => {
            if allow_master_detail && layout.uses_split_detail {
                library_master_detail_view_with_filters(
                    sig,
                    snap,
                    palette,
                    layout,
                    show_collection_chips,
                )
            } else {
                detail_view(sig, snap, palette, layout)
            }
        }
        MiseScreen::Cooking => cook_session_view(sig, snap, palette, layout),
        MiseScreen::EditRecipe => recipe_editor_view(sig, palette, layout),
        MiseScreen::DraftReview => draft_review_view(sig, snap, palette, layout),
        MiseScreen::MealPlan => meal_plan_view(sig, snap, palette, layout),
        MiseScreen::Shopping => shopping_list_view(sig, snap, palette, layout),
        MiseScreen::InboxSync => inbox_and_sync_view(sig, snap, palette, layout),
        MiseScreen::Paywall => paywall_view(sig, snap, palette, layout),
    }
}
