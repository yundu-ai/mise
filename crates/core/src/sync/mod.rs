//! Hybrid Logical Clock (HLC), field-level LWW delta ops, and platform-agnostic `SyncTransport`.

mod hlc;
mod qr;
mod transport;

pub use hlc::{HlcClock, HlcTimestamp};
pub use qr::{
    DEFAULT_QR_TTL_MS, DeviceSyncPhase, DeviceSyncReport, QR_SYNC_PROTOCOL_VERSION,
    QR_SYNC_URI_PREFIX, QrSyncPayload,
};
pub use transport::{InMemorySyncTransport, SyncBatch, SyncEntityKind, SyncFieldOp, SyncTransport};
