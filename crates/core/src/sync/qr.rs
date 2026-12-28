//! Short-lived QR pairing payload and progress model for `DeviceSyncSession` (ADR-0009).

use serde::{Deserialize, Serialize};

use crate::MiseError;

pub const QR_SYNC_PROTOCOL_VERSION: u8 = 1;
pub const QR_SYNC_URI_PREFIX: &str = "mise-sync://v1/";
pub const DEFAULT_QR_TTL_MS: i64 = 120_000;

/// Pairing payload encoded inside the host's QR code for encrypted LAN history sync.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrSyncPayload {
    pub version: u8,
    pub session_id: String,
    pub host_addr: String,
    /// 64 lowercase hex chars (32-byte ephemeral symmetric session key).
    pub session_key_hex: String,
    pub device_name: String,
    pub expires_at_ms: i64,
}

impl QrSyncPayload {
    pub fn new(
        session_id: impl Into<String>,
        host_addr: impl Into<String>,
        session_key_bytes: [u8; 32],
        device_name: impl Into<String>,
        now_ms: i64,
        ttl_ms: i64,
    ) -> Self {
        let mut session_key_hex = String::with_capacity(64);
        for b in session_key_bytes {
            use std::fmt::Write;
            let _ = write!(&mut session_key_hex, "{b:02x}");
        }
        Self {
            version: QR_SYNC_PROTOCOL_VERSION,
            session_id: session_id.into(),
            host_addr: host_addr.into(),
            session_key_hex,
            device_name: device_name.into(),
            expires_at_ms: now_ms.saturating_add(ttl_ms.max(1_000)),
        }
    }

    pub fn encode_uri(&self) -> Result<String, MiseError> {
        let json = serde_json::to_string(self).map_err(|e| MiseError::Storage(e.to_string()))?;
        Ok(format!("{QR_SYNC_URI_PREFIX}{json}"))
    }

    /// Decodes a scanned QR URI and validates protocol version, key format, and expiry.
    pub fn decode_and_verify(raw: &str, now_ms: i64) -> Result<Self, MiseError> {
        let json = raw
            .trim()
            .strip_prefix(QR_SYNC_URI_PREFIX)
            .ok_or_else(|| MiseError::InvalidInput("unsupported QR sync URI prefix".into()))?;
        let payload: Self = serde_json::from_str(json)
            .map_err(|e| MiseError::InvalidInput(format!("invalid QR sync payload: {e}")))?;
        if payload.version != QR_SYNC_PROTOCOL_VERSION {
            return Err(MiseError::InvalidInput(format!(
                "unsupported QR sync version `{}`",
                payload.version
            )));
        }
        if payload.host_addr.trim().is_empty() {
            return Err(MiseError::InvalidInput("QR sync host_addr is empty".into()));
        }
        let _ = payload.decode_key_bytes()?;
        if now_ms > payload.expires_at_ms {
            return Err(MiseError::PermissionDenied(
                "QR sync session expired; regenerate QR code on host device".into(),
            ));
        }
        Ok(payload)
    }

    pub fn decode_key_bytes(&self) -> Result<[u8; 32], MiseError> {
        let raw = self.session_key_hex.as_bytes();
        if raw.len() != 64 {
            return Err(MiseError::InvalidInput(
                "session_key_hex must be 64 hex chars".into(),
            ));
        }
        let mut out = [0u8; 32];
        for (i, chunk) in raw.chunks_exact(2).enumerate() {
            let hi = hex_nibble(chunk[0])?;
            let lo = hex_nibble(chunk[1])?;
            out[i] = (hi << 4) | lo;
        }
        Ok(out)
    }
}

fn hex_nibble(b: u8) -> Result<u8, MiseError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(MiseError::InvalidInput("invalid hex in session key".into())),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceSyncPhase {
    WaitingForScan,
    Handshaking,
    Transferring,
    Completed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceSyncReport {
    pub session_id: String,
    pub peer_device_name: String,
    pub phase: DeviceSyncPhase,
    pub sent_ops: usize,
    pub received_ops: usize,
    pub applied_ops: usize,
    pub transferred_media: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_hint: Option<String>,
}
