//! Narrow JSON command seam powering Apple `AppIntents`, `CloudKitSyncTransport`,
//! and future native platform bridges directly against the live SQLite `MiseRuntime`.

mod intents;
mod sync;

use serde_json::{Value, json};

use crate::controller::MiseRuntime;

/// Executes one JSON bridge request (`{ "op": "...", "params": { ... } }`) against `runtime`
/// and returns a JSON envelope (`{ "ok": true, "data": ... }` or `{ "ok": false, "error": ... }`).
pub fn dispatch_bridge_json(runtime: &MiseRuntime, request_json: &str) -> String {
    match handle_request(runtime, request_json) {
        Ok(data) => json!({ "ok": true, "data": data }).to_string(),
        Err(err) => json!({ "ok": false, "error": err }).to_string(),
    }
}

fn handle_request(runtime: &MiseRuntime, request_json: &str) -> Result<Value, String> {
    let req: Value =
        serde_json::from_str(request_json).map_err(|e| format!("invalid bridge json: {e}"))?;
    let op = req
        .get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing string `op`".to_string())?;
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    if let Some(result) = intents::try_dispatch(runtime, op, &params) {
        return result;
    }
    if let Some(result) = sync::try_dispatch(runtime, op, &params) {
        return result;
    }
    Err(format!("unknown bridge op `{op}`"))
}
