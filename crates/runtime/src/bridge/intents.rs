//! Native `AppIntents` / Shortcuts queries & mutations backed by live SQLite `MiseRuntime`.

use mise_core::{
    AisleCategory, CookingTimer, CookingTimerId, InboxSourceKind, MealPlanEntry, MealSlot, Recipe,
    RecipeId, ShoppingAmountEntry, ShoppingListItem, ShoppingListItemId, TimerStatus,
};
use serde_json::{Value, json};

use crate::controller::MiseRuntime;

pub(super) fn try_dispatch(
    runtime: &MiseRuntime,
    op: &str,
    params: &Value,
) -> Option<Result<Value, String>> {
    match op {
        "intents.recipes_by_ids" => Some(op_recipes_by_ids(runtime, params)),
        "intents.search_recipes" => Some(op_search_recipes(runtime, params)),
        "intents.suggested_recipes" => Some(op_suggested_recipes(runtime, params)),
        "intents.meal_plan_by_ids" => Some(op_meal_plan_by_ids(runtime, params)),
        "intents.search_meal_plan" => Some(op_search_meal_plan(runtime, params)),
        "intents.tonight_meal_plan" => Some(op_tonight_meal_plan(runtime)),
        "intents.shopping_by_ids" => Some(op_shopping_by_ids(runtime, params)),
        "intents.search_shopping" => Some(op_search_shopping(runtime, params)),
        "intents.suggested_shopping" => Some(op_suggested_shopping(runtime, params)),
        "intents.toggle_shopping_item" => Some(op_toggle_shopping_item(runtime, params)),
        "intents.start_cook_session" => Some(op_start_cook_session(runtime, params)),
        "intents.capture_to_inbox" => Some(op_capture_to_inbox(runtime, params)),
        "intents.control_timer" => Some(op_control_timer(runtime, params)),
        _ => None,
    }
}

fn op_recipes_by_ids(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let ids = string_list(params, "ids");
    let snap = runtime.snapshot();
    let list: Vec<Value> = ids
        .iter()
        .filter_map(|id| snap.recipes.iter().find(|r| r.id.to_string() == *id))
        .map(recipe_dto)
        .collect();
    Ok(Value::Array(list))
}

fn op_search_recipes(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let query = query_param(params);
    let limit = limit_param(params, 25);
    let snap = runtime.snapshot();
    let mut matched: Vec<&Recipe> = snap
        .recipes
        .iter()
        .filter(|r| {
            query.is_empty()
                || r.title.to_lowercase().contains(&query)
                || r.subtitle
                    .as_deref()
                    .is_some_and(|s| s.to_lowercase().contains(&query))
        })
        .collect();
    matched.sort_by(|a, b| a.title.cmp(&b.title));
    Ok(Value::Array(
        matched.into_iter().take(limit).map(recipe_dto).collect(),
    ))
}

fn op_suggested_recipes(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let limit = limit_param(params, 20);
    let snap = runtime.snapshot();
    Ok(Value::Array(
        snap.recipes.iter().take(limit).map(recipe_dto).collect(),
    ))
}

fn op_meal_plan_by_ids(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let ids = string_list(params, "ids");
    let snap = runtime.snapshot();
    let list: Vec<Value> = ids
        .iter()
        .filter_map(|id| snap.meal_plan.iter().find(|e| e.id.to_string() == *id))
        .map(|e| meal_plan_dto(e, &snap.recipes))
        .collect();
    Ok(Value::Array(list))
}

fn op_search_meal_plan(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let query = query_param(params);
    let limit = limit_param(params, 20);
    let snap = runtime.snapshot();
    let list: Vec<Value> = snap
        .meal_plan
        .iter()
        .filter(|e| {
            let title = recipe_title(&snap.recipes, e.recipe_id).to_lowercase();
            query.is_empty()
                || title.contains(&query)
                || e.slot.as_str().contains(&query)
                || e.date.contains(&query)
        })
        .take(limit)
        .map(|e| meal_plan_dto(e, &snap.recipes))
        .collect();
    Ok(Value::Array(list))
}

fn op_tonight_meal_plan(runtime: &MiseRuntime) -> Result<Value, String> {
    let snap = runtime.snapshot();
    let dinners: Vec<&MealPlanEntry> = snap
        .meal_plan
        .iter()
        .filter(|e| e.slot == MealSlot::Dinner)
        .collect();
    let chosen: Vec<&MealPlanEntry> = if dinners.is_empty() {
        snap.meal_plan.iter().collect()
    } else {
        dinners
    };
    Ok(Value::Array(
        chosen
            .into_iter()
            .map(|e| meal_plan_dto(e, &snap.recipes))
            .collect(),
    ))
}

fn op_shopping_by_ids(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let ids = string_list(params, "ids");
    let snap = runtime.snapshot();
    let list: Vec<Value> = ids
        .iter()
        .filter_map(|id| snap.shopping_list.iter().find(|i| i.id.to_string() == *id))
        .map(shopping_dto)
        .collect();
    Ok(Value::Array(list))
}

fn op_search_shopping(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let query = query_param(params);
    let limit = limit_param(params, 30);
    let snap = runtime.snapshot();
    let list: Vec<Value> = snap
        .shopping_list
        .iter()
        .filter(|i| {
            query.is_empty()
                || i.ingredient_name.to_lowercase().contains(&query)
                || aisle_raw_value(i.aisle).contains(&query)
        })
        .take(limit)
        .map(shopping_dto)
        .collect();
    Ok(Value::Array(list))
}

fn op_suggested_shopping(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let limit = limit_param(params, 25);
    let snap = runtime.snapshot();
    let mut items: Vec<&ShoppingListItem> = snap.shopping_list.iter().collect();
    items.sort_by(|a, b| {
        a.checked
            .cmp(&b.checked)
            .then_with(|| a.ingredient_name.cmp(&b.ingredient_name))
    });
    Ok(Value::Array(
        items.into_iter().take(limit).map(shopping_dto).collect(),
    ))
}

fn op_toggle_shopping_item(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let id_str = params
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing string `id`".to_string())?;
    let id = ShoppingListItemId::parse(id_str).map_err(|e| e.to_string())?;
    let snap = runtime.snapshot();
    let existing = snap
        .shopping_list
        .iter()
        .find(|i| i.id == id)
        .ok_or_else(|| format!("shopping item `{id_str}` not found"))?;
    let previous = existing.checked;
    let next_checked = params
        .get("checked")
        .and_then(Value::as_bool)
        .unwrap_or(!previous);
    let receipt = runtime.toggle_shopping_item(id, next_checked);
    if !receipt.applied {
        return Err(receipt.message.unwrap_or_else(|| "toggle failed".into()));
    }
    let updated_snap = runtime.snapshot();
    let updated = updated_snap
        .shopping_list
        .iter()
        .find(|i| i.id == id)
        .ok_or_else(|| format!("shopping item `{id_str}` disappeared"))?;
    Ok(json!({ "updated": shopping_dto(updated), "previousChecked": previous }))
}

fn op_start_cook_session(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let id_str = params
        .get("recipeID")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing string `recipeID`".to_string())?;
    let recipe_id = RecipeId::parse(id_str).map_err(|e| e.to_string())?;
    let snap = runtime.snapshot();
    let recipe = snap
        .recipes
        .iter()
        .find(|r| r.id == recipe_id)
        .ok_or_else(|| format!("recipe `{id_str}` not found"))?;
    let receipt = runtime.start_cook_session(recipe_id, recipe.base_servings, true);
    if !receipt.applied {
        return Err(receipt
            .message
            .unwrap_or_else(|| "start_cook_session failed".into()));
    }
    let session_id = receipt
        .output
        .as_ref()
        .and_then(|o| o["session"]["id"].as_str())
        .unwrap_or_default()
        .to_string();
    Ok(json!({
        "sessionID": session_id,
        "recipeID": recipe.id.to_string(),
        "recipeTitle": recipe.title,
        "totalSteps": recipe.steps.len(),
    }))
}

fn op_capture_to_inbox(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let content = params
        .get("content")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let source_url = params
        .get("sourceURL")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let (kind, payload) = match (content, source_url) {
        (Some(text), _) => (InboxSourceKind::TextPaste, text),
        (None, Some(url)) => (InboxSourceKind::PublicUrl, url),
        (None, None) => return Err("empty inbox capture".into()),
    };
    let receipt = runtime.submit_inbox_item(kind, payload, source_url);
    if !receipt.applied {
        return Err(receipt
            .message
            .unwrap_or_else(|| "inbox capture failed".into()));
    }
    let draft = receipt
        .output
        .as_ref()
        .and_then(|o| o.get("draft"))
        .ok_or_else(|| "missing draft in inbox output".to_string())?;
    Ok(json!({
        "draftID": draft["id"].as_str().unwrap_or_default(),
        "titlePreview": draft["proposed_recipe"]["title"].as_str().unwrap_or("Captured Recipe"),
        "requiresUserApproval": true,
    }))
}

fn op_control_timer(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let action = params
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("status");
    let requested_id = params
        .get("timerID")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let snap = runtime.snapshot();
    let target = match requested_id {
        Some(id_str) => {
            let tid = CookingTimerId::parse(id_str).map_err(|e| e.to_string())?;
            snap.tray_timers.iter().find(|t| t.id == tid)
        }
        None => snap.tray_timers.first(),
    }
    .ok_or_else(|| "no active timer".to_string())?
    .clone();

    if matches!(action, "pause" | "resume") {
        let receipt = runtime.control_timer(target.id, action, None);
        if !receipt.applied {
            return Err(receipt
                .message
                .unwrap_or_else(|| "timer control failed".into()));
        }
        let refreshed = runtime.snapshot();
        if let Some(updated) = refreshed.tray_timers.iter().find(|t| t.id == target.id) {
            return Ok(timer_dto(updated));
        }
    }
    Ok(timer_dto(&target))
}

fn recipe_dto(r: &Recipe) -> Value {
    let prep = r.prep_duration_secs.unwrap_or(0) / 60;
    let cook = r
        .cook_duration_secs
        .or(r.total_duration_secs)
        .unwrap_or_else(|| {
            r.steps
                .iter()
                .filter_map(|s| s.suggested_duration_secs)
                .sum()
        })
        / 60;
    json!({
        "id": r.id.to_string(),
        "title": r.title,
        "prepMinutes": prep,
        "cookMinutes": cook,
        "servings": r.base_servings.round().max(1.0) as i64,
        "cuisine": r.subtitle.as_deref().filter(|s| !s.trim().is_empty()).unwrap_or("Home Cooking"),
    })
}

fn meal_plan_dto(entry: &MealPlanEntry, recipes: &[Recipe]) -> Value {
    json!({
        "id": entry.id.to_string(),
        "recipeID": entry.recipe_id.to_string(),
        "recipeTitle": recipe_title(recipes, entry.recipe_id),
        "mealSlot": entry.slot.as_str(),
        "scheduledDateISO": entry.date,
        "servings": entry.servings.round().max(1.0) as i64,
    })
}

fn shopping_dto(item: &ShoppingListItem) -> Value {
    let quantity_text = item
        .amounts
        .iter()
        .map(ShoppingAmountEntry::display_compact)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" + ");
    json!({
        "id": item.id.to_string(),
        "name": item.ingredient_name,
        "quantityText": if quantity_text.is_empty() { "to taste".into() } else { quantity_text },
        "aisleRawValue": aisle_raw_value(item.aisle),
        "isChecked": item.checked,
    })
}

fn timer_dto(timer: &CookingTimer) -> Value {
    let state = match timer.status {
        TimerStatus::Running => "running",
        TimerStatus::Paused => "paused",
        TimerStatus::Completed => "completed",
        TimerStatus::Cancelled => "idle",
    };
    json!({
        "timerID": timer.id.to_string(),
        "label": timer.label,
        "remainingSeconds": (timer.remaining_ms / 1_000) as i64,
        "state": state,
    })
}

fn aisle_raw_value(aisle: AisleCategory) -> &'static str {
    match aisle {
        AisleCategory::Produce => "produce",
        AisleCategory::MeatSeafoodEggs => "meat_seafood",
        AisleCategory::PantrySeasonings => "pantry",
        AisleCategory::ChilledFrozen => "frozen",
        AisleCategory::Other => "other",
    }
}

fn recipe_title(recipes: &[Recipe], id: RecipeId) -> String {
    recipes
        .iter()
        .find(|r| r.id == id)
        .map(|r| r.title.clone())
        .unwrap_or_else(|| "未命名菜谱".into())
}

fn query_param(params: &Value) -> String {
    params
        .get("query")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_lowercase()
}

fn string_list(params: &Value, key: &str) -> Vec<String> {
    params
        .get(key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn limit_param(params: &Value, default: usize) -> usize {
    params
        .get("limit")
        .and_then(Value::as_u64)
        .map(|n| (n as usize).max(1))
        .unwrap_or(default)
}
