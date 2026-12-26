//! Metadata record for a content-addressed `MediaAsset` stored outside SQLite.

use serde::{Deserialize, Serialize};

use crate::MediaId;

/// Maximum allowed long edge (in pixels) when normalizing ingested images (ADR-0005).
pub const MAX_MEDIA_LONG_EDGE: u32 = 2048;

/// Immutable metadata stored in SQLite; binary bytes live on disk keyed by `id` (SHA-256).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaAsset {
    pub id: MediaId,
    pub width: u32,
    pub height: u32,
    pub mime_type: String,
    pub byte_len: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder_hex: Option<String>,
    pub created_at_ms: i64,
}
