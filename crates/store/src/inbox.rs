//! SQLite persistence for `RecipeInboxItem` capture records.

use mise_core::{InboxSourceKind, InboxStatus, MiseError, RecipeInboxItem, RecipeInboxItemId};
use rusqlite::{OptionalExtension, params};

use crate::{MiseStore, storage_err};

impl MiseStore {
    pub fn upsert_inbox_item(&self, item: &RecipeInboxItem) -> Result<(), MiseError> {
        let status_json = serde_json::to_string(&item.status).map_err(storage_err)?;
        self.conn()
            .execute(
                "INSERT INTO recipe_inbox_items (
                    id, source_kind, raw_payload, source_url, status_json, created_at_ms, updated_at_ms
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET
                    source_kind = excluded.source_kind,
                    raw_payload = excluded.raw_payload,
                    source_url = excluded.source_url,
                    status_json = excluded.status_json,
                    updated_at_ms = excluded.updated_at_ms",
                params![
                    item.id.to_string(),
                    item.source_kind.as_str(),
                    item.raw_payload,
                    item.source_url,
                    status_json,
                    item.created_at_ms,
                    item.updated_at_ms,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub fn get_inbox_item(
        &self,
        id: RecipeInboxItemId,
    ) -> Result<Option<RecipeInboxItem>, MiseError> {
        let row = self
            .conn()
            .query_row(
                "SELECT id, source_kind, raw_payload, source_url, status_json, created_at_ms, updated_at_ms
                 FROM recipe_inbox_items WHERE id = ?1",
                params![id.to_string()],
                decode_inbox_row,
            )
            .optional()
            .map_err(storage_err)?;
        row.transpose()
    }

    pub fn list_inbox_items(&self) -> Result<Vec<RecipeInboxItem>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, source_kind, raw_payload, source_url, status_json, created_at_ms, updated_at_ms
                 FROM recipe_inbox_items ORDER BY updated_at_ms DESC",
            )
            .map_err(storage_err)?;
        let rows = stmt.query_map([], decode_inbox_row).map_err(storage_err)?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(storage_err)??);
        }
        Ok(out)
    }
}

fn decode_inbox_row(
    row: &rusqlite::Row<'_>,
) -> rusqlite::Result<Result<RecipeInboxItem, MiseError>> {
    let id_str: String = row.get(0)?;
    let kind_str: String = row.get(1)?;
    let raw_payload: String = row.get(2)?;
    let source_url: Option<String> = row.get(3)?;
    let status_json: String = row.get(4)?;
    let created_at_ms: i64 = row.get(5)?;
    let updated_at_ms: i64 = row.get(6)?;
    Ok((|| {
        let id = RecipeInboxItemId::parse(&id_str).map_err(storage_err)?;
        let source_kind = InboxSourceKind::parse(&kind_str)?;
        let status: InboxStatus = serde_json::from_str(&status_json).map_err(storage_err)?;
        Ok(RecipeInboxItem {
            id,
            source_kind,
            raw_payload,
            source_url,
            status,
            created_at_ms,
            updated_at_ms,
        })
    })())
}
