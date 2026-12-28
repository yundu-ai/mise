//! Field-level HLC-LWW incremental sync engine and lazy media fetch hooks (ADR-0001, ADR-0004).

mod apply;
pub mod lan_qr;
mod record;
mod state;
#[cfg(test)]
mod tests;

pub use lan_qr::{LanQrSyncHost, join_lan_qr_sync_session};
pub use record::SyncReport;
