//! Typed `MealPlan` scheduling and cook-session launch actions.

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use mise_core::{CookSession, MealPlanEntry, MealPlanEntryId, MealSlot, position_between};
use serde_json::{Value, json};

use crate::actions::{invalid, object_schema, parse_recipe_id, req_str};
use crate::{MiseKernelApp, map_err};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.list_meal_plan",
            "List Meal Plan",
            "List MealPlan entries within an optional inclusive YYYY-MM-DD date range",
            ActionRisk::Read,
            object_schema(
                json!({
                    "start_date": { "type": "string" },
                    "end_date": { "type": "string" }
                }),
                &[],
            ),
        ),
        ActionDescriptor::new(
            "mise.add_meal_plan_entry",
            "Add Meal Plan Entry",
            "Schedule a Recipe into a date and meal slot (defaults to Dinner and KitchenProfile servings)",
            ActionRisk::Write,
            object_schema(
                json!({
                    "date": { "type": "string" },
                    "slot": { "type": "string", "enum": ["breakfast", "lunch", "dinner"] },
                    "recipe_id": { "type": "string" },
                    "servings": { "type": "number", "exclusiveMinimum": 0 },
                    "note": { "type": "string" }
                }),
                &["date", "recipe_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.move_meal_plan_entry",
            "Move Meal Plan Entry",
            "Move a scheduled MealPlan entry to another date or meal slot",
            ActionRisk::Write,
            object_schema(
                json!({
                    "entry_id": { "type": "string" },
                    "servings": { "type": "number", "exclusiveMinimum": 0 },
                    "recipe_id": { "type": "string" },
                    "date": { "type": "string" },
                    "slot": { "type": "string", "enum": ["breakfast", "lunch", "dinner"] }
                }),
                &["entry_id", "date"],
            ),
        ),
        ActionDescriptor::new(
            "mise.update_meal_plan_servings",
            "Update Meal Plan Servings",
            "Override planned serving count for a single MealPlan entry",
            ActionRisk::Write,
            object_schema(
                json!({
                    "entry_id": { "type": "string" },
                    "servings": { "type": "number", "exclusiveMinimum": 0 }
                }),
                &["entry_id", "servings"],
            ),
        ),
        ActionDescriptor::new(
            "mise.remove_meal_plan_entry",
            "Remove Meal Plan Entry",
            "Remove a MealPlan entry and emit an HLC tombstone",
            ActionRisk::Write,
            object_schema(
                json!({
                    "entry_id": { "type": "string" }
                }),
                &["entry_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.start_cook_session_from_meal_plan",
            "Cook Planned Meal",
            "Launch an active CookSession directly from a MealPlan entry with its planned servings",
            ActionRisk::Write,
            object_schema(
                json!({
                    "entry_id": { "type": "string" }
                }),
                &["entry_id"],
            ),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    match request.action.as_str() {
        "mise.list_meal_plan" => Some(handle_list(app, &request.params)),
        "mise.add_meal_plan_entry" => Some(handle_add(app, &request.params)),
        "mise.move_meal_plan_entry" => Some(handle_move(app, &request.params)),
        "mise.update_meal_plan_servings" => Some(handle_servings(app, &request.params)),
        "mise.remove_meal_plan_entry" => Some(handle_remove(app, &request.params)),
        "mise.start_cook_session_from_meal_plan" => Some(handle_start_cook(app, &request.params)),
        _ => None,
    }
}

fn handle_list(app: &MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let start = params.get("start_date").and_then(Value::as_str);
    let end = params.get("end_date").and_then(Value::as_str);
    let entries = app
        .store
        .list_meal_plan_range(start, end)
        .map_err(map_err)?;
    Ok(json!({ "entries": entries }))
}

fn handle_add(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let date = req_str(params, "date")?;
    let slot = match params.get("slot").and_then(Value::as_str) {
        Some(raw) => MealSlot::parse(raw).map_err(map_err)?,
        None => MealSlot::Dinner,
    };
    let recipe_id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    if app.store.get_recipe(recipe_id).map_err(map_err)?.is_none() {
        return Err(ActionError::ExecutionFailed {
            reason: format!("recipe `{recipe_id}` not found"),
        });
    }
    let default_servings = app.kitchen_profile().default_servings();
    let servings = params
        .get("servings")
        .and_then(Value::as_f64)
        .unwrap_or(default_servings);
    let existing = app
        .store
        .list_meal_plan_range(Some(date), Some(date))
        .map_err(map_err)?;
    let last_pos = existing
        .iter()
        .filter(|e| e.slot == slot)
        .map(|e| e.position)
        .fold(None, |acc: Option<f64>, p| {
            Some(acc.map_or(p, |cur| cur.max(p)))
        });
    let pos = position_between(last_pos, None);
    let now = app.next_timestamp_ms();
    let mut entry =
        MealPlanEntry::new(date, slot, recipe_id, servings, pos, now).map_err(map_err)?;
    entry.note = params
        .get("note")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    app.store
        .atomic(|| {
            app.store
                .ensure_synced_recipe(entry.recipe_id, &mut app.hlc_clock, now)?;
            app.store
                .record_meal_plan_upsert(&entry, &mut app.hlc_clock, now)?;
            super::shopping::rebuild(&app.store, &mut app.hlc_clock, now, None, None)
        })
        .map_err(map_err)?;
    Ok(json!({ "entry": entry }))
}

fn handle_move(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id = parse_entry_id(req_str(params, "entry_id")?)?;
    let date = req_str(params, "date")?;
    let mut entry = app
        .store
        .get_meal_plan_entry(id)
        .map_err(map_err)?
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("meal plan entry `{id}` not found"),
        })?;
    mise_core::validate_iso_date(date).map_err(map_err)?;
    entry.date = date.to_string();
    if let Some(servings) = params.get("servings").and_then(Value::as_f64) {
        if !servings.is_finite() || servings <= 0.0 {
            return Err(invalid("invalid servings"));
        }
        entry.servings = servings;
    }
    if let Some(raw) = params.get("recipe_id").and_then(Value::as_str) {
        let rid = parse_recipe_id(raw)?;
        if app.store.get_recipe(rid).map_err(map_err)?.is_none() {
            return Err(invalid("recipe missing"));
        }
        entry.recipe_id = rid;
    }
    if let Some(raw_slot) = params.get("slot").and_then(Value::as_str) {
        entry.slot = MealSlot::parse(raw_slot).map_err(map_err)?;
    }
    let now = app.next_timestamp_ms();
    entry.updated_at_ms = now;
    app.store
        .atomic(|| {
            app.store
                .ensure_synced_recipe(entry.recipe_id, &mut app.hlc_clock, now)?;
            app.store
                .record_meal_plan_upsert(&entry, &mut app.hlc_clock, now)?;
            super::shopping::rebuild(&app.store, &mut app.hlc_clock, now, None, None)
        })
        .map_err(map_err)?;
    Ok(json!({ "entry": entry }))
}

fn handle_servings(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id = parse_entry_id(req_str(params, "entry_id")?)?;
    let servings = params
        .get("servings")
        .and_then(Value::as_f64)
        .ok_or_else(|| invalid("missing number `servings`"))?;
    if !servings.is_finite() || servings <= 0.0 {
        return Err(invalid("servings must be > 0"));
    }
    let mut entry = app
        .store
        .get_meal_plan_entry(id)
        .map_err(map_err)?
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("meal plan entry `{id}` not found"),
        })?;
    let now = app.next_timestamp_ms();
    entry.servings = servings;
    entry.updated_at_ms = now;
    app.store
        .atomic(|| {
            app.store
                .ensure_synced_recipe(entry.recipe_id, &mut app.hlc_clock, now)?;
            app.store
                .record_meal_plan_upsert(&entry, &mut app.hlc_clock, now)?;
            super::shopping::rebuild(&app.store, &mut app.hlc_clock, now, None, None)
        })
        .map_err(map_err)?;
    Ok(json!({ "entry": entry }))
}

fn handle_remove(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id = parse_entry_id(req_str(params, "entry_id")?)?;
    let now = app.next_timestamp_ms();
    app.store
        .atomic(|| {
            app.store
                .record_meal_plan_tombstone(id, &mut app.hlc_clock, now)?;
            super::shopping::rebuild(&app.store, &mut app.hlc_clock, now, None, None)
        })
        .map_err(map_err)?;
    Ok(json!({ "removed": true, "entry_id": id }))
}

fn handle_start_cook(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id = parse_entry_id(req_str(params, "entry_id")?)?;
    let entry = app
        .store
        .get_meal_plan_entry(id)
        .map_err(map_err)?
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("meal plan entry `{id}` not found"),
        })?;
    let recipe = app
        .store
        .get_recipe(entry.recipe_id)
        .map_err(map_err)?
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("recipe `{}` not found", entry.recipe_id),
        })?;
    let now = app.next_timestamp_ms();
    let session = CookSession::start(&recipe, entry.servings, now).map_err(map_err)?;
    let session_id = session.id;
    app.sessions.insert(session_id, session.clone());
    app.active_session_id = Some(session_id);
    Ok(json!({ "session": session, "entry_id": id }))
}

fn parse_entry_id(raw: &str) -> Result<MealPlanEntryId, ActionError> {
    MealPlanEntryId::parse(raw).map_err(|e| invalid(e.to_string()))
}
