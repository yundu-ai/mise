//! Deterministic Hybrid Logical Clock (ADR-0004).

use serde::{Deserialize, Serialize};

/// Totally-ordered Hybrid Logical Clock timestamp for field-level Last-Write-Wins merging.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct HlcTimestamp {
    pub physical_ms: i64,
    pub logical: u32,
    pub node_id: String,
}

impl HlcTimestamp {
    pub fn new(physical_ms: i64, logical: u32, node_id: impl Into<String>) -> Self {
        Self {
            physical_ms,
            logical,
            node_id: node_id.into(),
        }
    }
}

/// Stateful per-device HLC generator.
#[derive(Debug, Clone)]
pub struct HlcClock {
    node_id: String,
    last_physical_ms: i64,
    logical: u32,
}

impl HlcClock {
    pub fn new(node_id: impl Into<String>) -> Self {
        Self {
            node_id: node_id.into(),
            last_physical_ms: 0,
            logical: 0,
        }
    }

    pub fn node_id(&self) -> &str {
        &self.node_id
    }

    /// Generates a strictly monotonic timestamp for a local mutation.
    pub fn tick(&mut self, wall_ms: i64) -> HlcTimestamp {
        if wall_ms > self.last_physical_ms {
            self.last_physical_ms = wall_ms;
            self.logical = 0;
        } else {
            self.logical = self.logical.saturating_add(1);
        }
        HlcTimestamp::new(self.last_physical_ms, self.logical, self.node_id.clone())
    }

    /// Advances the local clock upon receiving a remote timestamp so subsequent local writes
    /// strictly dominate observed remote state.
    pub fn observe(&mut self, remote: &HlcTimestamp, wall_ms: i64) {
        let max_phys = wall_ms.max(self.last_physical_ms).max(remote.physical_ms);
        if max_phys == self.last_physical_ms && max_phys == remote.physical_ms {
            self.logical = self.logical.max(remote.logical).saturating_add(1);
        } else if max_phys == self.last_physical_ms {
            self.logical = self.logical.saturating_add(1);
        } else if max_phys == remote.physical_ms {
            self.logical = remote.logical.saturating_add(1);
        } else {
            self.logical = 0;
        }
        self.last_physical_ms = max_phys;
    }
}
