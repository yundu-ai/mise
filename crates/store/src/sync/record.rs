//! Local delta emission, transport push/pull orchestration, and lazy media fetch.

use mise_core::{
    CookLog, CookStep, CookStepId, HlcClock, IngredientLine, IngredientLineId, MediaAsset,
    MiseError, Recipe, RecipeId, SyncEntityKind, SyncFieldOp, SyncTransport,
};

use crate::{MediaStore, MiseStore, storage_err};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncReport {
    pub pushed_ops: usize,
    pub pulled_ops: usize,
    pub applied_ops: usize,
    pub next_cursor: u64,
}

impl MiseStore {
    /// Emits an atomic scalar field mutation on a `Recipe` into LWW state & outbox, then applies it.
    pub fn record_recipe_field(
        &self,
        recipe_id: RecipeId,
        field: &str,
        value_json: String,
        clock: &mut HlcClock,
        wall_ms: i64,
    ) -> Result<SyncFieldOp, MiseError> {
        let op = SyncFieldOp {
            entity_kind: SyncEntityKind::Recipe,
            entity_id: recipe_id.to_string(),
            parent_id: None,
            field: field.to_string(),
            value_json,
            hlc: clock.tick(wall_ms),
        };
        self.apply_and_enqueue_local(&op)?;
        Ok(op)
    }

    /// Emits a full `Recipe` snapshot as independent field-level and UUID-keyed item deltas.
    pub fn record_recipe_snapshot(
        &self,
        recipe: &Recipe,
        clock: &mut HlcClock,
        wall_ms: i64,
    ) -> Result<Vec<SyncFieldOp>, MiseError> {
        self.upsert_recipe(recipe)?;
        let mut ops = Vec::new();
        let fields = [
            (
                "title",
                serde_json::to_string(&recipe.title).map_err(storage_err)?,
            ),
            (
                "subtitle",
                serde_json::to_string(&recipe.subtitle).map_err(storage_err)?,
            ),
            (
                "base_servings",
                serde_json::to_string(&recipe.base_servings).map_err(storage_err)?,
            ),
            (
                "cover_media_id",
                serde_json::to_string(&recipe.cover_media_id).map_err(storage_err)?,
            ),
            (
                "visibility",
                serde_json::to_string(&recipe.visibility).map_err(storage_err)?,
            ),
            (
                "origin",
                serde_json::to_string(&recipe.origin).map_err(storage_err)?,
            ),
            (
                "nutrition",
                serde_json::to_string(&recipe.nutrition).map_err(storage_err)?,
            ),
            (
                "prep_duration_secs",
                serde_json::to_string(&recipe.prep_duration_secs).map_err(storage_err)?,
            ),
            (
                "cook_duration_secs",
                serde_json::to_string(&recipe.cook_duration_secs).map_err(storage_err)?,
            ),
            (
                "total_duration_secs",
                serde_json::to_string(&recipe.total_duration_secs).map_err(storage_err)?,
            ),
            (
                "locally_modified",
                serde_json::to_string(&recipe.locally_modified).map_err(storage_err)?,
            ),
            (
                "created_at_ms",
                serde_json::to_string(&recipe.created_at_ms).map_err(storage_err)?,
            ),
        ];
        for (field, val) in fields {
            ops.push(self.record_recipe_field(recipe.id, field, val, clock, wall_ms)?);
        }
        for line in &recipe.ingredients {
            ops.push(self.record_ingredient_upsert(recipe.id, line, clock, wall_ms)?);
        }
        for step in &recipe.steps {
            ops.push(self.record_step_upsert(recipe.id, step, clock, wall_ms)?);
        }
        Ok(ops)
    }

    /// Emits an independent UUID-keyed `IngredientLine` upsert delta.
    pub fn record_ingredient_upsert(
        &self,
        recipe_id: RecipeId,
        line: &IngredientLine,
        clock: &mut HlcClock,
        wall_ms: i64,
    ) -> Result<SyncFieldOp, MiseError> {
        let op = SyncFieldOp {
            entity_kind: SyncEntityKind::IngredientLine,
            entity_id: line.id.to_string(),
            parent_id: Some(recipe_id.to_string()),
            field: "item".to_string(),
            value_json: serde_json::to_string(line).map_err(storage_err)?,
            hlc: clock.tick(wall_ms),
        };
        self.apply_and_enqueue_local(&op)?;
        Ok(op)
    }

    /// Emits a tombstone deletion delta for an `IngredientLine`.
    pub fn record_ingredient_tombstone(
        &self,
        recipe_id: RecipeId,
        line_id: IngredientLineId,
        clock: &mut HlcClock,
        wall_ms: i64,
    ) -> Result<SyncFieldOp, MiseError> {
        let op = SyncFieldOp {
            entity_kind: SyncEntityKind::IngredientLine,
            entity_id: line_id.to_string(),
            parent_id: Some(recipe_id.to_string()),
            field: "deleted".to_string(),
            value_json: "true".to_string(),
            hlc: clock.tick(wall_ms),
        };
        self.apply_and_enqueue_local(&op)?;
        Ok(op)
    }

    /// Emits an independent UUID-keyed `CookStep` upsert delta.
    pub fn record_step_upsert(
        &self,
        recipe_id: RecipeId,
        step: &CookStep,
        clock: &mut HlcClock,
        wall_ms: i64,
    ) -> Result<SyncFieldOp, MiseError> {
        let op = SyncFieldOp {
            entity_kind: SyncEntityKind::CookStep,
            entity_id: step.id.to_string(),
            parent_id: Some(recipe_id.to_string()),
            field: "item".to_string(),
            value_json: serde_json::to_string(step).map_err(storage_err)?,
            hlc: clock.tick(wall_ms),
        };
        self.apply_and_enqueue_local(&op)?;
        Ok(op)
    }

    /// Emits a tombstone deletion delta for a `CookStep`.
    pub fn record_step_tombstone(
        &self,
        recipe_id: RecipeId,
        step_id: CookStepId,
        clock: &mut HlcClock,
        wall_ms: i64,
    ) -> Result<SyncFieldOp, MiseError> {
        let op = SyncFieldOp {
            entity_kind: SyncEntityKind::CookStep,
            entity_id: step_id.to_string(),
            parent_id: Some(recipe_id.to_string()),
            field: "deleted".to_string(),
            value_json: "true".to_string(),
            hlc: clock.tick(wall_ms),
        };
        self.apply_and_enqueue_local(&op)?;
        Ok(op)
    }

    /// Emits an append-only `CookLog` delta (never conflicts across devices).
    pub fn record_cook_log_append(
        &self,
        log: &CookLog,
        clock: &mut HlcClock,
        wall_ms: i64,
    ) -> Result<SyncFieldOp, MiseError> {
        let op = SyncFieldOp {
            entity_kind: SyncEntityKind::CookLog,
            entity_id: log.id.to_string(),
            parent_id: Some(log.recipe_id.to_string()),
            field: "append".to_string(),
            value_json: serde_json::to_string(log).map_err(storage_err)?,
            hlc: clock.tick(wall_ms),
        };
        self.apply_and_enqueue_local(&op)?;
        Ok(op)
    }

    /// Pushes local outbox deltas, pulls remote deltas from `transport`, and merges via HLC-LWW.
    pub fn sync_with_transport(
        &self,
        transport: &mut dyn SyncTransport,
        clock: &mut HlcClock,
        wall_ms: i64,
    ) -> Result<SyncReport, MiseError> {
        let pending = self.peek_outbox()?;
        let pushed_ops = pending.len();
        if let Some((last_seq, _)) = pending.last() {
            let ops: Vec<_> = pending.iter().map(|(_, op)| op.clone()).collect();
            transport.push_deltas(&ops)?;
            self.ack_outbox_up_to(*last_seq)?;
        }

        let cursor = self.get_sync_cursor()?;
        let batch = transport.pull_deltas(cursor)?;
        let pulled_ops = batch.ops.len();
        let mut applied_ops = 0;

        for op in &batch.ops {
            clock.observe(&op.hlc, wall_ms);
            if self.apply_op_lww(op)? {
                applied_ops += 1;
            }
        }

        self.set_sync_cursor(batch.next_cursor)?;
        Ok(SyncReport {
            pushed_ops,
            pulled_ops,
            applied_ops,
            next_cursor: batch.next_cursor,
        })
    }

    /// Lazily fetches a missing `MediaAsset` binary from `transport` on demand (ADR-0005).
    pub fn fetch_media_on_demand(
        &self,
        media: &MediaStore,
        transport: &dyn SyncTransport,
        asset: &MediaAsset,
    ) -> Result<bool, MiseError> {
        if media.read_blob(&asset.id)?.is_some() {
            return Ok(false);
        }
        if let Some(bytes) = transport.download_media(&asset.id)? {
            media.put_verified_blob(self, asset, &bytes)?;
            return Ok(true);
        }
        Ok(false)
    }
}
