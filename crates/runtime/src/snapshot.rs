//! Read-only application snapshot projected from `MiseKernelApp`, `MisePluginHost`,
//! and `PlatformCapabilities`.

use mise_core::{
    Collection, CookSession, CookingTimer, DraftStatus, EntitlementTier, KitchenProfile,
    MealPlanEntry, Recipe, RecipeDraft, ShoppingListItem,
};
use mise_i18n::I18nContext;
use mise_plugins::{ActiveUiSlotContribution, UiSlotId, localize_sample_ui_slot};

use crate::bootstrap::{PersistentKernelHandle, PluginHostHandle};

/// Immutable point-in-time read projection consumed by Desktop, Mobile, and headless views.
#[derive(Debug, Clone, Default)]
pub struct RuntimeSnapshot {
    pub kitchen_profile: KitchenProfile,
    pub recipes: Vec<Recipe>,
    pub collections: Vec<Collection>,
    pub meal_plan: Vec<MealPlanEntry>,
    pub shopping_list: Vec<ShoppingListItem>,
    pub active_sessions: Vec<CookSession>,
    pub tray_timers: Vec<CookingTimer>,
    pub sources: std::collections::BTreeMap<mise_core::RecipeDraftId, String>,
    pub pending_drafts: Vec<RecipeDraft>,
    pub entitlement: EntitlementTier,
    pub detail_footer_slots: Vec<ActiveUiSlotContribution>,
    pub library_sidebar_slots: Vec<ActiveUiSlotContribution>,
    pub cook_overlay_slots: Vec<ActiveUiSlotContribution>,
}

impl RuntimeSnapshot {
    pub(crate) fn collect(
        kernel_handle: &PersistentKernelHandle,
        plugin_host: &PluginHostHandle,
        entitlement: EntitlementTier,
        i18n: &I18nContext,
        library: bool,
    ) -> Self {
        let mut snap = Self {
            entitlement,
            ..Self::default()
        };

        if let Ok(kernel) = kernel_handle.lock() {
            let app = kernel.app();
            snap.kitchen_profile = app.kitchen_profile();
            let result = if library {
                app.store().library_rows()
            } else {
                app.store().search_recipes(&Default::default())
            };
            if let Ok(mut recipes) = result {
                if !snap.kitchen_profile.dietary_tags.is_empty()
                    || !snap.kitchen_profile.appliances.is_empty()
                {
                    let profile = snap.kitchen_profile.clone();
                    recipes.sort_by(|a, b| {
                        let sa = profile.recommendation_score(&a.title, a.subtitle.as_deref());
                        let sb = profile.recommendation_score(&b.title, b.subtitle.as_deref());
                        sb.cmp(&sa)
                    });
                }
                snap.recipes = recipes;
            }
            if let Ok(cols) = app.store().list_collections() {
                snap.collections = cols;
            }
            if let Ok(entries) = app.store().list_meal_plan_range(None, None) {
                snap.meal_plan = entries;
            }
            if let Ok(items) = app.store().list_shopping_items() {
                snap.shopping_list = items;
            }
            snap.active_sessions = app.sessions().values().cloned().collect();
            snap.tray_timers = app
                .timers()
                .values()
                .filter(|t| t.is_visible_in_tray())
                .cloned()
                .collect();
            if !app.drafts().is_empty() {
                for item in app.store().list_inbox_items().unwrap_or_default() {
                    if let Some(draft_id) = item.status.draft_id() {
                        if app
                            .drafts()
                            .get(&draft_id)
                            .is_some_and(|d| d.status == DraftStatus::Pending)
                        {
                            snap.sources.insert(draft_id, source_text(item));
                        }
                    }
                }
            }
            snap.pending_drafts = app
                .drafts()
                .values()
                .filter(|d| d.status == DraftStatus::Pending)
                .cloned()
                .collect();
        }

        if let Ok(host) = plugin_host.lock() {
            snap.detail_footer_slots = host
                .ui_slot_contributions(UiSlotId::RecipeDetailFooter)
                .into_iter()
                .map(|s| localize_sample_ui_slot(s, i18n))
                .collect();
            snap.library_sidebar_slots = host
                .ui_slot_contributions(UiSlotId::LibrarySidebarTab)
                .into_iter()
                .map(|s| localize_sample_ui_slot(s, i18n))
                .collect();
            snap.cook_overlay_slots = host
                .ui_slot_contributions(UiSlotId::CookSessionOverlay)
                .into_iter()
                .map(|s| localize_sample_ui_slot(s, i18n))
                .collect();
        }

        snap
    }
}

pub(crate) fn source_text(item: mise_core::RecipeInboxItem) -> String {
    match item.source_url {
        Some(url)
            if !item.raw_payload.lines().any(|line| line.trim() == url)
                && item.raw_payload != url =>
        {
            format!("{url}\n{}", item.raw_payload)
        }
        _ => item.raw_payload,
    }
}
