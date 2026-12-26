//! Field-level HLC-LWW incremental sync engine and lazy media fetch hooks (ADR-0001, ADR-0004).

mod apply;
mod record;
mod state;
#[cfg(test)]
mod tests;

pub use record::SyncReport;
