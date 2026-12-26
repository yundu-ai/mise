//! Local-first SQLite persistence layer for Mise.

mod bundle;
mod collections;
mod cook_logs;
mod media;
mod recipes;
mod schema;
mod sync;
#[cfg(test)]
mod tests;

use std::path::Path;

use mise_core::MiseError;
use rusqlite::Connection;

pub use bundle::{
    BundleImportReport, export_mise_bundle, export_recipe_markdown, import_mise_bundle,
    import_recipe_markdown,
};
pub use media::{MediaGcReport, MediaStore, compute_media_id};
pub use recipes::RecipeQuery;
pub use sync::SyncReport;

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
