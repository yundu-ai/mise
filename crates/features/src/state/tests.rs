use super::*;
use mise_core::{MealSlot, RecipeDraftId};
use mise_runtime::{dispatch_bridge_json, local_day};
use serde_json::{Value, json};

fn open(dir: &tempfile::TempDir) -> MiseUiState {
    MiseUiState::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap()
}

#[test]
fn skipping_profile_does_not_schedule_examples_even_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    open(&dir).skip_onboarding();
    let s = open(&dir);
    assert!(
        s.kitchen_profile.onboarding_completed
            && s.meal_plan.is_empty()
            && s.shopping_list.is_empty()
    );
}

#[test]
fn today_and_intents_agree_with_multiple_dinners_and_other_dates() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    let rt = s.runtime.clone().unwrap();
    let today = local_day(0);
    let dinners = || {
        let v: Value = serde_json::from_str(&dispatch_bridge_json(
            &rt,
            r#"{"op":"intents.tonight_meal_plan"}"#,
        ))
        .unwrap();
        v["data"].as_array().unwrap().len()
    };
    for (offset, slot) in [
        (-1, MealSlot::Dinner),
        (0, MealSlot::Lunch),
        (1, MealSlot::Breakfast),
    ] {
        assert!(s.add_meal_plan(&local_day(offset), slot, s.recipes[0].id, 2.));
    }
    assert_eq!(dinners(), 0);
    for i in 1..=2 {
        assert!(s.add_meal_plan(&today, MealSlot::Dinner, s.recipes[i].id, 3.));
    }
    assert_eq!(dinners(), 2);
    assert_eq!(mise_runtime::dinners_on(&s.meal_plan, &today).count(), 2);
}

#[test]
fn year_boundary_dinners_are_filtered_by_calendar_date() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    assert!(mise_core::validate_iso_date("2028-02-29").is_ok());
    for bad in ["2027-02-29", "2026-04-31", "2026-包-1"] {
        assert!(mise_core::validate_iso_date(bad).is_err());
    }
    for date in ["2026-12-31", "2027-01-01"] {
        assert!(s.add_meal_plan(date, MealSlot::Dinner, s.recipes[0].id, 1.));
    }
    assert_eq!(
        mise_runtime::dinners_on(&s.meal_plan, "2027-01-01").count(),
        1
    );
}

#[test]
fn manual_recipe_to_dinner_shopping_timer_and_finish() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    s.selected_recipe_id = None;
    s.edit_form = EditRecipeForm {
        title: "葱油面".into(),
        ingredients: "面 | 200 g\n葱 | 少许".into(),
        steps: "煮面\n拌葱油".into(),
        ..Default::default()
    };
    s.save_edit_form();
    let id = s.selected_recipe_id.expect("new recipe");
    let mut s = open(&dir);
    s.select_recipe(id);
    assert_eq!(s.selected_recipe().unwrap().steps.len(), 2);
    assert!(s.library_cover(s.selected_recipe().unwrap()).is_none());
    assert!(s.add_meal_plan(&local_day(0), MealSlot::Dinner, id, 4.));
    let meal = s.meal_plan[0].id;
    let item = s
        .shopping_list
        .iter()
        .find(|i| i.ingredient_name == "面")
        .unwrap();
    assert_eq!(item.amounts[0].quantity, Some(400.));
    let line = item.id;
    s.toggle_shopping_item(line, true);
    let rt = s.runtime.clone().unwrap();
    assert!(s.apply(rt.revise_meal(meal, &local_day(1), id, 4.)));
    assert!(s.shopping_list.iter().any(|i| i.id == line && i.checked));
    assert!(s.apply(rt.revise_meal(meal, &local_day(0), id, 5.)));
    assert!(
        s.shopping_list
            .iter()
            .any(|i| i.id == line && !i.checked && i.amounts[0].quantity == Some(500.))
    );
    s.start_cooking(id, 5.);
    let first = s.cooking_id.unwrap();
    s.start_step_timer("煮面", 300);
    s.start_cooking(s.recipes.iter().find(|r| r.id != id).unwrap().id, 2.);
    let second = s.cooking_id.unwrap();
    s.start_step_timer("汤", 120);
    assert!(s.tick_timers(61000));
    assert!(
        s.tray_timers
            .iter()
            .any(|t| t.session_id == Some(second) && t.remaining_ms == 59000)
    );
    s.finish_cooking();
    assert_eq!(s.active_sessions.len(), 1);
    assert_eq!(s.active_sessions[0].id, first);
    let other = s.recipes.iter().find(|r| r.id != id).unwrap().id;
    assert!(s.apply(rt.revise_meal(meal, &local_day(0), other, 1.)));
    assert_eq!(s.meal_plan[0].recipe_id, other);
    assert!(s.apply(rt.remove_meal(meal)));
    assert!(open(&dir).shopping_list.is_empty());
}

#[test]
fn failed_writes_leave_no_memory_only_rows() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    assert!(!s.add_meal_plan(&local_day(0), MealSlot::Dinner, RecipeId::new(), 1.));
    assert!(s.meal_plan.is_empty());
    assert!(s.add_meal_plan(&local_day(0), MealSlot::Dinner, s.recipes[0].id, 1.));
    let item = s.shopping_list[0].id;
    assert!(
        s.runtime
            .as_ref()
            .unwrap()
            .remove_meal(s.meal_plan[0].id)
            .applied
    );
    s.toggle_shopping_item(item, true);
    assert!(!s.shopping_list[0].checked);
    assert!(s.status_banner.is_some());
    s.screen = MiseScreen::Library;
    s.start_cooking(RecipeId::new(), 2.);
    assert!(s.active_sessions.is_empty());
    assert_eq!(s.screen, MiseScreen::Library);
}

#[test]
fn drafts_keep_independent_raw_sources_and_only_commit_after_review() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    let n = s.recipes.len();
    s.submit_inbox_capture("蛋羹\n鸡蛋两个");
    s.submit_inbox_capture("青菜\n少许盐");
    drop(s);
    let mut s = open(&dir);
    assert_eq!(s.pending_drafts.len(), 2);
    let id = *s
        .sources
        .iter()
        .find(|(_, t)| t.starts_with("蛋羹"))
        .unwrap()
        .0;
    s.review(id);
    s.save_edit_form();
    assert_eq!(s.recipes.len(), n);
    assert_eq!(s.edit_form.draft, Some(id));
    s.edit_form.ingredients = "鸡蛋 | 2 个".into();
    s.edit_form.steps = "打散\n蒸熟".into();
    s.save_edit_form();
    let mut s = open(&dir);
    assert_eq!(s.recipes.len(), n + 1);
    assert_eq!(s.pending_drafts.len(), 1);
    let other = s.pending_drafts[0].id;
    assert_ne!(id, other);
    assert!(s.sources[&other].starts_with("青菜"));
    s.discard_draft(RecipeDraftId::new());
    assert_eq!(s.pending_drafts.len(), 1);
    s.discard_draft(other);
    assert!(open(&dir).pending_drafts.is_empty());
}

#[test]
fn native_requests_wait_for_real_results() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    assert!(s.add_meal_plan(&local_day(0), MealSlot::Dinner, s.recipes[0].id, 2.));
    s.export_reminders();
    assert!(s.export_pending);
    s.platform_event(&json!({"event":"reminders","ok":false}));
    assert!(!s.export_pending);
    assert_eq!(s.status_banner, Some(s.i18n.t("export-failed")));
    s.platform_event(&json!({"event":"catalog","annual":"€24","trial":"1 week"}));
    assert_eq!(s.annual_price.as_deref(), Some("€24"));
    s.platform_event(&json!({"event":"catalog","lifetime":"¥200"}));
    assert!(s.trial.is_none() && !s.pro_billing_annual);
    s.platform_event(&json!({"event":"purchase","pro":false}));
    assert!(!s.entitlement.is_pro());
    s.platform_event(&json!({"event":"restore","pro":true,"family":true}));
    assert_eq!(
        s.entitlement,
        EntitlementTier::Pro {
            family_shared: true
        }
    );
    s.platform_event(&json!({"event":"entitlement","pro":false}));
    assert!(!s.entitlement.is_pro());
}

#[test]
fn sharing_a_copy_preserves_sources_and_waits_for_system_confirmation() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    let recipe = s.recipes[0].clone();
    assert!(s.add_meal_plan(&local_day(0), MealSlot::Dinner, recipe.id, 2.));
    let items = s.shopping_list.clone();
    let text = mise_runtime::format_shopping_list_text_l10n(&items, &s.i18n);
    assert!(text.contains(&recipe.title));
    let reminders = mise_runtime::shopping_list_reminder_items_l10n(&items, &s.i18n);
    assert!(reminders.iter().all(|line| line.contains(&recipe.title)));
    for key in ["share-cancelled", "share-error", "share-handed-off"] {
        s.platform_event(&json!({"event":key}));
        assert_eq!(s.status_banner, Some(s.i18n.t(key)));
        assert_eq!(open(&dir).shopping_list, items);
    }
}

#[test]
fn timer_response_returns_to_its_step_and_only_completion_logs_a_meal() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    let first = s
        .runtime
        .as_ref()
        .unwrap()
        .snapshot()
        .recipes
        .into_iter()
        .find(|r| r.steps.len() > 1)
        .unwrap();
    let second = s.recipes.iter().find(|r| r.id != first.id).unwrap().id;
    let logs = || {
        open(&dir)
            .runtime
            .unwrap()
            .kernel_handle()
            .lock()
            .unwrap()
            .app()
            .store()
            .list_cook_logs(first.id)
            .unwrap()
    };
    s.start_cooking(first.id, 3.);
    s.active_cook_step = 1;
    s.start_step_timer("A", 15);
    let timer = s.tray_timers[0].clone();
    assert_eq!(timer.step_id, Some(first.steps[1].id));
    s.start_cooking(second, 2.);
    s.start_step_timer("B", 40);
    assert!(logs().is_empty());
    s.tick_timers(16000);
    drop(s);
    let mut s = open(&dir);
    s.platform_event(&json!({"event":"timer-open","timer_id":timer.id}));
    assert_eq!(s.cooking_id, timer.session_id);
    assert_eq!(s.selected_recipe_id, Some(first.id));
    assert_eq!(s.detail_servings, 3.);
    assert_eq!(s.active_cook_step, 1);
    assert!(logs().is_empty());
    s.finish_cooking();
    s.finish_cooking();
    assert_eq!(logs().len(), 1);
    assert_eq!(s.tray_timers.len(), 1);
    assert_eq!(s.tray_timers[0].label, "B");
}

#[test]
fn leaving_cooking_does_not_log_and_cancel_keeps_the_other_timer() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    let id = s.recipes[0].id;
    s.start_cooking(id, 2.);
    s.exit_cooking();
    assert!(s.active_sessions.is_empty());
    assert!(
        open(&dir)
            .runtime
            .unwrap()
            .kernel_handle()
            .lock()
            .unwrap()
            .app()
            .store()
            .list_cook_logs(id)
            .unwrap()
            .is_empty()
    );
    s.start_cooking(id, 2.);
    s.start_step_timer("A", 60);
    let a = s.tray_timers[0].id;
    s.start_step_timer("B", 120);
    s.cancel_timer(a);
    assert_eq!(s.tray_timers.len(), 1);
    s.platform_event(&json!({"event":"notification-error"}));
    assert_eq!(s.status_banner, Some(s.i18n.t("notification-error")));
    s.tick_timers(61000);
    assert_eq!(s.tray_timers[0].remaining_ms, 59000);
    s.exit_cooking();
    s.open_timer(s.tray_timers[0].id);
    assert_eq!(s.screen, MiseScreen::Cooking);
}

#[test]
fn offline_shopping_recovers_from_a_failed_write_and_keeps_other_checks() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    assert!(s.add_meal_plan(&local_day(0), MealSlot::Dinner, s.recipes[0].id, 2.));
    let first = s.shopping_list[0].id;
    let next = s.shopping_list[1].id;
    s.toggle_shopping_item(first, true);
    s.toggle_shopping_item(mise_core::ShoppingListItemId::new(), true);
    assert!(s.status_banner.is_some());
    s.toggle_shopping_item(next, true);
    assert_eq!(s.status_banner, None);
    s.toggle_shopping_item(next, false);
    drop(s);
    let s = open(&dir);
    assert_eq!(s.shopping_list.iter().filter(|i| i.checked).count(), 1);
    assert!(s.shopping_list.iter().any(|i| i.id == first && i.checked));
    assert!(s.shopping_list.iter().any(|i| i.id == next && !i.checked));
}

#[test]
fn shopping_can_undo_and_restock_without_editing_the_recipe() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    s.selected_recipe_id = None;
    s.edit_form = EditRecipeForm {
        title: "炒饭".into(),
        ingredients: "葱花 | 10 g\n小葱 | 20 g\n盐 | 少许".into(),
        steps: "炒饭".into(),
        ..Default::default()
    };
    s.save_edit_form();
    let recipe = s.selected_recipe_id.unwrap();
    assert!(s.add_meal_plan(&local_day(0), MealSlot::Dinner, recipe, 2.));
    s.set_shopping_alias("葱花", true);
    assert_eq!(s.shopping_list.len(), 2);
    s.set_shopping_alias("葱花", false);
    assert_eq!(s.shopping_list.len(), 3);
    s.set_pantry_staple("盐", true, false);
    assert!(
        s.shopping_list
            .iter()
            .any(|i| i.ingredient_name == "盐" && i.in_pantry)
    );
    s.set_pantry_staple("盐", false, true);
    assert!(s.shopping_list.iter().all(|i| !i.in_pantry));
    let first = s.shopping_list[0].id;
    let second = s.shopping_list[1].id;
    s.toggle_shopping_item(first, true);
    s.toggle_shopping_item(second, true);
    s.undo_shopping_check();
    let mut s = open(&dir);
    assert_eq!(s.shopping_list.iter().filter(|i| i.checked).count(), 1);
    assert!(s.shopping_list.iter().any(|i| i.id == first && i.checked));
    s.select_recipe(recipe);
    assert_eq!(s.selected_recipe().unwrap().ingredients[0].name, "葱花");
}

#[test]
fn recipe_export_completion_cancel_and_failure_are_distinct_and_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = open(&dir);
    let before = s.runtime.as_ref().unwrap().snapshot().recipes;
    let mut messages = std::collections::BTreeSet::new();
    for event in [
        "recipe-exported",
        "recipe-export-cancelled",
        "recipe-export-error",
    ] {
        s.recipe_export_pending = Some(mise_runtime::RecipeExport::Markdown);
        s.status_banner = None;
        s.platform_event(&serde_json::json!({"event":event}));
        assert!(s.recipe_export_pending.is_none());
        assert_eq!(s.status_banner, Some(s.i18n.t(event)));
        let message = s.status_banner.take().unwrap();
        assert_ne!(message, event);
        assert!(messages.insert(message));
    }
    s.recipe_export_pending = Some(mise_runtime::RecipeExport::Bundle);
    s.platform_event(&json!({"event":"recipe-export-error"}));
    assert_eq!(
        s.status_banner,
        Some(s.i18n.t("recipe-export-bundle-error"))
    );
    assert_eq!(open(&dir).runtime.unwrap().snapshot().recipes, before);
}
