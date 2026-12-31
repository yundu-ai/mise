//! Typed LAN QR `DeviceSyncSession` actions (ADR-0009).

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk, ActorKind};
use mise_core::{DeviceSyncReport, QrSyncPayload};
use mise_store::join_lan_qr_sync_session;
use serde_json::{Value, json};

use crate::actions::{invalid, object_schema, req_str, sync_now_ms};
use crate::{MiseKernelApp, map_err};

pub const LAST_QR: &str = "last_qr_success_ms";

impl MiseKernelApp {
    /// Hand a single pre-bound listener to a dedicated pairing kernel.
    pub fn with_qr_listener(mut self, listener: mise_store::LanQrSyncHost) -> Self {
        self.qr_listener = Some(listener);
        self
    }
}

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.host_qr_sync_session",
            "Host LAN QR Sync Session",
            "Accept one peer on a pre-bound LAN listener and sync history + media",
            ActionRisk::Write,
            object_schema(json!({}), &[]),
        ),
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
        "mise.host_qr_sync_session" if request.actor.kind != ActorKind::System => {
            Some(Err(super::sync_permission_denied(request)))
        }
        "mise.host_qr_sync_session" => Some(handle_host(app)),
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
        sync_now_ms()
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
        sync_now_ms()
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
    record_transfer(app, report)
}

fn handle_host(app: &mut MiseKernelApp) -> Result<Value, ActionError> {
    let listener = app
        .qr_listener
        .take()
        .ok_or_else(|| invalid("no active QR listener"))?;
    let report = listener
        .accept_and_sync_once(&app.store, &app.media, &mut app.hlc_clock, sync_now_ms())
        .map_err(map_err)?;
    record_transfer(app, report)
}

fn record_transfer(app: &MiseKernelApp, report: DeviceSyncReport) -> Result<Value, ActionError> {
    app.store
        .set_app_meta(LAST_QR, &sync_now_ms().to_string())
        .map_err(map_err)?;
    Ok(json!({ "report": report }))
}
