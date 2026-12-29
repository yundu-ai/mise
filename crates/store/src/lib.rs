//! Local-first SQLite persistence layer for Mise.

mod bundle;
mod collections;
mod cook_logs;
mod inbox;
mod meal_plan;
mod media;
mod profile;
#[cfg(test)]
mod profile_tests;
mod projection;
mod recipes;
mod schema;
mod shopping;
mod starter_pack;
mod sync;
#[cfg(test)]
mod tests;

use std::path::Path;

use mise_core::MiseError;
use rusqlite::Connection;

pub use bundle::{
    BundleArchiveValidation, BundleImportReport, export_mise_bundle, export_mise_bundle_with_meta,
    export_recipe_markdown, import_mise_bundle, import_recipe_markdown, pack_manifest_to_zip,
    read_zip, validate_mise_bundle_bytes, write_zip,
};
pub use media::{MediaGcReport, MediaStore, compute_media_id};
pub use recipes::RecipeQuery;
pub use starter_pack::{
    META_STARTER_PACK_SEEDED, STARTER_PACK_SOURCE_LABEL, StarterPackSeedReport,
    build_starter_pack_bundle_bytes, build_starter_pack_bundle_bytes_for,
    parse_starter_pack_locale, reload_starter_pack, reload_starter_pack_for,
    seed_starter_pack_if_needed, seed_starter_pack_if_needed_for,
};
pub use sync::{LanQrSyncHost, SyncReport, join_lan_qr_sync_session};

/// Local SQLite single source of truth for Mise.
pub struct MiseStore {
    conn: Connection,
}

impl MiseStore {
    /// Opens or creates a persistent SQLite database at `path` with WAL enabled.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, MiseError> {
        let conn = Connection::open(path).map_err(storage_err)?;
        let store = Self { conn };
        store.configure_and_migrate()?;
        Ok(store)
    }

    /// Opens an ephemeral in-memory SQLite database for deterministic headless tests.
    pub fn open_in_memory() -> Result<Self, MiseError> {
        let conn = Connection::open_in_memory().map_err(storage_err)?;
        let store = Self { conn };
        store.configure_and_migrate()?;
        Ok(store)
    }

    /// Commit a domain change and its dependent projections together, including sync outbox rows.
    pub fn atomic<T>(&self, write: impl FnOnce() -> Result<T, MiseError>) -> Result<T, MiseError> {
        let transaction = self.conn.unchecked_transaction().map_err(storage_err)?;
        let value = write()?;
        transaction.commit().map_err(storage_err)?;
        Ok(value)
    }

    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }

    fn configure_and_migrate(&self) -> Result<(), MiseError> {
        self.conn
            .execute_batch(
                "PRAGMA foreign_keys = ON;
                 PRAGMA journal_mode = WAL;
                 PRAGMA synchronous = NORMAL;",
            )
            .map_err(storage_err)?;
        schema::apply_migrations(&self.conn)?;
        Ok(())
    }
}

pub(crate) fn storage_err(err: impl std::fmt::Display) -> MiseError {
    MiseError::Storage(err.to_string())
}
