//! Typed domain commands executing against `AgentKernel<MiseKernelApp>` and `PlatformCapabilities`.

use std::env;

use ironside_core::agent::DispatchOutcome;
use mise_core::{
    CookSessionId, CookStepId, CookingTimer, CookingTimerId, InboxSourceKind, KitchenProfile,
    MealSlot, RecipeDraftId, RecipeId, ScheduledNotification, ShoppingListItemId, Visibility,
};
use mise_i18n::FluentArgs;
use serde_json::{Value, json};

use super::{CommandReceipt, MiseRuntime};
use crate::l10n::{
    format_shopping_list_text_l10n, format_timer_notification_title,
    shopping_list_reminder_items_l10n,
};

impl MiseRuntime {
    pub fn save_kitchen_profile(&self, profile: &KitchenProfile) -> CommandReceipt {
        let params = json!({
            "role": profile.role.as_str(),
            "household_size": profile.household_size,
            "dietary_tags": profile.dietary_tags,
            "appliances": profile.appliances,
            "developer_mode_enabled": profile.developer_mode_enabled,
        });
        self.dispatch_silent("mise.save_kitchen_profile", params, "Profile save")
    }

    pub fn skip_onboarding(&self) -> CommandReceipt {
        self.dispatch_silent("mise.skip_onboarding", json!({}), "Skip onboarding")
    }

    pub fn save_recipe(
        &self,
        recipe_id: Option<RecipeId>,
        title: &str,
        subtitle: Option<&str>,
        base_servings: f64,
        visibility: Visibility,
    ) -> CommandReceipt {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return CommandReceipt::failed(self.i18n_context().t("status-recipe-title-empty"));
        }
        let servings = base_servings.max(0.5);
        let clean_sub = subtitle
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);
        let (action, params) = if let Some(rid) = recipe_id {
            (
                "mise.update_recipe",
                json!({
                    "recipe_id": rid.to_string(),
                    "title": trimmed,
                    "subtitle": clean_sub,
                    "base_servings": servings,
                    "visibility": visibility.as_str(),
                }),
            )
        } else {
            (
                "mise.create_recipe",
                json!({
                    "title": trimmed,
                    "subtitle": clean_sub,
                    "base_servings": servings,
                    "visibility": visibility.as_str(),
                }),
            )
        };
        let saved_msg = self.i18n_context().t("status-recipe-saved");
        self.dispatch_with_msg(action, params, &saved_msg, "Save")
    }

    pub fn save_editor(
        &self,
        recipe: &mise_core::Recipe,
        creating: bool,
        draft: Option<RecipeDraftId>,
    ) -> CommandReceipt {
        let mut fields = json!({"title":recipe.title,"subtitle":recipe.subtitle,"visibility":recipe.visibility.as_str(),
            "base_servings":recipe.base_servings,"ingredients":recipe.ingredients,"steps":recipe.steps});
        if let Some(id) = draft {
            return self.dispatch_with_msg(
                "mise.accept_draft",
                json!({"draft_id":id,"revision":fields}),
                &self.i18n_context().t("status-draft-accepted"),
                "Review",
            );
        }
        let action = if creating {
            "mise.create_recipe"
        } else {
            fields["recipe_id"] = json!(recipe.id);
            "mise.update_recipe"
        };
        self.dispatch_with_msg(
            action,
            fields,
            &self.i18n_context().t("status-recipe-saved"),
            "Save",
        )
    }

    pub fn delete_recipe(&self, recipe_id: RecipeId) -> CommandReceipt {
        let deleted_msg = self.i18n_context().t("status-recipe-deleted");
        self.dispatch_with_msg(
            "mise.delete_recipe",
            json!({ "recipe_id": recipe_id.to_string() }),
            &deleted_msg,
            "Delete",
        )
    }

    pub fn add_meal_plan_entry(
        &self,
        date: &str,
        slot: MealSlot,
        recipe_id: RecipeId,
        servings: f64,
    ) -> CommandReceipt {
        self.dispatch_silent(
            "mise.add_meal_plan_entry",
            json!({
                "date": date,
                "slot": slot.as_str(),
                "recipe_id": recipe_id.to_string(),
                "servings": servings.max(0.5),
            }),
            "Meal plan update",
        )
    }

    pub fn revise_meal(
        &self,
        id: mise_core::MealPlanEntryId,
        date: &str,
        recipe_id: RecipeId,
        servings: f64,
    ) -> CommandReceipt {
        self.dispatch_silent(
            "mise.move_meal_plan_entry",
            json!({"entry_id":id,"date":date,"recipe_id":recipe_id,"servings":servings}),
            "Update meal",
        )
    }

    pub fn remove_meal(&self, id: mise_core::MealPlanEntryId) -> CommandReceipt {
        self.dispatch_silent(
            "mise.remove_meal_plan_entry",
            json!({"entry_id":id}),
            "Remove meal",
        )
    }

    pub fn generate_shopping_list(&self) -> CommandReceipt {
        self.dispatch_silent("mise.generate_shopping_list", json!({}), "Shopping list")
    }

    pub fn toggle_shopping_item(
        &self,
        item_id: ShoppingListItemId,
        checked: bool,
    ) -> CommandReceipt {
        self.dispatch_silent(
            "mise.toggle_shopping_item",
            json!({ "item_id": item_id.to_string(), "checked": checked }),
            "Toggle",
        )
    }

    pub fn share_shopping_list(&self) -> bool {
        let text =
            format_shopping_list_text_l10n(&self.snapshot().shopping_list, &self.i18n_context());
        !text.trim().is_empty()
            && self
                .capabilities
                .lock()
                .is_ok_and(|mut cap| cap.share_text(&text).is_ok())
    }

    pub fn export_shopping_list_to_reminders(&self, list_title: &str) -> CommandReceipt {
        let i18n = self.i18n_context();
        let items = self.snapshot().shopping_list;
        let text = format_shopping_list_text_l10n(&items, &i18n);
        let reminders = shopping_list_reminder_items_l10n(&items, &i18n);
        let effective_title = if list_title.trim().is_empty() {
            i18n.t("shopping-export-title")
        } else {
            list_title.to_string()
        };
        if reminders.is_empty()
            || !self.capabilities.lock().is_ok_and(|mut cap| {
                cap.export_to_reminders(&effective_title, &reminders)
                    .is_ok()
            })
        {
            return CommandReceipt::failed(i18n.t("export-failed"));
        }
        let mut args = FluentArgs::new();
        args.set("count", text.chars().count() as i64);
        let out = json!({ "text": text, "reminders": reminders });
        CommandReceipt::applied(i18n.t_args("shopping-export-ready", &args), Some(out))
    }

    pub fn start_cook_session(
        &self,
        recipe_id: RecipeId,
        target_servings: f64,
        keep_awake: bool,
    ) -> CommandReceipt {
        let receipt = self.dispatch_silent(
            "mise.start_cook_session",
            json!({
                "recipe_id": recipe_id.to_string(),
                "target_servings": target_servings.max(0.5),
            }),
            "Start cooking",
        );
        if receipt.applied {
            self.set_screen_keep_awake(keep_awake);
        }
        receipt
    }

    pub fn finish_cooking(&self, id: CookSessionId) -> CommandReceipt {
        let receipt = self.dispatch_silent(
            "mise.finish_cook_session",
            json!({"session_id":id}),
            "Finish cooking",
        );
        if receipt.applied {
            self.set_screen_keep_awake(false);
        }
        receipt
    }
    pub fn visible_timers(&self) -> Vec<CookingTimer> {
        self.kernel
            .lock()
            .map(|k| {
                k.app()
                    .timers()
                    .values()
                    .filter(|t| t.is_visible_in_tray())
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn start_timer(
        &self,
        label: &str,
        duration_secs: u32,
        session_id: Option<CookSessionId>,
        step_id: Option<CookStepId>,
    ) -> CommandReceipt {
        let params = json!({
            "label": label,
            "duration_secs": duration_secs.max(1),
            "session_id": session_id.map(|id| id.to_string()),
            "step_id": step_id.map(|id| id.to_string()),
        });
        let receipt = self.dispatch_silent("mise.start_timer", params, "Timer start");
        if let Some(timer) = receipt
            .output
            .as_ref()
            .and_then(|o| o.get("timer"))
            .and_then(|v| serde_json::from_value::<CookingTimer>(v.clone()).ok())
        {
            let i18n = self.i18n_context();
            let title = format_timer_notification_title(&timer.label, &i18n);
            if let Ok(mut cap) = self.capabilities.lock() {
                let _ = cap.schedule_timer_notification(ScheduledNotification {
                    timer_id: timer.id,
                    title,
                    fire_after_secs: timer.remaining_ms / 1_000,
                });
            }
        }
        receipt
    }

    pub fn control_timer(
        &self,
        timer_id: CookingTimerId,
        command: &str,
        delta_secs: Option<i64>,
    ) -> CommandReceipt {
        let mut params = json!({ "timer_id": timer_id.to_string(), "command": command });
        if let Some(delta) = delta_secs {
            params["delta_secs"] = json!(delta);
        }
        let receipt = self.dispatch_silent("mise.control_timer", params, "Timer control");
        if receipt.applied && matches!(command, "pause" | "cancel") {
            if let Ok(mut cap) = self.capabilities.lock() {
                cap.cancel_timer_notification(timer_id);
            }
        }
        receipt
    }

    /// Advances active kernel timers by `elapsed_ms`. Returns `true` when any visible timer changed.
    pub fn tick_timers(&self, elapsed_ms: u64) -> bool {
        if elapsed_ms == 0 {
            return false;
        }
        let has_running = self
            .kernel
            .lock()
            .ok()
            .is_some_and(|k| k.app().timers().values().any(|t| t.remaining_ms > 0));
        if !has_running {
            return false;
        }
        matches!(
            self.dispatch_human("mise.tick_timers", json!({ "elapsed_ms": elapsed_ms })),
            Ok(DispatchOutcome::Applied(_))
        )
    }

    pub fn accept_draft(&self, draft_id: RecipeDraftId) -> CommandReceipt {
        let msg = self.i18n_context().t("status-draft-accepted");
        self.dispatch_with_msg(
            "mise.accept_draft",
            json!({ "draft_id": draft_id.to_string() }),
            &msg,
            "Draft accept",
        )
    }

    pub fn discard_draft(&self, draft_id: RecipeDraftId) -> CommandReceipt {
        let msg = self.i18n_context().t("status-draft-discarded");
        self.dispatch_with_msg(
            "mise.discard_draft",
            json!({ "draft_id": draft_id.to_string() }),
            &msg,
            "Draft discard",
        )
    }

    pub fn submit_inbox_item(
        &self,
        source_kind: InboxSourceKind,
        raw_payload: &str,
        source_url: Option<&str>,
    ) -> CommandReceipt {
        let mut params = json!({
            "source_kind": source_kind.as_str(),
            "raw_payload": raw_payload,
        });
        if let Some(url) = source_url {
            params["source_url"] = json!(url);
        }
        let msg = self.i18n_context().t("status-inbox-submitted");
        self.dispatch_with_msg("mise.submit_inbox_item", params, &msg, "Inbox submit")
    }

    pub fn reload_starter_pack(&self) -> CommandReceipt {
        let i18n = self.i18n_context();
        let locale = i18n.locale();
        match self.dispatch_human(
            "mise.reload_starter_pack",
            json!({ "locale": locale.tag() }),
        ) {
            Ok(DispatchOutcome::Applied(out)) => {
                let mut args = FluentArgs::new();
                args.set(
                    "imported",
                    report_len(&out.output, "imported_recipe_ids") as i64,
                );
                args.set(
                    "updated",
                    report_len(&out.output, "updated_recipe_ids") as i64,
                );
                args.set(
                    "skipped",
                    report_len(&out.output, "skipped_recipe_ids") as i64,
                );
                args.set(
                    "conflicts",
                    report_len(&out.output, "conflict_drafts") as i64,
                );
                CommandReceipt::applied(
                    i18n.t_args("status-starter-reloaded", &args),
                    Some(out.output),
                )
            }
            Ok(other) => CommandReceipt::failed(format!("StarterPack reload deferred: {other:?}")),
            Err(err) => CommandReceipt::failed(format!("StarterPack reload failed: {err}")),
        }
    }

    pub fn import_bundle(
        &self,
        explicit_path: Option<&str>,
        fallback_path: &str,
    ) -> CommandReceipt {
        let candidate = explicit_path
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| {
                let t = fallback_path.trim();
                (!t.is_empty()).then(|| t.to_string())
            })
            .or_else(|| {
                env::var("MISE_IMPORT_BUNDLE")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            });
        let i18n = self.i18n_context();
        let Some(path) = candidate else {
            return CommandReceipt::failed(i18n.t("status-bundle-path-missing"));
        };
        match self.dispatch_human("mise.import_recipe_bundle", json!({ "bundle_path": path })) {
            Ok(DispatchOutcome::Applied(out)) => {
                let mut args = FluentArgs::new();
                args.set(
                    "imported",
                    report_len(&out.output, "imported_recipe_ids") as i64,
                );
                args.set(
                    "updated",
                    report_len(&out.output, "updated_recipe_ids") as i64,
                );
                args.set(
                    "skipped",
                    report_len(&out.output, "skipped_recipe_ids") as i64,
                );
                args.set(
                    "conflicts",
                    report_len(&out.output, "conflict_drafts") as i64,
                );
                CommandReceipt::applied(
                    i18n.t_args("status-bundle-imported", &args),
                    Some(out.output),
                )
            }
            Ok(other) => CommandReceipt::failed(format!("Bundle import pending: {other:?}")),
            Err(err) => CommandReceipt::failed(format!("Bundle import failed: {err}")),
        }
    }

    fn dispatch_silent(&self, action: &str, params: Value, label: &str) -> CommandReceipt {
        match self.dispatch_human(action, params) {
            Ok(DispatchOutcome::Applied(out)) => CommandReceipt::silent(Some(out.output)),
            Ok(other) => CommandReceipt::failed(format!("{label} deferred: {other:?}")),
            Err(err) => CommandReceipt::failed(format!("{label} failed: {err}")),
        }
    }

    fn dispatch_with_msg(
        &self,
        action: &str,
        params: Value,
        success_msg: &str,
        label: &str,
    ) -> CommandReceipt {
        match self.dispatch_human(action, params) {
            Ok(DispatchOutcome::Applied(out)) => {
                CommandReceipt::applied(success_msg, Some(out.output))
            }
            Ok(other) => CommandReceipt::failed(format!("{label} deferred: {other:?}")),
            Err(err) => CommandReceipt::failed(format!("{label} failed: {err}")),
        }
    }
}

fn report_len(output: &Value, field: &str) -> usize {
    output["report"][field].as_array().map_or(0, Vec::len)
}
