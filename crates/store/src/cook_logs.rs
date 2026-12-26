//! Append-only `CookLog` persistence attached to a `Recipe`.

use mise_core::{CookLog, CookLogId, MediaId, MiseError, RecipeId};
use rusqlite::params;

use crate::{MiseStore, storage_err};

impl MiseStore {
    /// Inserts or replaces a `CookLog` without touching the parent `Recipe`.
    pub fn upsert_cook_log(&self, log: &CookLog) -> Result<(), MiseError> {
        let media_json = serde_json::to_string(&log.media_ids).map_err(storage_err)?;
        self.conn()
            .execute(
                "INSERT INTO cook_logs (id, recipe_id, cooked_at_ms, rating, notes, media_ids_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                    cooked_at_ms = excluded.cooked_at_ms,
                    rating = excluded.rating,
                    notes = excluded.notes,
                    media_ids_json = excluded.media_ids_json",
                params![
                    log.id.to_string(),
                    log.recipe_id.to_string(),
                    log.cooked_at_ms,
                    log.rating,
                    log.notes,
                    media_json,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    /// Lists all `CookLog` entries for `recipe_id` in reverse chronological order.
    pub fn list_cook_logs(&self, recipe_id: RecipeId) -> Result<Vec<CookLog>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, recipe_id, cooked_at_ms, rating, notes, media_ids_json
                 FROM cook_logs
                 WHERE recipe_id = ?1
                 ORDER BY cooked_at_ms DESC, id DESC",
            )
            .map_err(storage_err)?;
        let rows: Vec<_> = stmt
            .query_map(params![recipe_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, Option<u8>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })
            .map_err(storage_err)?
            .collect::<Result<_, _>>()
            .map_err(storage_err)?;

        rows.into_iter()
            .map(
                |(raw_id, raw_recipe, cooked_at_ms, rating, notes, media_json)| {
                    let id = CookLogId::parse(&raw_id).map_err(storage_err)?;
                    let recipe_id = RecipeId::parse(&raw_recipe).map_err(storage_err)?;
                    let media_ids: Vec<MediaId> =
                        serde_json::from_str(&media_json).map_err(storage_err)?;
                    Ok(CookLog {
                        id,
                        recipe_id,
                        cooked_at_ms,
                        rating,
                        notes,
                        media_ids,
                    })
                },
            )
            .collect()
    }

    pub fn delete_cook_log(&self, id: CookLogId) -> Result<bool, MiseError> {
        let rows = self
            .conn()
            .execute(
                "DELETE FROM cook_logs WHERE id = ?1",
                params![id.to_string()],
            )
            .map_err(storage_err)?;
        Ok(rows > 0)
    }
}
