//! Single-source-of-truth UI commands delegating mutations through `MiseRuntime`.

use mise_core::{
    CookSession, CookingRole, CookingTimer, EntitlementTier, ExtensionPluginHandle,
    InboxSourceKind, MealPlanEntry, MealSlot, PlatformCapabilities, RecipeDraftId, RecipeId,
    ScheduledNotification,
};
use mise_i18n::{I18nContext, LocalePreference, resolve_locale};
use serde_json::Value;

use super::{MiseScreen, MiseUiState};

impl MiseUiState {
    /// Transitions screen and synchronizes OS screen keep-awake policy for foreground cooking.
    pub fn navigate(&mut self, screen: MiseScreen, bridge: &mut dyn PlatformCapabilities) {
        if screen == MiseScreen::Paywall && !self.commerce_preview() {
            return;
        }
        self.screen = screen;
        let keep_awake = screen == MiseScreen::Cooking && self.edit_form.keep_awake;
        bridge.set_screen_keep_awake(keep_awake);
        if let Some(rt) = self.runtime.as_ref() {
            rt.set_screen_keep_awake(keep_awake);
        }
    }

    /// A back action dismisses only the innermost task. Root tabs defer to the OS.
    pub fn handle_back(&mut self) -> bool {
        match self.screen {
            MiseScreen::RecipeDetail if self.plan_open => {
                self.plan_open = false;
                self.editing_meal = None;
            }
            MiseScreen::RecipeDetail => self.screen = MiseScreen::Library,
            MiseScreen::EditRecipe if self.edit_form.draft.is_some() => self.pause_review(),
            MiseScreen::EditRecipe => {
                self.screen = if self.selected_recipe_id.is_some() {
                    MiseScreen::RecipeDetail
                } else {
                    MiseScreen::Library
                }
            }
            MiseScreen::Cooking => self.exit_cooking(),
            MiseScreen::DraftReview => self.screen = MiseScreen::InboxSync,
            _ => return false,
        }
        true
    }

    /// Registers an active `CookingTimer` in the global tray and schedules a background OS alert.
    pub fn attach_timer(&mut self, timer: CookingTimer, bridge: &mut dyn PlatformCapabilities) {
        let title = mise_runtime::format_timer_notification_title(&timer.label, &self.i18n);
        let _ = bridge.schedule_timer_notification(ScheduledNotification {
            timer_id: timer.id,
            title,
            fire_after_secs: timer.remaining_ms.div_ceil(1_000),
        });
        self.tray_timers.push(timer);
    }

    pub fn complete_onboarding(&mut self) {
        self.finish_onboarding(false);
    }
    pub fn skip_onboarding(&mut self) {
        self.finish_onboarding(true);
    }
    fn finish_onboarding(&mut self, skip: bool) {
        if let Some(rt) = self.runtime.clone() {
            let receipt = if skip {
                rt.skip_onboarding()
            } else {
                rt.save_kitchen_profile(&self.kitchen_profile)
            };
            if !self.apply(receipt) {
                return;
            }
        } else {
            self.kitchen_profile.onboarding_completed = true;
        }
        self.screen = default_landing_screen(self.kitchen_profile.role);
    }

    pub fn apply(&mut self, receipt: mise_runtime::CommandReceipt) -> bool {
        self.status_banner = if receipt.applied {
            receipt.message
        } else {
            Some(self.i18n.t("write-failed-retry"))
        };
        if receipt.applied {
            self.sync_from_runtime();
        }
        receipt.applied
    }

    fn apply_meal_plan(&mut self, receipt: mise_runtime::CommandReceipt) -> bool {
        self.status_banner = if receipt.applied {
            receipt.message
        } else {
            Some(self.i18n.t("write-failed-retry"))
        };
        if receipt.applied {
            if let Some(rt) = self.runtime.as_ref()
                && let Ok((plan, items)) = rt.meal_plan_and_shopping()
            {
                self.meal_plan = plan;
                self.shopping_list = items;
            } else {
                self.sync_from_runtime();
            }
        }
        receipt.applied
    }

    /// Adds a `MealPlanEntry` via `MiseRuntime` (auto-rebuilding SQLite `ShoppingList`).
    pub fn add_meal_plan(
        &mut self,
        date: &str,
        slot: MealSlot,
        recipe_id: RecipeId,
        servings: f64,
    ) -> bool {
        if let Some(rt) = self.runtime.clone() {
            return self.apply_meal_plan(rt.add_meal_plan_entry(date, slot, recipe_id, servings));
        }
        let pos = (self.meal_plan.len() as f64 + 1.0) * 1024.0;
        if let Ok(entry) = MealPlanEntry::new(date, slot, recipe_id, servings, pos, 2_000) {
            self.meal_plan.insert(0, entry);
            return true;
        }
        false
    }

    /// Updates a planned meal's servings and records the previous values for one-tap Undo.
    pub fn revise_meal_servings(
        &mut self,
        id: mise_core::MealPlanEntryId,
        date: &str,
        recipe_id: RecipeId,
        servings: f64,
    ) -> bool {
        let prev = self
            .meal_plan
            .iter()
            .find(|e| e.id == id)
            .map(|e| (e.id, e.date.clone(), e.recipe_id, e.servings));
        if let Some(rt) = self.runtime.as_ref().filter(|rt| !rt.is_demo()).cloned() {
            if self.apply_meal_plan(rt.revise_meal(id, date, recipe_id, servings)) {
                self.last_meal_undo = prev;
                return true;
            }
            return false;
        }
        if let Some(entry) = self.meal_plan.iter_mut().find(|e| e.id == id) {
            entry.servings = servings;
            self.last_meal_undo = prev;
            return true;
        }
        false
    }

    /// Reverts the most recent meal-plan serving/date edit.
    pub fn undo_meal_plan_change(&mut self) {
        let Some((id, date, recipe_id, servings)) = self.last_meal_undo.take() else {
            return;
        };
        if let Some(rt) = self.runtime.as_ref().filter(|rt| !rt.is_demo()).cloned() {
            let _ = self.apply_meal_plan(rt.revise_meal(id, &date, recipe_id, servings));
            return;
        }
        if let Some(entry) = self.meal_plan.iter_mut().find(|e| e.id == id) {
            entry.date = date;
            entry.recipe_id = recipe_id;
            entry.servings = servings;
        }
    }

    /// Launches a `CookSession` through `MiseRuntime` and activates foreground keep-awake.
    pub fn start_cooking(&mut self, recipe_id: RecipeId, servings: f64) {
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.start_cook_session(recipe_id, servings, self.edit_form.keep_awake);
            let id = receipt
                .output
                .as_ref()
                .and_then(|o| o.pointer("/session/id"))
                .and_then(|v| serde_json::from_value(v.clone()).ok());
            if self.apply(receipt) {
                self.select_recipe(recipe_id);
                self.detail_servings = servings;
                self.cooking_id = id;
                self.screen = MiseScreen::Cooking;
            }
            return;
        }
        if let Some(recipe) = self.recipes.iter().find(|r| r.id == recipe_id).cloned() {
            if let Ok(sess) = CookSession::start(&recipe, servings, 2_000) {
                self.select_recipe(recipe_id);
                self.detail_servings = servings;
                self.cooking_id = Some(sess.id);
                self.active_sessions.push(sess);
                self.screen = MiseScreen::Cooking;
            }
        }
    }

    pub fn finish_cooking(&mut self) {
        if self.cooking_id.is_none() && self.runtime.is_some() {
            self.status_banner = Some(self.i18n.t("write-failed-retry"));
            return;
        }
        if let Some(id) = self.cooking_id {
            if let Some(rt) = self.runtime.clone() {
                if !self.apply(rt.finish_cooking(id)) {
                    return;
                }
            } else {
                self.active_sessions.retain(|s| s.id != id);
            }
        }
        self.cooking_id = None;
        self.status_banner = Some(self.i18n.t("cook-finished-banner"));
        self.screen = MiseScreen::MealPlan;
    }

    /// Starts a step or ad-hoc `CookingTimer` through `MiseRuntime` + OS notification bridge.
    pub fn start_step_timer(&mut self, label: &str, duration_secs: u32) {
        if let Some(rt) = self.runtime.clone() {
            let step = self
                .selected_recipe()
                .and_then(|r| r.steps.get(self.active_cook_step))
                .map(|s| s.id);
            let receipt = rt.start_timer(label, duration_secs, self.cooking_id, step);
            if receipt.applied {
                rt.trigger_haptic("success");
                self.tray_timers = rt.visible_timers();
            } else {
                self.status_banner = Some(self.i18n.t("write-failed-retry"));
            }
            return;
        }
        if let Ok(timer) = CookingTimer::start(label, duration_secs, None, None, 2_500) {
            self.tray_timers.push(timer);
        }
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

    pub fn discard_draft(&mut self, draft_id: RecipeDraftId) {
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.discard_draft(draft_id);
            if receipt.applied {
                self.draft_edits.remove(&draft_id);
            }
            if let Some(msg) = receipt.message {
                self.status_banner = Some(msg);
            }
            if receipt.applied {
                if let Ok(drafts) = rt.pending_drafts() {
                    self.pending_drafts = drafts;
                    self.sources.remove(&draft_id);
                } else {
                    self.sync_from_runtime();
                }
                return;
            }
            return;
        }
        self.pending_drafts.retain(|item| item.id != draft_id);
    }

    /// Updates instant library search query and resets pagination batch.
    pub fn set_search_query(&mut self, query: impl Into<String>) {
        self.search_query = query.into();
        self.library_limit = Self::LIBRARY_BATCH;
    }

    /// Submits raw URL or recipe text from `RecipeInbox` through `MiseRuntime` into a pending
    /// `RecipeDraft` (enforcing the CoW/Approval guard).
    pub fn submit_inbox_capture(&mut self, raw: &str) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            self.status_banner = Some(self.i18n.t("inbox-empty-input"));
            return;
        }
        let is_url = trimmed.starts_with("http://") || trimmed.starts_with("https://");
        let (kind, url) = if is_url {
            (
                InboxSourceKind::PublicUrl,
                trimmed.lines().next().map(str::trim),
            )
        } else {
            (InboxSourceKind::TextPaste, None)
        };
        if let Some(rt) = self.runtime.clone() {
            let receipt = rt.submit_inbox_item(kind, trimmed, url);
            if let Some(msg) = receipt.message {
                self.status_banner = Some(msg);
            }
            if receipt.applied {
                self.inbox_draft_input.clear();
                self.sync_from_runtime();
                self.screen = MiseScreen::DraftReview;
            }
            return;
        }
        self.inbox_draft_input.clear();
        self.status_banner = Some(self.i18n.t("status-inbox-submitted"));
        self.screen = MiseScreen::DraftReview;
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

    pub fn deactivate_plugin(&mut self, plugin_id: ExtensionPluginHandle) {
        if let Some(rt) = self.runtime.clone() {
            rt.deactivate_plugin(plugin_id);
            self.sync_from_runtime();
        }
    }

    pub fn unload_plugin(&mut self, plugin_id: ExtensionPluginHandle) {
        if let Some(rt) = self.runtime.clone() {
            rt.unload_plugin(plugin_id);
            self.sync_from_runtime();
        }
    }

    pub fn fail_plugin(&mut self, plugin_id: ExtensionPluginHandle, reason: &str) {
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

    /// Platform polling may include time before an individual countdown began.
    pub fn tick_host_timers(&mut self, dt_ms: u64) -> bool {
        let Some(rt) = &self.runtime else {
            return self.tick_timers(dt_ms);
        };
        if !rt.tick_host_timers(dt_ms) {
            return false;
        }
        self.tray_timers = rt.visible_timers();
        true
    }

    /// Advances live `CookingTimer` countdowns by `dt_ms` through `MiseRuntime` when attached.
    pub fn tick_timers(&mut self, dt_ms: u64) -> bool {
        if let Some(rt) = self.runtime.clone() {
            if !rt.tick_timers(dt_ms) {
                return false;
            }
            self.tray_timers = rt.visible_timers();
            return true;
        }
        let mut changed = false;
        for timer in &mut self.tray_timers {
            if timer.is_running() {
                let before_sec = timer.remaining_ms.div_ceil(1_000);
                let elapsed = i64::try_from(dt_ms).unwrap_or(i64::MAX);
                timer.advance_to(timer.last_tick_ms.saturating_add(elapsed));
                if timer.remaining_ms.div_ceil(1_000) != before_sec || timer.remaining_ms == 0 {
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
