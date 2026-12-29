//! Typed `ShoppingList` aggregation, pantry staple memory, and export actions.

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use mise_core::{
    AisleCategory, PantryStaple, ShoppingAmountEntry, ShoppingListItem, ShoppingListItemId,
    build_shopping_list, format_shopping_list_text, normalize_ingredient_key,
    shopping_list_reminder_items,
};
use serde_json::{Value, json};

use crate::actions::{invalid, object_schema, req_str};
use crate::{MiseKernelApp, map_err};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.list_shopping_list",
            "List Shopping List",
            "List all ShoppingList items grouped by supermarket aisle and remembered pantry staples",
            ActionRisk::Read,
            object_schema(json!({}), &[]),
        ),
        ActionDescriptor::new(
            "mise.generate_shopping_list",
            "Generate Shopping List",
            "Aggregate planned Recipes from a MealPlan date range into ShoppingList items using safe unit merging",
            ActionRisk::Write,
            object_schema(
                json!({
                    "start_date": { "type": "string" },
                    "end_date": { "type": "string" }
                }),
                &[],
            ),
        ),
        ActionDescriptor::new(
            "mise.toggle_shopping_item",
            "Toggle Shopping Item",
            "Toggle checked (purchased) state on a ShoppingList item",
            ActionRisk::Write,
            object_schema(
                json!({
                    "item_id": { "type": "string" },
                    "checked": { "type": "boolean" }
                }),
                &["item_id", "checked"],
            ),
        ),
        ActionDescriptor::new(
            "mise.add_manual_shopping_item",
            "Add Manual Shopping Item",
            "Add an ad-hoc grocery or household item to the ShoppingList",
            ActionRisk::Write,
            object_schema(
                json!({
                    "name": { "type": "string" },
                    "note": { "type": "string" },
                    "aisle": { "type": "string", "enum": ["produce", "meat_seafood_eggs", "pantry_seasonings", "chilled_frozen", "other"] }
                }),
                &["name"],
            ),
        ),
        ActionDescriptor::new(
            "mise.mark_pantry_staple",
            "Mark Pantry Staple",
            "Remember or unremember an ingredient as already stocked in the pantry",
            ActionRisk::Write,
            object_schema(
                json!({
                    "ingredient_name": { "type": "string" },
                    "in_pantry": { "type": "boolean" }
                }),
                &["ingredient_name", "in_pantry"],
            ),
        ),
        ActionDescriptor::new(
            "mise.export_shopping_list",
            "Export Shopping List",
            "Export unchecked, non-pantry ShoppingList items as formatted text and Apple Reminders lines",
            ActionRisk::Read,
            object_schema(json!({}), &[]),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    match request.action.as_str() {
        "mise.list_shopping_list" => Some(handle_list(app)),
        "mise.generate_shopping_list" => Some(handle_generate(app, &request.params)),
        "mise.toggle_shopping_item" => Some(handle_toggle(app, &request.params)),
        "mise.add_manual_shopping_item" => Some(handle_add_manual(app, &request.params)),
        "mise.mark_pantry_staple" => Some(handle_mark_staple(app, &request.params)),
        "mise.export_shopping_list" => Some(handle_export(app)),
        _ => None,
    }
}

fn handle_list(app: &MiseKernelApp) -> Result<Value, ActionError> {
    let items = app.store.list_shopping_items().map_err(map_err)?;
    let staples = app.store.list_pantry_staples().map_err(map_err)?;
    Ok(json!({ "items": items, "pantry_staples": staples }))
}

fn handle_generate(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let start = params.get("start_date").and_then(Value::as_str);
    let end = params.get("end_date").and_then(Value::as_str);
    let now = app.next_timestamp_ms();
    app.store
        .atomic(|| rebuild(&app.store, &mut app.hlc_clock, now, start, end))
        .map_err(map_err)
}

pub(super) fn rebuild(
    store: &mise_store::MiseStore,
    clock: &mut mise_core::HlcClock,
    now: i64,
    start: Option<&str>,
    end: Option<&str>,
) -> Result<Value, mise_core::MiseError> {
    let entries = store.list_meal_plan_range(start, end)?;
    let mut planned = Vec::with_capacity(entries.len());
    for entry in entries {
        if let Some(recipe) = store.get_recipe(entry.recipe_id)? {
            planned.push((recipe, entry.servings));
        }
    }
    let staple_names: Vec<String> = store
        .list_pantry_staples()?
        .into_iter()
        .map(|s| s.ingredient_name)
        .collect();

    let mut generated = build_shopping_list(&planned, &staple_names, now);

    let generated_count = generated.len();
    let existing = store.list_shopping_items()?;
    for old in existing.into_iter().filter(|i| !i.is_manual) {
        if let Some(idx) = generated.iter().position(|item| {
            item.ingredient_name == old.ingredient_name
                && item.amounts == old.amounts
                && item.in_pantry == old.in_pantry
                && item.aisle == old.aisle
        }) {
            generated.swap_remove(idx);
            continue;
        }
        // A renamed dish or a smaller portion does not invalidate an existing purchase.
        if let Some(item) = generated
            .iter_mut()
            .find(|i| i.ingredient_name == old.ingredient_name)
        {
            item.id = old.id;
            item.checked = old.checked
                && item.amounts.len() == old.amounts.len()
                && item.amounts.iter().zip(&old.amounts).all(|(new, prev)| {
                    new.unit == prev.unit
                        && new.note == prev.note
                        && match (new.quantity, prev.quantity) {
                            (Some(a), Some(b)) => a <= b,
                            (None, None) => true,
                            _ => false,
                        }
                });
            continue;
        }
        store.record_shopping_item_tombstone(old.id, clock, now)?;
    }
    for item in &generated {
        store.record_shopping_item_upsert(item, clock, now)?;
    }

    let all = store.list_shopping_items()?;
    Ok(json!({ "generated_count": generated_count, "items": all }))
}

fn handle_toggle(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id = ShoppingListItemId::parse(req_str(params, "item_id")?)
        .map_err(|e| invalid(e.to_string()))?;
    let checked = params
        .get("checked")
        .and_then(Value::as_bool)
        .ok_or_else(|| invalid("missing boolean `checked`"))?;
    let mut item = app
        .store
        .get_shopping_item(id)
        .map_err(map_err)?
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("shopping item `{id}` not found"),
        })?;
    let now = app.next_timestamp_ms();
    item.checked = checked;
    item.updated_at_ms = now;
    app.store
        .record_shopping_item_upsert(&item, &mut app.hlc_clock, now)
        .map_err(map_err)?;
    Ok(json!({ "item": item }))
}

fn handle_add_manual(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let name = req_str(params, "name")?.trim();
    if name.is_empty() {
        return Err(invalid("manual shopping item `name` cannot be empty"));
    }
    let aisle = match params.get("aisle").and_then(Value::as_str) {
        Some(raw) => AisleCategory::parse(raw).map_err(map_err)?,
        None => AisleCategory::infer_from_name(name),
    };
    let note = params
        .get("note")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let now = app.next_timestamp_ms();
    let item = ShoppingListItem {
        id: ShoppingListItemId::new(),
        ingredient_name: name.to_string(),
        aisle,
        amounts: vec![ShoppingAmountEntry {
            quantity: None,
            unit: None,
            note,
            source_recipes: Vec::new(),
        }],
        checked: false,
        in_pantry: false,
        is_manual: true,
        updated_at_ms: now,
    };
    app.store
        .record_shopping_item_upsert(&item, &mut app.hlc_clock, now)
        .map_err(map_err)?;
    Ok(json!({ "item": item }))
}

fn handle_mark_staple(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let name = req_str(params, "ingredient_name")?.trim();
    if name.is_empty() {
        return Err(invalid("`ingredient_name` cannot be empty"));
    }
    let in_pantry = params
        .get("in_pantry")
        .and_then(Value::as_bool)
        .ok_or_else(|| invalid("missing boolean `in_pantry`"))?;
    let now = app.next_timestamp_ms();
    if in_pantry {
        let staple = PantryStaple {
            ingredient_name: name.to_string(),
            updated_at_ms: now,
        };
        app.store
            .record_pantry_staple_upsert(&staple, &mut app.hlc_clock, now)
            .map_err(map_err)?;
    } else {
        app.store
            .record_pantry_staple_tombstone(name, &mut app.hlc_clock, now)
            .map_err(map_err)?;
    }

    // Reflect change immediately on matching current shopping list items.
    let target_key = normalize_ingredient_key(name);
    for mut item in app.store.list_shopping_items().map_err(map_err)? {
        if normalize_ingredient_key(&item.ingredient_name) == target_key {
            item.in_pantry = in_pantry;
            item.updated_at_ms = now;
            app.store
                .record_shopping_item_upsert(&item, &mut app.hlc_clock, now)
                .map_err(map_err)?;
        }
    }
    Ok(json!({ "ingredient_name": name, "in_pantry": in_pantry }))
}

fn handle_export(app: &MiseKernelApp) -> Result<Value, ActionError> {
    let items = app.store.list_shopping_items().map_err(map_err)?;
    let text = format_shopping_list_text(&items);
    let reminders = shopping_list_reminder_items(&items);
    Ok(json!({ "text": text, "reminders": reminders }))
}
