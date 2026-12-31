//! Typed `ActionDescriptor` registry and dispatcher for `MiseKernelApp`.

mod cloud;
pub use cloud::{CLOUD_ACCOUNT, CLOUD_TIME};
mod contracts;
mod cooking;
mod drafts;
mod inbox;
#[cfg(test)]
mod inbox_tests;
mod logs;
mod meal_plan;
mod plugins;
mod profile;
mod qr_sync;
pub use qr_sync::LAST_QR;
mod recipes;
mod shopping;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod v1_tests;

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest};
use mise_core::RecipeId;
use serde_json::{Value, json};

use crate::MiseKernelApp;

const SCHEMA_DRAFT_2020_12: &str = "https://json-schema.org/draft/2020-12/schema";

pub(crate) fn object_schema(properties: Value, required: &[&str]) -> Value {
    let mut obj = json!({
        "$schema": SCHEMA_DRAFT_2020_12,
        "type": "object",
        "additionalProperties": false,
    });
    if let Some(map) = obj.as_object_mut() {
        if !properties.as_object().is_none_or(serde_json::Map::is_empty) {
            map.insert("properties".into(), properties);
        }
        if !required.is_empty() {
            map.insert("required".into(), json!(required));
        }
    }
    obj
}

pub(crate) fn descriptors() -> Vec<ActionDescriptor> {
    let mut list = recipes::descriptors();
    list.extend(logs::descriptors());
    list.extend(cooking::descriptors());
    list.extend(drafts::descriptors());
    list.extend(contracts::descriptors());
    list.extend(plugins::descriptors());
    list.extend(profile::descriptors());
    list.extend(meal_plan::descriptors());
    list.extend(shopping::descriptors());
    list.extend(inbox::descriptors());
    list.extend(qr_sync::descriptors());
    list.extend(cloud::descriptors());
    list
}

pub(crate) fn dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Result<Value, ActionError> {
    if let Some(res) = recipes::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = logs::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = cooking::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = drafts::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = contracts::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = plugins::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = profile::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = meal_plan::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = shopping::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = inbox::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = cloud::try_dispatch(app, request) {
        return res;
    }
    if let Some(res) = qr_sync::try_dispatch(app, request) {
        return res;
    }
    Err(ActionError::UnknownAction {
        action: request.action.clone(),
    })
}

pub(crate) fn req_str<'a>(params: &'a Value, field: &str) -> Result<&'a str, ActionError> {
    params
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("missing string `{field}`")))
}

pub(crate) fn parse_recipe_id(raw: &str) -> Result<RecipeId, ActionError> {
    RecipeId::parse(raw).map_err(|e| invalid(e.to_string()))
}

pub(crate) fn invalid(reason: impl Into<String>) -> ActionError {
    ActionError::InvalidParams {
        reason: reason.into(),
    }
}

fn sync_now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

fn sync_permission_denied(request: &ActionRequest) -> ActionError {
    ActionError::PermissionDenied {
        actor: request.actor.clone(),
        action: request.action.clone(),
        reason: "sync requires the system actor".into(),
    }
}
