//! Typed domain commands executing against `AgentKernel<MiseKernelApp>` and `PlatformCapabilities`.

use std::env;

use ironside_core::agent::DispatchOutcome;
use mise_core::{
    InboxSourceKind, KitchenProfile, MealSlot, RecipeDraftId, RecipeId, ShoppingListItemId,
    Visibility,
};
use mise_i18n::FluentArgs;
use serde_json::{Value, json};

use super::{CommandReceipt, MiseRuntime};
use crate::l10n::{format_shopping_list_text_l10n, shopping_list_reminder_items_l10n};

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

    pub fn shopping_items(&self) -> Result<Vec<mise_core::ShoppingListItem>, String> {
        self.kernel
            .lock()
            .map_err(|e| e.to_string())?
            .app()
            .store()
            .list_shopping_items()
            .map_err(|e| e.to_string())
    }

    pub fn meal_plan_and_shopping(
        &self,
    ) -> Result<
        (
            Vec<mise_core::MealPlanEntry>,
            Vec<mise_core::ShoppingListItem>,
        ),
        String,
    > {
        let guard = self.kernel.lock().map_err(|e| e.to_string())?;
        let store = guard.app().store();
        let plan = store
            .list_meal_plan_range(None, None)
            .map_err(|e| e.to_string())?;
        let items = store.list_shopping_items().map_err(|e| e.to_string())?;
        Ok((plan, items))
    }

    pub fn pending_drafts(&self) -> Result<Vec<mise_core::RecipeDraft>, String> {
        let guard = self.kernel.lock().map_err(|e| e.to_string())?;
        let mut drafts: Vec<_> = guard
            .app()
            .drafts()
            .values()
            .filter(|d| d.status == mise_core::DraftStatus::Pending)
            .cloned()
            .collect();
        drafts.sort_by_key(|d| d.created_at_ms);
        Ok(drafts)
    }

    pub fn set_shopping_alias(&self, name: &str, merge: bool) -> CommandReceipt {
        self.dispatch_silent(
            "mise.set_shopping_alias",
            json!({"ingredient_name":name,"merge":merge}),
            "Shopping alias",
        )
    }

    pub fn set_pantry_staple(&self, name: &str, in_pantry: bool, once: bool) -> CommandReceipt {
        self.dispatch_silent(
            "mise.mark_pantry_staple",
            json!({"ingredient_name":name,"in_pantry":in_pantry,"once":once}),
            "Pantry staple",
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
        let Ok(items) = self.shopping_items() else {
            return false;
        };
        let text = format_shopping_list_text_l10n(&items, &self.i18n_context());
        !text.trim().is_empty()
            && self
                .capabilities
                .lock()
                .is_ok_and(|mut cap| cap.share_text(&text).is_ok())
    }

    pub fn export_shopping_list_to_reminders(&self, list_title: &str) -> CommandReceipt {
        let i18n = self.i18n_context();
        let Ok(items) = self.shopping_items() else {
            return CommandReceipt::failed(i18n.t("export-failed"));
        };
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

    pub(super) fn dispatch_silent(
        &self,
        action: &str,
        params: Value,
        label: &str,
    ) -> CommandReceipt {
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
