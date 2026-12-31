//! SQLite persistence helpers for `sync_field_state`, `sync_outbox`, and `sync_meta`.

use mise_core::{HlcTimestamp, MiseError, RecipeId, RecipeOrigin, SyncEntityKind, SyncFieldOp};
use rusqlite::{OptionalExtension, params};

use crate::{MiseStore, storage_err};

impl MiseStore {
    pub fn ensure_synced_recipe(
        &self,
        id: RecipeId,
        clock: &mut mise_core::HlcClock,
        now: i64,
    ) -> Result<(), MiseError> {
        if self
            .get_field_hlc(SyncEntityKind::Recipe, &id.to_string(), "title")?
            .is_none()
        {
            let recipe = self
                .get_recipe(id)?
                .ok_or_else(|| storage_err("Missing recipe"))?;
            self.record_recipe_snapshot(&recipe, clock, now)?;
        }
        Ok(())
    }

    /// Older databases kept the current list's dates only in app_meta.
    pub fn backfill_shopping_range(&self, node_id: &str) -> Result<(), MiseError> {
        if let Some(raw) = self.get_app_meta("shopping_range")?
            && self
                .get_field_hlc(SyncEntityKind::ShoppingRange, "current", "dates")?
                .is_none()
        {
            let [start, end]: [Option<String>; 2] =
                serde_json::from_str(&raw).map_err(storage_err)?;
            // Legacy dates have no timestamp. An explicit selection on any device wins.
            let mut baseline = mise_core::HlcClock::new(node_id);
            self.atomic(|| {
                self.record_shopping_range(start.as_deref(), end.as_deref(), &mut baseline, 0)
            })?;
        }
        Ok(())
    }

    pub fn data_version(&self) -> Result<i64, MiseError> {
        self.conn()
            .query_row("PRAGMA data_version", [], |row| row.get(0))
            .map_err(storage_err)
    }

    pub fn restore_clock(&self, wall_ms: i64) -> Result<mise_core::HlcClock, MiseError> {
        let id = if let Some(id) = self.get_app_meta("device_node")? {
            id
        } else {
            let id = uuid::Uuid::new_v4().to_string();
            self.set_app_meta("device_node", &id)?;
            id
        };
        let mut clock = mise_core::HlcClock::new(id);
        let latest = self
            .conn()
            .query_row(
                "SELECT hlc_physical,hlc_logical,hlc_node_id FROM sync_field_state
             ORDER BY hlc_physical DESC,hlc_logical DESC LIMIT 1",
                [],
                |row| {
                    Ok(HlcTimestamp::new(
                        row.get(0)?,
                        row.get(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(storage_err)?;
        if let Some(latest) = latest {
            clock.observe(&latest, wall_ms);
        }
        Ok(clock)
    }

    pub(super) fn apply_and_enqueue_local(&self, op: &SyncFieldOp) -> Result<(), MiseError> {
        if !self.apply_op_lww(op)? {
            return Err(MiseError::Conflict(
                "Concurrent update, refresh and retry".into(),
            ));
        }
        self.conn()
            .execute(
                "INSERT INTO sync_outbox (
                    entity_kind, entity_id, parent_id, field, value_json,
                    hlc_physical, hlc_logical, hlc_node_id
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    op.entity_kind.as_str(),
                    op.entity_id,
                    op.parent_id,
                    op.field,
                    op.value_json,
                    op.hlc.physical_ms,
                    op.hlc.logical,
                    op.hlc.node_id,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub(super) fn ensure_recipe_shell(
        &self,
        recipe_id: RecipeId,
        ts_ms: i64,
    ) -> Result<(), MiseError> {
        let origin_json = serde_json::to_string(&RecipeOrigin::Original).map_err(storage_err)?;
        self.conn()
            .execute(
                "INSERT OR IGNORE INTO recipes (
                    id, title, subtitle, base_servings, cover_media_id,
                    visibility, origin_json, created_at_ms, updated_at_ms
                 ) VALUES (?1, 'Untitled', NULL, 1.0, NULL, 'private', ?2, ?3, ?3)",
                params![recipe_id.to_string(), origin_json, ts_ms],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub(super) fn get_field_hlc(
        &self,
        kind: SyncEntityKind,
        entity_id: &str,
        field: &str,
    ) -> Result<Option<HlcTimestamp>, MiseError> {
        self.conn()
            .query_row(
                "SELECT hlc_physical, hlc_logical, hlc_node_id
                 FROM sync_field_state
                 WHERE entity_kind = ?1 AND entity_id = ?2 AND field = ?3",
                params![kind.as_str(), entity_id, field],
                |row| {
                    Ok(HlcTimestamp::new(
                        row.get::<_, i64>(0)?,
                        row.get::<_, u32>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(storage_err)
    }

    pub(super) fn store_field_state(&self, op: &SyncFieldOp) -> Result<(), MiseError> {
        self.conn()
            .execute(
                "INSERT INTO sync_field_state (
                    entity_kind, entity_id, parent_id, field, value_json,
                    hlc_physical, hlc_logical, hlc_node_id
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(entity_kind, entity_id, field) DO UPDATE SET
                    parent_id = excluded.parent_id,
                    value_json = excluded.value_json,
                    hlc_physical = excluded.hlc_physical,
                    hlc_logical = excluded.hlc_logical,
                    hlc_node_id = excluded.hlc_node_id",
                params![
                    op.entity_kind.as_str(),
                    op.entity_id,
                    op.parent_id,
                    op.field,
                    op.value_json,
                    op.hlc.physical_ms,
                    op.hlc.logical,
                    op.hlc.node_id,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub(super) fn peek_outbox(&self) -> Result<Vec<(i64, SyncFieldOp)>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT seq, entity_kind, entity_id, parent_id, field, value_json,
                        hlc_physical, hlc_logical, hlc_node_id
                 FROM sync_outbox ORDER BY seq ASC",
            )
            .map_err(storage_err)?;
        let rows: Vec<_> = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, u32>(7)?,
                    row.get::<_, String>(8)?,
                ))
            })
            .map_err(storage_err)?
            .collect::<Result<_, _>>()
            .map_err(storage_err)?;

        rows.into_iter()
            .map(|(seq, k, eid, pid, field, val, phys, log, node)| {
                Ok((
                    seq,
                    SyncFieldOp {
                        entity_kind: SyncEntityKind::parse(&k)?,
                        entity_id: eid,
                        parent_id: pid,
                        field,
                        value_json: val,
                        hlc: HlcTimestamp::new(phys, log, node),
                    },
                ))
            })
            .collect()
    }

    pub(super) fn ack_outbox_up_to(&self, max_seq: i64) -> Result<(), MiseError> {
        self.conn()
            .execute("DELETE FROM sync_outbox WHERE seq <= ?1", params![max_seq])
            .map_err(storage_err)?;
        Ok(())
    }

    pub(super) fn get_sync_cursor(&self) -> Result<u64, MiseError> {
        let val: Option<String> = self
            .conn()
            .query_row(
                "SELECT value FROM sync_meta WHERE key = 'cursor'",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_err)?;
        Ok(val.and_then(|s| s.parse().ok()).unwrap_or(0))
    }

    pub(super) fn set_sync_cursor(&self, cursor: u64) -> Result<(), MiseError> {
        self.conn()
            .execute(
                "INSERT INTO sync_meta (key, value) VALUES ('cursor', ?1)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![cursor.to_string()],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub fn sync_outbox_count(&self) -> Result<usize, MiseError> {
        self.conn()
            .query_row("SELECT COUNT(*) FROM sync_outbox", [], |row| row.get(0))
            .map_err(storage_err)
    }

    /// Peeks pending local outbox deltas (`(seq, SyncFieldOp)`) for external async transports
    /// (e.g. Swift `CloudKitSyncTransport`) without clearing them until acknowledged.
    pub fn peek_sync_outbox(&self) -> Result<Vec<(i64, SyncFieldOp)>, MiseError> {
        self.peek_outbox()
    }

    /// Acknowledges and deletes outbox deltas up through `max_seq` after confirmed remote push.
    pub fn ack_sync_outbox_up_to(&self, max_seq: i64) -> Result<(), MiseError> {
        self.ack_outbox_up_to(max_seq)
    }

    /// Applies one remote delta via deterministic field-level HLC-LWW merge (ADR-0004).
    pub fn apply_remote_sync_op(&self, op: &SyncFieldOp) -> Result<bool, MiseError> {
        self.apply_op_lww(op)
    }
}
