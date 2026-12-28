//! Single-source-of-truth UI commands delegating mutations through `MiseRuntime`.

use mise_core::{
    CookSession, CookingRole, CookingTimer, EntitlementTier, MealPlanEntry, MealSlot,
    PlatformCapabilities, RecipeDraftId, RecipeId, ScheduledNotification, ShoppingListItemId,
};
use mise_i18n::{I18nContext, LocalePreference, resolve_locale};
use mise_plugins::PluginId;
use serde_json::Value;

use super::{MiseScreen, MiseUiState};

impl MiseUiState {
    /// Transitions screen and synchronizes OS screen keep-awake policy for foreground cooking.
    pub fn navigate(&mut self, screen: MiseScreen, bridge: &mut dyn PlatformCapabilities) {
        self.screen = screen;
        let keep_awake = screen == MiseScreen::Cooking && self.edit_form.keep_awake;
        bridge.set_screen_keep_awake(keep_awake);
        if let Some(rt) = self.runtime.as_ref() {
            rt.set_screen_keep_awake(keep_awake);
        }
    }

    /// Registers an active `CookingTimer` in the global tray and schedules a background OS alert.
    pub fn attach_timer(&mut self, timer: CookingTimer, bridge: &mut dyn PlatformCapabilities) {
        let title = mise_runtime::format_timer_notification_title(&timer.label, &self.i18n);
        let _ = bridge.schedule_timer_notification(ScheduledNotification {
            timer_id: timer.id,
            title,
            fire_after_secs: timer.remaining_ms / 1_000,
        });
        self.tray_timers.push(timer);
    }

    /// Completes onboarding through `MiseRuntime` and seeds initial weekly dinner previews.
    pub fn complete_onboarding(&mut self) {
        self.kitchen_profile.onboarding_completed = true;
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.save_kitchen_profile(&self.kitchen_profile);
            if receipt.applied {
                self.sync_from_runtime();
            }
        }
        self.seed_tonight_preview_if_empty();
        self.screen = default_landing_screen(self.kitchen_profile.role);
    }

    /// Skips onboarding through `MiseRuntime` while keeping safe household defaults.
    pub fn skip_onboarding(&mut self) {
        self.kitchen_profile.onboarding_completed = true;
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.skip_onboarding();
            if receipt.applied {
                self.sync_from_runtime();
            }
        }
        self.seed_tonight_preview_if_empty();
        self.screen = default_landing_screen(self.kitchen_profile.role);
    }

    pub fn seed_tonight_preview_if_empty(&mut self) {
        if !self.meal_plan.is_empty() {
            return;
        }
        let servings = self.kitchen_profile.default_servings();
        let dates = ["2026-12-28", "2026-12-29", "2026-12-30"];
        let recipe_ids: Vec<RecipeId> = self.recipes.iter().take(3).map(|r| r.id).collect();
        for (idx, recipe_id) in recipe_ids.into_iter().enumerate() {
            self.add_meal_plan(dates[idx], MealSlot::Dinner, recipe_id, servings);
        }
    }

    /// Adds a `MealPlanEntry` via `MiseRuntime` (auto-rebuilding SQLite `ShoppingList`).
    pub fn add_meal_plan(
        &mut self,
        date: &str,
        slot: MealSlot,
        recipe_id: RecipeId,
        servings: f64,
    ) {
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.add_meal_plan_entry(date, slot, recipe_id, servings);
            if let Some(msg) = receipt.message {
                self.status_banner = Some(msg);
            }
            if receipt.applied {
                self.sync_from_runtime();
                return;
            }
        }
        let pos = (self.meal_plan.len() as f64 + 1.0) * 1024.0;
        if let Ok(entry) = MealPlanEntry::new(date, slot, recipe_id, servings, pos, 2_000) {
            self.meal_plan.insert(0, entry);
        }
    }

    /// Toggles one `ShoppingListItem`'s checked state via `MiseRuntime`.
    pub fn toggle_shopping_item(&mut self, item_id: ShoppingListItemId, checked: bool) {
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.toggle_shopping_item(item_id, checked);
            if receipt.applied {
                self.sync_from_runtime();
                return;
            }
        }
        if let Some(target) = self.shopping_list.iter_mut().find(|i| i.id == item_id) {
            target.checked = checked;
        }
    }

    /// Exports unchecked shopping items via `MiseRuntime` + `PlatformCapabilities::export_to_reminders`.
    pub fn export_reminders(&mut self, fallback_text_len: usize) {
        let title = self.i18n.t("shopping-export-title");
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.export_shopping_list_to_reminders(&title);
            if let Some(msg) = receipt.message {
                self.status_banner = Some(msg);
            }
            return;
        }
        let mut args = mise_i18n::FluentArgs::new();
        args.set("count", fallback_text_len as i64);
        self.status_banner = Some(self.i18n.t_args("shopping-export-ready", &args));
    }

    /// Launches a `CookSession` through `MiseRuntime` and activates foreground keep-awake.
    pub fn start_cooking(&mut self, recipe_id: RecipeId, servings: f64) {
        self.select_recipe(recipe_id);
        self.detail_servings = servings;
        self.active_cook_step = 0;
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.start_cook_session(recipe_id, servings, self.edit_form.keep_awake);
            if receipt.applied {
                self.sync_from_runtime();
                self.screen = MiseScreen::Cooking;
                return;
            }
        }
        if let Some(recipe) = self.recipes.iter().find(|r| r.id == recipe_id).cloned() {
            if let Ok(sess) = CookSession::start(&recipe, servings, 2_000) {
                self.active_sessions.push(sess);
                self.screen = MiseScreen::Cooking;
            }
        }
    }

    /// Starts a step or ad-hoc `CookingTimer` through `MiseRuntime` + OS notification bridge.
    pub fn start_step_timer(&mut self, label: &str, duration_secs: u32) {
        if let Some(rt) = self.runtime.clone() {
            let active_sid = self.active_sessions.last().map(|s| s.id);
            let receipt = rt.start_timer(label, duration_secs, active_sid, None);
            if receipt.applied {
                self.sync_from_runtime();
                return;
            }
        }
        if let Ok(timer) = CookingTimer::start(label, duration_secs, None, None, 2_500) {
            self.tray_timers.push(timer);
        }
    }

    /// Persists `edit_form` into SQLite via `MiseRuntime`.
    pub fn save_edit_form(&mut self) {
        let title = self.edit_form.title.trim().to_string();
        if title.is_empty() {
            self.status_banner = Some(self.i18n.t("status-recipe-title-empty"));
            return;
        }
        let servings = self.edit_form.servings.max(0.5);
        let notes = self.edit_form.notes.trim().to_string();
        let subtitle = (!notes.is_empty()).then_some(notes.as_str());

        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.save_recipe(
                self.selected_recipe_id,
                &title,
                subtitle,
                servings,
                self.edit_form.visibility,
            );
            if let Some(msg) = receipt.message {
                self.status_banner = Some(msg);
            }
            if receipt.applied {
                self.sync_from_runtime();
            }
            return;
        }

        if let Some(sel_id) = self.selected_recipe_id {
            if let Some(rec) = self.recipes.iter_mut().find(|r| r.id == sel_id) {
                rec.title = title;
                rec.base_servings = servings;
                rec.visibility = self.edit_form.visibility;
                if let Some(sub) = subtitle {
                    rec.subtitle = Some(sub.to_string());
                }
            }
        }
        self.status_banner = Some(self.i18n.t("status-recipe-saved"));
    }

    pub fn delete_recipe(&mut self, recipe_id: RecipeId) {
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.delete_recipe(recipe_id);
            if let Some(msg) = receipt.message {
                self.status_banner = Some(msg);
            }
            if receipt.applied {
                self.sync_from_runtime();
            }
            return;
        }
        self.recipes.retain(|r| r.id != recipe_id);
        if self.selected_recipe_id == Some(recipe_id) {
            self.selected_recipe_id = self.recipes.first().map(|r| r.id);
        }
    }

    pub fn accept_draft(&mut self, draft_id: RecipeDraftId) {
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.accept_draft(draft_id);
            if let Some(msg) = receipt.message {
                self.status_banner = Some(msg);
            }
            if receipt.applied {
                self.sync_from_runtime();
                self.screen = MiseScreen::Library;
                return;
            }
        }
        if let Some(pos) = self.pending_drafts.iter().position(|d| d.id == draft_id) {
            let draft = self.pending_drafts.remove(pos);
            self.recipes.push(draft.proposed_recipe);
            self.screen = MiseScreen::Library;
        }
    }

    pub fn discard_draft(&mut self, draft_id: RecipeDraftId) {
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.discard_draft(draft_id);
            if let Some(msg) = receipt.message {
                self.status_banner = Some(msg);
            }
            if receipt.applied {
                self.sync_from_runtime();
                return;
            }
        }
        self.pending_drafts.retain(|item| item.id != draft_id);
    }

    pub fn import_bundle(&mut self, explicit_path: Option<&str>) {
        let Some(rt) = self.runtime.clone() else {
            self.status_banner = Some(self.i18n.t("status-demo-mode"));
            return;
        };
        let receipt = rt.import_bundle(explicit_path, &self.import_bundle_path);
        if let Some(msg) = receipt.message {
            self.status_banner = Some(msg);
        }
        if receipt.applied {
            self.sync_from_runtime();
        }
    }

    pub fn reload_starter_pack(&mut self) {
        let Some(rt) = self.runtime.clone() else {
            self.status_banner = Some(self.i18n.t("status-demo-mode"));
            return;
        };
        let receipt = rt.reload_starter_pack();
        if let Some(msg) = receipt.message {
            self.status_banner = Some(msg);
        }
        if receipt.applied {
            self.sync_from_runtime();
        }
    }

    pub fn dispatch_plugin_slot_action(
        &mut self,
        plugin_key: &str,
        action: &str,
        params: Value,
    ) -> bool {
        let Some(rt) = self.runtime.clone() else {
            self.status_banner = Some(self.i18n.t("status-plugin-no-runtime"));
            return false;
        };
        let receipt = rt.dispatch_plugin_slot_action(plugin_key, action, params);
        if let Some(msg) = receipt.message {
            self.status_banner = Some(msg);
        }
        if receipt.applied {
            self.sync_from_runtime();
        }
        receipt.applied
    }

    pub fn deactivate_plugin(&mut self, plugin_id: PluginId) {
        if let Some(rt) = self.runtime.clone() {
            rt.deactivate_plugin(plugin_id);
            self.sync_from_runtime();
        }
    }

    pub fn unload_plugin(&mut self, plugin_id: PluginId) {
        if let Some(rt) = self.runtime.clone() {
            rt.unload_plugin(plugin_id);
            self.sync_from_runtime();
        }
    }

    pub fn fail_plugin(&mut self, plugin_id: PluginId, reason: &str) {
        if let Some(rt) = self.runtime.clone() {
            rt.fail_plugin(plugin_id, reason);
            self.sync_from_runtime();
        }
    }

    pub fn set_entitlement(&mut self, tier: EntitlementTier) {
        self.entitlement = tier;
        if let Some(rt) = self.runtime.as_ref() {
            rt.set_entitlement_tier(tier);
        }
    }

    /// Switches the device-local language preference without restarting or modifying `KitchenProfile`.
    pub fn set_locale_preference(&mut self, pref: LocalePreference) {
        self.locale_preference = pref;
        if let Some(rt) = self.runtime.clone() {
            match rt.set_locale_preference(pref) {
                Ok(resolved) => {
                    self.i18n = I18nContext::new(resolved);
                    self.sync_from_runtime();
                }
                Err(err) => {
                    self.status_banner = Some(err.to_string());
                }
            }
            return;
        }
        let resolved = resolve_locale(pref, &[self.i18n.locale_tag()]);
        self.i18n = I18nContext::new(resolved);
    }

    /// Advances live `CookingTimer` countdowns by `dt_ms` through `MiseRuntime` when attached.
    pub fn tick_timers(&mut self, dt_ms: u64) -> bool {
        if let Some(rt) = self.runtime.clone() {
            if rt.tick_timers(dt_ms) {
                self.sync_from_runtime();
                return true;
            }
        }
        let mut changed = false;
        for timer in &mut self.tray_timers {
            if timer.remaining_ms > 0 {
                let before_sec = timer.remaining_ms / 1_000;
                timer.remaining_ms = timer.remaining_ms.saturating_sub(dt_ms);
                if timer.remaining_ms / 1_000 != before_sec || timer.remaining_ms == 0 {
                    changed = true;
                }
            }
        }
        changed
    }
}

pub fn default_landing_screen(role: CookingRole) -> MiseScreen {
    match role {
        CookingRole::FamilyPlanner => MiseScreen::MealPlan,
        CookingRole::SoloCook | CookingRole::GeekBuilder => MiseScreen::Library,
    }
}
