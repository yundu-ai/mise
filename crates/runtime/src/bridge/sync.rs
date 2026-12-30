//! Async-host sync outbox peek/ack and HLC-LWW remote delta merge bridge (ADR-0004).

use mise_core::{HlcTimestamp, SyncEntityKind, SyncFieldOp};
use serde_json::{Value, json};

use crate::controller::MiseRuntime;

pub(super) fn try_dispatch(
    runtime: &MiseRuntime,
    op: &str,
    params: &Value,
) -> Option<Result<Value, String>> {
    match op {
        "sync.peek_outbox" => Some(op_sync_peek_outbox(runtime)),
        "sync.ack_outbox" => Some(op_sync_ack_outbox(runtime, params)),
        "sync.apply_remote_ops" => Some(apply_remote_ops(runtime, params, None)),
        "sync.commit_cloud" => Some(commit_cloud(runtime, params)),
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

fn op_sync_ack_outbox(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let max_seq = params
        .get("maxSeq")
        .and_then(Value::as_i64)
        .ok_or_else(|| "missing integer `maxSeq`".to_string())?;
    let handle = runtime.kernel_handle();
    let kernel = handle.lock().map_err(|_| "kernel lock poisoned")?;
    kernel
        .app()
        .store()
        .ack_sync_outbox_up_to(max_seq)
        .map_err(|e| e.to_string())?;
    Ok(json!({ "ackedSeq": max_seq }))
}

const CLOUD_TIME: &str = "last_cloud_success_ms";
const CLOUD_ACCOUNT: &str = "cloud_account";

fn commit_cloud(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let seq = params["maxSeq"]
        .as_i64()
        .filter(|s| *s >= 0)
        .ok_or("missing cloud sequence")?;
    let account = params["account"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("missing account")?;
    apply_remote_ops(runtime, params, Some((seq, account)))
}

fn apply_remote_ops(
    runtime: &MiseRuntime,
    params: &Value,
    receipt: Option<(i64, &str)>,
) -> Result<Value, String> {
    let ops = params
        .get("ops")
        .and_then(Value::as_array)
        .ok_or_else(|| "missing array `ops`".to_string())?;
    let handle = runtime.kernel_handle();
    let kernel = handle.lock().map_err(|_| "kernel lock poisoned")?;
    let mut changes = Vec::with_capacity(ops.len());
    for raw in ops {
        let kind_str = raw["entityKind"]
            .as_str()
            .ok_or_else(|| "missing `entityKind`".to_string())?;
        let op = SyncFieldOp {
            entity_kind: SyncEntityKind::parse(kind_str).map_err(|e| e.to_string())?,
            entity_id: raw["entityId"]
                .as_str()
                .ok_or_else(|| "missing `entityId`".to_string())?
                .to_string(),
            parent_id: raw["parentId"].as_str().map(ToString::to_string),
            field: raw["field"]
                .as_str()
                .ok_or_else(|| "missing `field`".to_string())?
                .to_string(),
            value_json: raw["valueJson"]
                .as_str()
                .ok_or_else(|| "missing `valueJson`".to_string())?
                .to_string(),
            hlc: HlcTimestamp::new(
                raw["hlcPhysicalMs"]
                    .as_i64()
                    .ok_or("missing physical clock")?,
                raw["hlcLogical"]
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or("invalid logical clock")?,
                raw["hlcNodeId"]
                    .as_str()
                    .ok_or("missing node ID")?
                    .to_string(),
            ),
        };
        changes.push(op);
    }
    changes.sort_by(|a, b| a.hlc.cmp(&b.hlc));
    let store = kernel.app().store();
    let applied = store
        .atomic(|| {
            let mut applied = 0;
            for change in &changes {
                if store.apply_remote_sync_op(change)? {
                    applied += 1;
                }
            }
            if let Some((seq, account)) = receipt {
                if store
                    .get_app_meta(CLOUD_ACCOUNT)?
                    .is_some_and(|a| a != account)
                {
                    return Err(mise_core::MiseError::Conflict(
                        "Cloud account changed".into(),
                    ));
                }
                store.ack_sync_outbox_up_to(seq)?;
                store.set_app_meta(CLOUD_ACCOUNT, account)?;
                store.set_app_meta(
                    CLOUD_TIME,
                    &chrono::Utc::now().timestamp_millis().to_string(),
                )?;
            }
            Ok(applied)
        })
        .map_err(|e| e.to_string())?;
    kernel.app().observe_remote_commit();
    Ok(json!({ "applied": applied }))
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
        let kernel = self.kernel.lock().ok()?;
        let ms = kernel
            .app()
            .store()
            .get_app_meta(CLOUD_TIME)
            .ok()??
            .parse()
            .ok()?;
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
            && commit_cloud(self, event).is_ok()
    }
}
