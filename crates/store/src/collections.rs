//! Collection persistence and recipe-collection membership helpers.

use mise_core::{Collection, CollectionId, MiseError, RecipeId};
use rusqlite::{OptionalExtension, params};

use crate::{MiseStore, storage_err};

impl MiseStore {
    pub fn upsert_collection(&self, collection: &Collection) -> Result<(), MiseError> {
        self.conn()
            .execute(
                "INSERT INTO collections (id, name, created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET
                    name = excluded.name,
                    updated_at_ms = excluded.updated_at_ms",
                params![
                    collection.id.to_string(),
                    collection.name,
                    collection.created_at_ms,
                    collection.updated_at_ms,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub fn get_collection(&self, id: CollectionId) -> Result<Option<Collection>, MiseError> {
        let row = self
            .conn()
            .query_row(
                "SELECT id, name, created_at_ms, updated_at_ms FROM collections WHERE id = ?1",
                params![id.to_string()],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, i64>(3)?,
                    ))
                },
            )
            .optional()
            .map_err(storage_err)?;

        match row {
            Some((raw_id, name, created_at_ms, updated_at_ms)) => Ok(Some(Collection {
                id: CollectionId::parse(&raw_id).map_err(storage_err)?,
                name,
                created_at_ms,
                updated_at_ms,
            })),
            None => Ok(None),
        }
    }

    pub fn list_collections(&self) -> Result<Vec<Collection>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, name, created_at_ms, updated_at_ms FROM collections ORDER BY name ASC",
            )
            .map_err(storage_err)?;
        let rows: Vec<(String, String, i64, i64)> = stmt
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .map_err(storage_err)?
            .collect::<Result<_, _>>()
            .map_err(storage_err)?;

        rows.into_iter()
            .map(|(raw_id, name, created_at_ms, updated_at_ms)| {
                Ok(Collection {
                    id: CollectionId::parse(&raw_id).map_err(storage_err)?,
                    name,
                    created_at_ms,
                    updated_at_ms,
                })
            })
            .collect()
    }

    pub fn delete_collection(&self, id: CollectionId) -> Result<bool, MiseError> {
        let rows = self
            .conn()
            .execute(
                "DELETE FROM collections WHERE id = ?1",
                params![id.to_string()],
            )
            .map_err(storage_err)?;
        Ok(rows > 0)
    }

    pub fn assign_recipe_to_collection(
        &self,
        recipe_id: RecipeId,
        collection_id: CollectionId,
    ) -> Result<(), MiseError> {
        self.conn()
            .execute(
                "INSERT OR IGNORE INTO recipe_collections (recipe_id, collection_id) VALUES (?1, ?2)",
                params![recipe_id.to_string(), collection_id.to_string()],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub fn remove_recipe_from_collection(
        &self,
        recipe_id: RecipeId,
        collection_id: CollectionId,
    ) -> Result<(), MiseError> {
        self.conn()
            .execute(
                "DELETE FROM recipe_collections WHERE recipe_id = ?1 AND collection_id = ?2",
                params![recipe_id.to_string(), collection_id.to_string()],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    /// Finds an existing `Collection` matching `name` (trimmed, case-insensitive).
    pub fn find_collection_by_name(&self, name: &str) -> Result<Option<Collection>, MiseError> {
        let needle = name.trim().to_lowercase();
        if needle.is_empty() {
            return Ok(None);
        }
        let all = self.list_collections()?;
        Ok(all
            .into_iter()
            .find(|c| c.name.trim().to_lowercase() == needle))
    }

    /// Returns an existing `Collection` matching `name`, or creates and persists one if absent.
    pub fn ensure_collection_by_name(
        &self,
        name: &str,
        now_ms: i64,
    ) -> Result<Collection, MiseError> {
        if let Some(existing) = self.find_collection_by_name(name)? {
            return Ok(existing);
        }
        let created = Collection::new(name, now_ms)?;
        self.upsert_collection(&created)?;
        Ok(created)
    }
}
