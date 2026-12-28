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
        "sync.apply_remote_ops" => Some(op_sync_apply_remote_ops(runtime, params)),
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

fn op_sync_apply_remote_ops(runtime: &MiseRuntime, params: &Value) -> Result<Value, String> {
    let ops = params
        .get("ops")
        .and_then(Value::as_array)
        .ok_or_else(|| "missing array `ops`".to_string())?;
    let handle = runtime.kernel_handle();
    let kernel = handle.lock().map_err(|_| "kernel lock poisoned")?;
    let mut applied = 0usize;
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
                raw["hlcPhysicalMs"].as_i64().unwrap_or(0),
                raw["hlcLogical"].as_u64().unwrap_or(0) as u32,
                raw["hlcNodeId"].as_str().unwrap_or("remote").to_string(),
            ),
        };
        if kernel
            .app()
            .store()
            .apply_remote_sync_op(&op)
            .map_err(|e| e.to_string())?
        {
            applied += 1;
        }
    }
    Ok(json!({ "applied": applied }))
}
