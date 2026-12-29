//! Typed LAN QR `DeviceSyncSession` actions (ADR-0009).

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use mise_core::QrSyncPayload;
use mise_store::join_lan_qr_sync_session;
use serde_json::{Value, json};

use crate::actions::{object_schema, req_str};
use crate::{MiseKernelApp, map_err};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.validate_qr_sync_payload",
            "Validate QR Sync Payload",
            "Decode and verify a scanned LAN QR sync URI before connecting",
            ActionRisk::Read,
            object_schema(
                json!({
                    "qr_uri": { "type": "string" }
                }),
                &["qr_uri"],
            ),
        ),
        ActionDescriptor::new(
            "mise.join_qr_sync_session",
            "Join LAN QR Sync Session",
            "Connect to a peer device over LAN using a scanned QR URI and sync history + media",
            ActionRisk::Write,
            object_schema(
                json!({
                    "qr_uri": { "type": "string" },
                    "device_name": { "type": "string" }
                }),
                &["qr_uri"],
            ),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    match request.action.as_str() {
        "mise.validate_qr_sync_payload" => Some(handle_validate(app, &request.params)),
        "mise.join_qr_sync_session" => Some(handle_join(app, &request.params)),
        _ => None,
    }
}

fn handle_validate(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let qr_uri = req_str(params, "qr_uri")?;
    let now = if app._ephemeral_media_dir.is_some() {
        app.next_timestamp_ms()
    } else {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64
    };
    let payload = QrSyncPayload::decode_and_verify(qr_uri, now).map_err(map_err)?;
    Ok(json!({
        "valid": true,
        "session_id": payload.session_id,
        "device_name": payload.device_name,
        "host_addr": payload.host_addr,
        "expires_at_ms": payload.expires_at_ms
    }))
}

fn handle_join(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let qr_uri = req_str(params, "qr_uri")?;
    let device_name = params
        .get("device_name")
        .and_then(Value::as_str)
        .unwrap_or("Mise Device");
    let now = if app._ephemeral_media_dir.is_some() {
        app.next_timestamp_ms()
    } else {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64
    };
    let report = join_lan_qr_sync_session(
        qr_uri,
        device_name,
        &app.store,
        &app.media,
        &mut app.hlc_clock,
        now,
    )
    .map_err(map_err)?;
    Ok(json!({ "report": report }))
}
