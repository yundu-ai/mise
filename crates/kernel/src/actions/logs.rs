//! Append-only `CookLog` actions isolated from parent `Recipe` mutations.

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use mise_core::{CookLog, CookLogId, MediaId};
use serde_json::{Value, json};

use super::{invalid, object_schema, parse_recipe_id, req_str};
use crate::{MiseKernelApp, map_err};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.add_cook_log",
            "Add Cook Log",
            "Record a new append-only CookLog attached to a Recipe without mutating the Recipe",
            ActionRisk::Write,
            object_schema(
                json!({
                    "recipe_id": { "type": "string" },
                    "rating": { "type": ["integer", "null"], "minimum": 1, "maximum": 5 },
                    "notes": { "type": "string" },
                    "media_ids": { "type": "array", "items": { "type": "string" } }
                }),
                &["recipe_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.list_cook_logs",
            "List Cook Logs",
            "List chronological CookLog entries attached to a Recipe",
            ActionRisk::Read,
            object_schema(json!({ "recipe_id": { "type": "string" } }), &["recipe_id"]),
        ),
        ActionDescriptor::new(
            "mise.update_cook_log",
            "Update Cook Log",
            "Update notes or rating on an existing CookLog without touching its parent Recipe",
            ActionRisk::Write,
            object_schema(
                json!({
                    "recipe_id": { "type": "string" },
                    "cook_log_id": { "type": "string" },
                    "rating": { "type": ["integer", "null"], "minimum": 1, "maximum": 5 },
                    "notes": { "type": "string" }
                }),
                &["recipe_id", "cook_log_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.delete_cook_log",
            "Delete Cook Log",
            "Delete a CookLog entry without modifying its parent Recipe",
            ActionRisk::Destructive,
            object_schema(
                json!({ "cook_log_id": { "type": "string" } }),
                &["cook_log_id"],
            ),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    match request.action.as_str() {
        "mise.add_cook_log" => Some(add_cook_log(app, &request.params)),
        "mise.list_cook_logs" => Some(list_cook_logs(app, &request.params)),
        "mise.update_cook_log" => Some(update_cook_log(app, &request.params)),
        "mise.delete_cook_log" => Some(delete_cook_log(app, &request.params)),
        _ => None,
    }
}

fn add_cook_log(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let recipe_id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    if app.store.get_recipe(recipe_id).map_err(map_err)?.is_none() {
        return Err(ActionError::ExecutionFailed {
            reason: format!("recipe `{recipe_id}` not found"),
        });
    }
    let rating = params
        .get("rating")
        .and_then(Value::as_u64)
        .map(|r| u8::try_from(r).map_err(|_| invalid("rating out of range")))
        .transpose()?;
    let notes = params.get("notes").and_then(Value::as_str).unwrap_or("");
    let mut media_ids = Vec::new();
    if let Some(arr) = params.get("media_ids").and_then(Value::as_array) {
        for item in arr {
            let raw = item
                .as_str()
                .ok_or_else(|| invalid("media_ids entries must be strings"))?;
            media_ids.push(MediaId::parse(raw).map_err(map_err)?);
        }
    }

    let now = app.next_timestamp_ms();
    let log = CookLog::new(recipe_id, now, rating, notes, media_ids).map_err(map_err)?;
    app.store.upsert_cook_log(&log).map_err(map_err)?;
    Ok(json!({ "cook_log": log }))
}

fn list_cook_logs(app: &MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let recipe_id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let logs = app.store.list_cook_logs(recipe_id).map_err(map_err)?;
    Ok(json!({ "cook_logs": logs, "count": logs.len() }))
}

fn update_cook_log(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let recipe_id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let id =
        CookLogId::parse(req_str(params, "cook_log_id")?).map_err(|e| invalid(e.to_string()))?;
    let mut log = app
        .store
        .list_cook_logs(recipe_id)
        .map_err(map_err)?
        .into_iter()
        .find(|l| l.id == id)
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("cook log `{id}` not found"),
        })?;
    if let Some(r_val) = params.get("rating") {
        log.rating = match r_val.as_u64() {
            Some(r) if (1..=5).contains(&r) => Some(r as u8),
            Some(_) => return Err(invalid("rating must be between 1 and 5")),
            None => None,
        };
    }
    if let Some(notes) = params.get("notes").and_then(Value::as_str) {
        log.notes = notes.trim().to_string();
    }
    app.store.upsert_cook_log(&log).map_err(map_err)?;
    Ok(json!({ "cook_log": log }))
}

fn delete_cook_log(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id =
        CookLogId::parse(req_str(params, "cook_log_id")?).map_err(|e| invalid(e.to_string()))?;
    let deleted = app.store.delete_cook_log(id).map_err(map_err)?;
    Ok(json!({ "deleted": deleted, "cook_log_id": id }))
}
