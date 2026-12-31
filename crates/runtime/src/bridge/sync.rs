//! Async-host sync outbox peek/ack and HLC-LWW remote delta merge bridge (ADR-0004).

use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use mise_kernel::{CLOUD_ACCOUNT, CLOUD_TIME};
use serde_json::{Value, json};

use crate::controller::MiseRuntime;

pub(super) fn try_dispatch(
    runtime: &MiseRuntime,
    op: &str,
    params: &Value,
) -> Option<Result<Value, String>> {
    match op {
        "sync.peek_outbox" => Some(op_sync_peek_outbox(runtime)),
        "sync.ack_outbox" => Some(dispatch_sync(runtime, "mise.ack_outbox", params)),
        "sync.apply_remote_ops" => Some(dispatch_sync(runtime, "mise.apply_remote_ops", params)),
        "sync.commit_cloud" => Some(dispatch_sync(runtime, "mise.commit_cloud", params)),
        _ => None,
    }
}

fn op_sync_peek_outbox(runtime: &MiseRuntime) -> Result<Value, String> {
    let handle = runtime.kernel_handle();
    let kernel = handle.lock().map_err(|_| "kernel lock poisoned")?;
    let pending = kernel
        .app()
        .store()
        .peek_sync_outbox()
        .map_err(|e| e.to_string())?;
    let max_seq = pending.last().map(|(seq, _)| *seq).unwrap_or(0);
    let ops: Vec<Value> = pending
        .into_iter()
        .map(|(_, op)| {
            json!({
                "entityKind": op.entity_kind.as_str(),
                "entityId": op.entity_id,
                "parentId": op.parent_id,
                "field": op.field,
                "valueJson": op.value_json,
                "hlcPhysicalMs": op.hlc.physical_ms,
                "hlcLogical": op.hlc.logical,
                "hlcNodeId": op.hlc.node_id,
            })
        })
        .collect();
    Ok(json!({ "maxSeq": max_seq, "ops": ops }))
}

fn dispatch_sync(runtime: &MiseRuntime, action: &str, params: &Value) -> Result<Value, String> {
    let handle = runtime.kernel_handle();
    let mut kernel = handle.lock().map_err(|_| "kernel lock poisoned")?;
    match kernel
        .dispatch(ActionRequest::new(
            Actor::system("sync"),
            action,
            params.clone(),
        ))
        .map_err(|err| err.to_string())?
    {
        DispatchOutcome::Applied(out) => Ok(out.output),
        _ => Err("system sync was not applied".into()),
    }
}

impl MiseRuntime {
    pub fn cloud_enabled() -> bool {
        cfg!(all(debug_assertions, target_vendor = "apple"))
            && option_env!("MISE_CLOUD_DEVICE_TEST") == Some("1")
    }

    pub fn pending_cloud_changes(&self) -> Option<usize> {
        let kernel = self.kernel.lock().ok()?;
        kernel.app().store().sync_outbox_count().ok()
    }

    pub fn last_cloud_sync(&self) -> Option<String> {
        self.local_sync_time(CLOUD_TIME)
    }

    pub fn last_qr_transfer(&self) -> Option<String> {
        self.local_sync_time(mise_kernel::LAST_QR)
    }

    fn local_sync_time(&self, key: &str) -> Option<String> {
        let kernel = self.kernel.lock().ok()?;
        let ms = kernel.app().store().get_app_meta(key).ok()??.parse().ok()?;
        Some(
            chrono::DateTime::from_timestamp_millis(ms)?
                .with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string(),
        )
    }

    pub fn request_cloud_sync(&self) -> Option<i64> {
        if !Self::cloud_enabled() {
            return None;
        }
        let mut batch = op_sync_peek_outbox(self).ok()?;
        let seq = batch["maxSeq"].as_i64()?;
        let account = self
            .kernel
            .lock()
            .ok()?
            .app()
            .store()
            .get_app_meta(CLOUD_ACCOUNT)
            .ok()?;
        batch["account"] = json!(account);
        self.capabilities
            .lock()
            .ok()?
            .request_cloud_sync(&batch.to_string())
            .then_some(seq)
    }

    pub fn finish_cloud_sync(&self, seq: i64, event: &Value) -> bool {
        Self::cloud_enabled()
            && event["ok"] == true
            && event["maxSeq"] == seq
            && dispatch_sync(
                self,
                "mise.commit_cloud",
                &json!({"ops":event["ops"],"account":event["account"],"maxSeq":seq}),
            )
            .is_ok()
    }
}
