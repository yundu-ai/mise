//! Async-host sync outbox peek/ack, HLC-LWW remote delta merge bridge, and dual-channel
//! observability (`CloudKit` + LAN QR `DeviceSyncSession`, ADR-0004 & ADR-0009).

use ironside_core::agent::{ActionRequest, Actor, DispatchOutcome};
use mise_kernel::{CLOUD_ACCOUNT, CLOUD_TIME, LAST_QR};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::controller::MiseRuntime;

/// Lifecycle status of a sync channel for user-facing observability (Ticket 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncChannelState {
    #[default]
    Idle,
    Waiting,
    Completed,
    Cancelled,
    Failed,
}

/// Point-in-time observability snapshot for one sync channel (CloudKit or LAN QR).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyncChannelStatus {
    pub enabled: bool,
    pub state: SyncChannelState,
    pub last_success_ms: Option<i64>,
    pub last_success_local: Option<String>,
    pub pending_changes: Option<usize>,
    pub last_error: Option<String>,
    pub retryable: bool,
}

/// Combined observability snapshot across CloudKit and LAN QR `DeviceSyncSession`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyncObservability {
    pub cloud: SyncChannelStatus,
    pub qr: SyncChannelStatus,
}

#[derive(Debug, Default)]
pub(crate) struct SyncTracker {
    pub cloud_state: SyncChannelState,
    pub cloud_error: Option<String>,
    pub cloud_pending_seq: Option<i64>,
    pub last_cloud_request_ms: Option<i64>,
    pub qr_state: SyncChannelState,
    pub qr_error: Option<String>,
    #[cfg(test)]
    pub cloud_enabled_override: Option<bool>,
}

pub(super) fn try_dispatch(
    runtime: &MiseRuntime,
    op: &str,
    params: &Value,
) -> Option<Result<Value, String>> {
    match op {
        "sync.peek_outbox" => Some(op_sync_peek_outbox(runtime)),
        "sync.ack_outbox" => Some(dispatch_sync(runtime, "mise.ack_outbox", params)),
        "sync.apply_remote_ops" => Some(dispatch_sync(runtime, "mise.apply_remote_ops", params)),
        "sync.commit_cloud" => {
            let res = dispatch_sync(runtime, "mise.commit_cloud", params);
            match &res {
                Ok(_) => runtime.record_cloud_sync_state(SyncChannelState::Completed, None),
                Err(err) => {
                    runtime.record_cloud_sync_state(SyncChannelState::Failed, Some(err.clone()))
                }
            }
            Some(res)
        }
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
    /// Default minimum interval between automatic foreground/write-triggered cloud sync requests.
    pub const DEFAULT_CLOUD_SYNC_THROTTLE_MS: i64 = 15_000;

    pub fn cloud_enabled() -> bool {
        cfg!(all(debug_assertions, target_vendor = "apple"))
            && option_env!("MISE_CLOUD_DEVICE_TEST") == Some("1")
    }

    pub(crate) fn is_cloud_channel_enabled(&self) -> bool {
        #[cfg(test)]
        if let Ok(tracker) = self.sync_tracker.lock()
            && let Some(override_val) = tracker.cloud_enabled_override
        {
            return override_val;
        }
        Self::cloud_enabled()
    }

    pub fn pending_cloud_changes(&self) -> Option<usize> {
        let kernel = self.kernel.lock().ok()?;
        kernel.app().store().sync_outbox_count().ok()
    }

    pub fn last_cloud_sync_ms(&self) -> Option<i64> {
        self.sync_timestamp_ms(CLOUD_TIME)
    }

    pub fn last_cloud_sync(&self) -> Option<String> {
        self.last_cloud_sync_ms().and_then(format_local_timestamp)
    }

    pub fn last_qr_transfer_ms(&self) -> Option<i64> {
        self.sync_timestamp_ms(LAST_QR)
    }

    pub fn last_qr_transfer(&self) -> Option<String> {
        self.last_qr_transfer_ms().and_then(format_local_timestamp)
    }

    /// Returns per-channel status for same-account CloudKit sync.
    pub fn cloud_sync_status(&self) -> SyncChannelStatus {
        let enabled = self.is_cloud_channel_enabled();
        let last_success_ms = self.last_cloud_sync_ms();
        let last_success_local = last_success_ms.and_then(format_local_timestamp);
        let pending_changes = self.pending_cloud_changes();
        let (recorded_state, last_error) = self
            .sync_tracker
            .lock()
            .map(|t| (t.cloud_state, t.cloud_error.clone()))
            .unwrap_or_default();
        let state = match recorded_state {
            SyncChannelState::Idle if last_success_ms.is_some() && pending_changes == Some(0) => {
                SyncChannelState::Completed
            }
            other => other,
        };
        SyncChannelStatus {
            enabled,
            state,
            last_success_ms,
            last_success_local,
            pending_changes,
            retryable: state == SyncChannelState::Failed,
            last_error,
        }
    }

    /// Returns per-channel status for LAN QR `DeviceSyncSession`.
    pub fn qr_sync_status(&self) -> SyncChannelStatus {
        let enabled = crate::pairing::enabled();
        let last_success_ms = self.last_qr_transfer_ms();
        let last_success_local = last_success_ms.and_then(format_local_timestamp);
        let (recorded_state, last_error) = self
            .sync_tracker
            .lock()
            .map(|t| (t.qr_state, t.qr_error.clone()))
            .unwrap_or_default();
        let state = match recorded_state {
            SyncChannelState::Idle if last_success_ms.is_some() => SyncChannelState::Completed,
            other => other,
        };
        SyncChannelStatus {
            enabled,
            state,
            last_success_ms,
            last_success_local,
            pending_changes: None,
            retryable: state == SyncChannelState::Failed,
            last_error,
        }
    }

    /// Returns combined observability state for both CloudKit and LAN QR sync channels.
    pub fn sync_observability(&self) -> SyncObservability {
        SyncObservability {
            cloud: self.cloud_sync_status(),
            qr: self.qr_sync_status(),
        }
    }

    /// Records an updated CloudKit channel state (e.g. from native host callbacks or bridge commits).
    pub fn record_cloud_sync_state(&self, state: SyncChannelState, error: Option<String>) {
        if let Ok(mut tracker) = self.sync_tracker.lock() {
            tracker.cloud_state = state;
            tracker.cloud_error = error;
            if state != SyncChannelState::Waiting {
                tracker.cloud_pending_seq = None;
            }
        }
    }

    /// Records an updated LAN QR channel state (e.g. `Waiting`, `Completed`, `Cancelled`, `Failed`).
    pub fn record_qr_sync_state(&self, state: SyncChannelState, error: Option<String>) {
        if let Ok(mut tracker) = self.sync_tracker.lock() {
            tracker.qr_state = state;
            tracker.qr_error = error;
        }
    }

    /// Updates LAN QR observability from a native `"paired"` host event (`ok` / `cancelled` / `error`).
    pub fn finish_qr_sync(&self, event: &Value) -> bool {
        if event["cancelled"] == true {
            self.record_qr_sync_state(SyncChannelState::Cancelled, None);
            return false;
        }
        if event["ok"] == true {
            self.record_qr_sync_state(SyncChannelState::Completed, None);
            return true;
        }
        let reason = event["error"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("QR sync failed")
            .to_string();
        self.record_qr_sync_state(SyncChannelState::Failed, Some(reason));
        false
    }

    /// Requests an immediate user-initiated CloudKit sync (or retry). No-ops when disabled.
    pub fn request_cloud_sync(&self) -> Option<i64> {
        let now_ms = chrono::Utc::now().timestamp_millis();
        self.request_cloud_sync_inner(now_ms, None)
    }

    /// Requests a throttled CloudKit sync suitable for app launch, foreground resume, and local writes.
    ///
    /// No-ops cleanly when CloudKit is disabled, a sync is already waiting, or `min_interval_ms`
    /// has not elapsed since the previous request.
    pub fn request_cloud_sync_if_due(&self, min_interval_ms: i64) -> Option<i64> {
        let now_ms = chrono::Utc::now().timestamp_millis();
        self.request_cloud_sync_inner(now_ms, Some(min_interval_ms.max(0)))
    }

    pub(crate) fn request_cloud_sync_inner(
        &self,
        now_ms: i64,
        throttle_ms: Option<i64>,
    ) -> Option<i64> {
        if !self.is_cloud_channel_enabled() {
            return None;
        }
        if let Ok(tracker) = self.sync_tracker.lock() {
            if tracker.cloud_pending_seq.is_some() {
                return None;
            }
            if let Some(min_gap) = throttle_ms
                && let Some(prev) = tracker.last_cloud_request_ms
                && now_ms.saturating_sub(prev) < min_gap
            {
                return None;
            }
        }

        let mut batch = match op_sync_peek_outbox(self) {
            Ok(b) => b,
            Err(err) => {
                self.record_cloud_sync_state(SyncChannelState::Failed, Some(err));
                return None;
            }
        };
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

        let accepted = self
            .capabilities
            .lock()
            .ok()?
            .request_cloud_sync(&batch.to_string());
        if let Ok(mut tracker) = self.sync_tracker.lock() {
            tracker.last_cloud_request_ms = Some(now_ms);
            if accepted {
                tracker.cloud_state = SyncChannelState::Waiting;
                tracker.cloud_error = None;
                tracker.cloud_pending_seq = Some(seq);
            } else {
                tracker.cloud_state = SyncChannelState::Failed;
                tracker.cloud_error = Some("Cloud sync host unavailable".into());
                tracker.cloud_pending_seq = None;
            }
        }
        accepted.then_some(seq)
    }

    pub fn finish_cloud_sync(&self, seq: i64, event: &Value) -> bool {
        if !self.is_cloud_channel_enabled() {
            return false;
        }
        if event["cancelled"] == true {
            self.record_cloud_sync_state(SyncChannelState::Cancelled, None);
            return false;
        }
        if event["ok"] != true || event["maxSeq"] != seq {
            let reason = event["error"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Cloud sync failed")
                .to_string();
            self.record_cloud_sync_state(SyncChannelState::Failed, Some(reason));
            return false;
        }
        match dispatch_sync(
            self,
            "mise.commit_cloud",
            &json!({"ops":event["ops"],"account":event["account"],"maxSeq":seq}),
        ) {
            Ok(_) => {
                self.record_cloud_sync_state(SyncChannelState::Completed, None);
                true
            }
            Err(err) => {
                self.record_cloud_sync_state(SyncChannelState::Failed, Some(err));
                false
            }
        }
    }

    fn sync_timestamp_ms(&self, key: &str) -> Option<i64> {
        let kernel = self.kernel.lock().ok()?;
        kernel.app().store().get_app_meta(key).ok()??.parse().ok()
    }
}

fn format_local_timestamp(ms: i64) -> Option<String> {
    Some(
        chrono::DateTime::from_timestamp_millis(ms)?
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M:%S")
            .to_string(),
    )
}
