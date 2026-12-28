//! Encrypted LAN QR `DeviceSyncSession` host & client sharing HLC-LWW + content-addressed
//! `MediaStore` deduplication (ADR-0009).

mod crypto;
#[cfg(test)]
mod tests;

use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use mise_core::{
    DEFAULT_QR_TTL_MS, DeviceSyncPhase, DeviceSyncReport, HlcClock, HlcTimestamp, MediaAsset,
    MediaId, MiseError, QrSyncPayload, SyncEntityKind, SyncFieldOp,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{MediaStore, MiseStore, storage_err};
use crypto::{read_sealed_frame, write_sealed_frame};

#[derive(Debug, Serialize, Deserialize)]
struct SyncSnapshotEnvelope {
    device_name: String,
    ops: Vec<SyncFieldOp>,
    media_assets: Vec<(MediaAsset, Vec<u8>)>,
}

/// Active LAN QR sync host awaiting a single encrypted peer connection.
pub struct LanQrSyncHost {
    listener: TcpListener,
    payload: QrSyncPayload,
    key: [u8; 32],
}

impl LanQrSyncHost {
    /// Binds a local/LAN TCP listener and generates a short-lived encrypted `QrSyncPayload`.
    pub fn bind(
        bind_addr: &str,
        device_name: impl Into<String>,
        now_ms: i64,
    ) -> Result<Self, MiseError> {
        let listener = TcpListener::bind(bind_addr).map_err(|e| {
            MiseError::Storage(format!(
                "failed to start LAN QR sync host on `{bind_addr}`: {e}"
            ))
        })?;
        let local_addr = listener.local_addr().map_err(storage_err)?.to_string();
        let session_id = uuid::Uuid::now_v7().to_string();
        let key = derive_ephemeral_key(&session_id, &local_addr, now_ms);
        let payload = QrSyncPayload::new(
            session_id,
            local_addr,
            key,
            device_name,
            now_ms,
            DEFAULT_QR_TTL_MS,
        );
        Ok(Self {
            listener,
            payload,
            key,
        })
    }

    pub fn payload(&self) -> &QrSyncPayload {
        &self.payload
    }

    /// Accepts one scanning peer, performs bidirectional encrypted history + media sync, and
    /// merges incoming deltas into `store` using field-level HLC-LWW.
    pub fn accept_and_sync_once(
        &self,
        store: &MiseStore,
        media: &MediaStore,
        clock: &mut HlcClock,
        now_ms: i64,
    ) -> Result<DeviceSyncReport, MiseError> {
        if now_ms > self.payload.expires_at_ms {
            return Err(MiseError::PermissionDenied(
                "QR sync host session expired".into(),
            ));
        }
        let (mut stream, _) = self
            .listener
            .accept()
            .map_err(|e| MiseError::Storage(format!("LAN sync accept failed: {e}")))?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(15)));

        let outgoing = build_envelope(&self.payload.device_name, store, media)?;
        let sent_ops = outgoing.ops.len();
        let out_bytes = serde_json::to_vec(&outgoing).map_err(storage_err)?;
        write_sealed_frame(&mut stream, &self.key, 1, &out_bytes)?;

        let in_bytes = read_sealed_frame(&mut stream, &self.key, 2)?;
        let incoming: SyncSnapshotEnvelope =
            serde_json::from_slice(&in_bytes).map_err(storage_err)?;
        let (applied_ops, transferred_media) =
            apply_envelope(store, media, clock, now_ms, &incoming)?;

        Ok(DeviceSyncReport {
            session_id: self.payload.session_id.clone(),
            peer_device_name: incoming.device_name,
            phase: DeviceSyncPhase::Completed,
            sent_ops,
            received_ops: incoming.ops.len(),
            applied_ops,
            transferred_media,
            fallback_hint: None,
        })
    }
}

/// Scans a `QrSyncPayload` URI, connects to the host over LAN, and syncs full history + media.
pub fn join_lan_qr_sync_session(
    qr_uri: &str,
    local_device_name: &str,
    store: &MiseStore,
    media: &MediaStore,
    clock: &mut HlcClock,
    now_ms: i64,
) -> Result<DeviceSyncReport, MiseError> {
    let payload = QrSyncPayload::decode_and_verify(qr_uri, now_ms)?;
    let key = payload.decode_key_bytes()?;
    let mut stream = TcpStream::connect(&payload.host_addr).map_err(|e| {
        MiseError::Storage(format!(
            "无法直连局域网主机 `{}`（{e}）。请确认两台设备在同一 Wi-Fi，或改用 `.mise` 菜谱包 AirDrop/文件互传。",
            payload.host_addr
        ))
    })?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(15)));

    let in_bytes = read_sealed_frame(&mut stream, &key, 1)?;
    let incoming: SyncSnapshotEnvelope = serde_json::from_slice(&in_bytes).map_err(storage_err)?;

    let outgoing = build_envelope(local_device_name, store, media)?;
    let sent_ops = outgoing.ops.len();
    let out_bytes = serde_json::to_vec(&outgoing).map_err(storage_err)?;
    write_sealed_frame(&mut stream, &key, 2, &out_bytes)?;

    let (applied_ops, transferred_media) = apply_envelope(store, media, clock, now_ms, &incoming)?;

    Ok(DeviceSyncReport {
        session_id: payload.session_id,
        peer_device_name: incoming.device_name,
        phase: DeviceSyncPhase::Completed,
        sent_ops,
        received_ops: incoming.ops.len(),
        applied_ops,
        transferred_media,
        fallback_hint: None,
    })
}

fn build_envelope(
    device_name: &str,
    store: &MiseStore,
    media: &MediaStore,
) -> Result<SyncSnapshotEnvelope, MiseError> {
    let ops = export_all_sync_field_ops(store)?;
    let assets = store.list_media_assets()?;
    let mut media_assets = Vec::new();
    for asset in assets {
        if let Some(bytes) = media.read_blob(&asset.id)? {
            media_assets.push((asset, bytes));
        }
    }
    Ok(SyncSnapshotEnvelope {
        device_name: device_name.to_string(),
        ops,
        media_assets,
    })
}

fn apply_envelope(
    store: &MiseStore,
    media: &MediaStore,
    clock: &mut HlcClock,
    now_ms: i64,
    incoming: &SyncSnapshotEnvelope,
) -> Result<(usize, usize), MiseError> {
    let mut transferred_media = 0usize;
    for (asset, bytes) in &incoming.media_assets {
        if media.read_blob(&asset.id)?.is_none() {
            media.put_verified_blob(store, asset, bytes)?;
            transferred_media += 1;
        }
    }
    let mut applied_ops = 0usize;
    for op in &incoming.ops {
        clock.observe(&op.hlc, now_ms);
        if store.apply_op_lww(op)? {
            applied_ops += 1;
        }
    }
    Ok((applied_ops, transferred_media))
}

fn export_all_sync_field_ops(store: &MiseStore) -> Result<Vec<SyncFieldOp>, MiseError> {
    let mut stmt = store
        .conn()
        .prepare(
            "SELECT entity_kind, entity_id, parent_id, field, value_json,
                    hlc_physical, hlc_logical, hlc_node_id
             FROM sync_field_state
             ORDER BY hlc_physical ASC, hlc_logical ASC, hlc_node_id ASC",
        )
        .map_err(storage_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, u32>(6)?,
                r.get::<_, String>(7)?,
            ))
        })
        .map_err(storage_err)?;
    let mut ops = Vec::new();
    for row in rows {
        let (kind_str, entity_id, parent_id, field, value_json, phys, logi, node) =
            row.map_err(storage_err)?;
        ops.push(SyncFieldOp {
            entity_kind: SyncEntityKind::parse(&kind_str)?,
            entity_id,
            parent_id,
            field,
            value_json,
            hlc: HlcTimestamp {
                physical_ms: phys,
                logical: logi,
                node_id: node,
            },
        });
    }
    Ok(ops)
}

fn derive_ephemeral_key(session_id: &str, addr: &str, now_ms: i64) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"mise-qr-ephemeral-key-v1");
    h.update(session_id.as_bytes());
    h.update(addr.as_bytes());
    h.update(now_ms.to_be_bytes());
    h.update(uuid::Uuid::new_v4().as_bytes());
    let digest = h.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

#[allow(dead_code)]
fn _assert_media_id_in_scope(_id: &MediaId) {}
