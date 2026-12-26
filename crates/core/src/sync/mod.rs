//! Hybrid Logical Clock (HLC), field-level LWW delta ops, and platform-agnostic `SyncTransport`.

mod hlc;
mod transport;

pub use hlc::{HlcClock, HlcTimestamp};
pub use transport::{InMemorySyncTransport, SyncBatch, SyncEntityKind, SyncFieldOp, SyncTransport};
