//! Host-only sync actions. A confirmed batch and its remote changes commit together.
use super::object_schema;
use crate::MiseKernelApp;
use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk, ActorKind};
use mise_core::{HlcTimestamp, SyncEntityKind, SyncFieldOp};
use serde_json::{Value, json};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    let seq = json!({"type":"integer","minimum":0});
    let ops = json!({"type":"array","items":{"type":"object"}});
    vec![
        ActionDescriptor::new(
            "mise.commit_cloud",
            "Commit Cloud Batch",
            "Merge verified updates and acknowledge the uploaded batch",
            ActionRisk::Write,
            object_schema(
                json!({"account":{"type":"string","minLength":1},"maxSeq":seq,"ops":ops}),
                &["account", "maxSeq", "ops"],
            ),
        ),
        ActionDescriptor::new(
            "mise.ack_outbox",
            "Acknowledge Outbox",
            "Acknowledge an uploaded sync batch",
            ActionRisk::Write,
            object_schema(json!({"maxSeq":seq}), &["maxSeq"]),
        ),
        ActionDescriptor::new(
            "mise.apply_remote_ops",
            "Apply Remote Operations",
            "Merge a downloaded sync batch",
            ActionRisk::Write,
            object_schema(json!({"ops":ops}), &["ops"]),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    let handler = match request.action.as_str() {
        "mise.commit_cloud" => commit_cloud,
        "mise.ack_outbox" => op_sync_ack_outbox,
        "mise.apply_remote_ops" => merge_remote,
        _ => return None,
    };
    if request.actor.kind != ActorKind::System {
        return Some(Err(super::sync_permission_denied(request)));
    }
    Some(handler(app, &request.params).map_err(|reason| ActionError::ExecutionFailed { reason }))
}

fn op_sync_ack_outbox(app: &MiseKernelApp, params: &Value) -> Result<Value, String> {
    let max_seq = params
        .get("maxSeq")
        .and_then(Value::as_i64)
        .filter(|s| *s >= 0)
        .ok_or_else(|| "missing integer `maxSeq`".to_string())?;
    app.store()
        .ack_sync_outbox_up_to(max_seq)
        .map_err(|e| e.to_string())?;
    Ok(json!({ "ackedSeq": max_seq }))
}

pub const CLOUD_TIME: &str = "last_cloud_success_ms";
pub const CLOUD_ACCOUNT: &str = "cloud_account";

fn commit_cloud(app: &MiseKernelApp, params: &Value) -> Result<Value, String> {
    let seq = params["maxSeq"]
        .as_i64()
        .filter(|s| *s >= 0)
        .ok_or("missing cloud sequence")?;
    let account = params["account"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("missing account")?;
    apply_remote_ops(app, params, Some((seq, account)))
}

fn merge_remote(app: &MiseKernelApp, params: &Value) -> Result<Value, String> {
    apply_remote_ops(app, params, None)
}

fn apply_remote_ops(
    app: &MiseKernelApp,
    params: &Value,
    receipt: Option<(i64, &str)>,
) -> Result<Value, String> {
    let ops = params
        .get("ops")
        .and_then(Value::as_array)
        .ok_or_else(|| "missing array `ops`".to_string())?;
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
    let store = app.store();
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
                store.set_app_meta(CLOUD_TIME, &crate::actions::sync_now_ms().to_string())?;
            }
            Ok(applied)
        })
        .map_err(|e| e.to_string())?;
    app.observe_remote_commit();
    Ok(json!({ "applied": applied }))
}
