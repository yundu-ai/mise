//! Deterministic HLC-LWW comparison and entity materialization into SQLite tables.

use mise_core::{
    CookLog, CookStep, IngredientLine, MealPlanEntry, MealPlanEntryId, MediaId, MiseError,
    PantryStaple, RecipeId, RecipeOrigin, ShoppingListItem, ShoppingListItemId, SyncEntityKind,
    SyncFieldOp, Visibility,
};
use rusqlite::params;

use crate::{MiseStore, storage_err};

impl MiseStore {
    pub(super) fn apply_op_lww(&self, op: &SyncFieldOp) -> Result<bool, MiseError> {
        // CookLog is strictly append-only (union across devices, zero conflict).
        if op.entity_kind == SyncEntityKind::CookLog && op.field == "append" {
            let log: CookLog = serde_json::from_str(&op.value_json).map_err(storage_err)?;
            self.ensure_recipe_shell(log.recipe_id, op.hlc.physical_ms)?;
            self.upsert_cook_log(&log)?;
            self.store_field_state(op)?;
            return Ok(true);
        }

        if let Some(existing_hlc) = self.get_field_hlc(op.entity_kind, &op.entity_id, &op.field)? {
            if op.hlc <= existing_hlc {
                return Ok(false);
            }
        }

        self.store_field_state(op)?;
        self.materialize_op(op)?;
        Ok(true)
    }

    fn materialize_op(&self, op: &SyncFieldOp) -> Result<(), MiseError> {
        match op.entity_kind {
            SyncEntityKind::Recipe => self.materialize_recipe_op(op),
            SyncEntityKind::IngredientLine => self.materialize_ingredient_op(op),
            SyncEntityKind::CookStep => self.materialize_step_op(op),
            SyncEntityKind::KitchenProfile => self.materialize_kitchen_profile_op(op),
            SyncEntityKind::MealPlanEntry => self.materialize_meal_plan_op(op),
            SyncEntityKind::ShoppingRange => {
                if op.entity_id != "current" || op.field != "dates" {
                    return Err(MiseError::InvalidInput("Invalid shopping range key".into()));
                }
                let dates: [Option<String>; 2] =
                    serde_json::from_str(&op.value_json).map_err(storage_err)?;
                for date in dates.iter().flatten() {
                    mise_core::validate_iso_date(date)?;
                }
                self.set_app_meta("shopping_range", &op.value_json)
            }
            SyncEntityKind::ShoppingListItem => self.materialize_shopping_item_op(op),
            SyncEntityKind::PantryStaple => self.materialize_pantry_staple_op(op),
            SyncEntityKind::Collection | SyncEntityKind::CookLog => Ok(()),
        }
    }

    fn materialize_shopping_item_op(&self, op: &SyncFieldOp) -> Result<(), MiseError> {
        let item_id = ShoppingListItemId::parse(&op.entity_id).map_err(storage_err)?;
        if op.field == "deleted" {
            if let Some(item_hlc) =
                self.get_field_hlc(SyncEntityKind::ShoppingListItem, &op.entity_id, "item")?
            {
                if item_hlc > op.hlc {
                    return Ok(());
                }
            }
            self.delete_shopping_item(item_id)?;
            return Ok(());
        }
        if op.field != "item" {
            return Ok(());
        }
        if let Some(del_hlc) =
            self.get_field_hlc(SyncEntityKind::ShoppingListItem, &op.entity_id, "deleted")?
        {
            if del_hlc >= op.hlc {
                return Ok(());
            }
        }
        let item: ShoppingListItem = serde_json::from_str(&op.value_json).map_err(storage_err)?;
        self.upsert_shopping_item(&item)
    }

    fn materialize_pantry_staple_op(&self, op: &SyncFieldOp) -> Result<(), MiseError> {
        if op.field == "deleted" {
            if let Some(item_hlc) =
                self.get_field_hlc(SyncEntityKind::PantryStaple, &op.entity_id, "item")?
            {
                if item_hlc > op.hlc {
                    return Ok(());
                }
            }
            self.delete_pantry_staple(&op.entity_id)?;
            return Ok(());
        }
        if op.field != "item" {
            return Ok(());
        }
        if let Some(del_hlc) =
            self.get_field_hlc(SyncEntityKind::PantryStaple, &op.entity_id, "deleted")?
        {
            if del_hlc >= op.hlc {
                return Ok(());
            }
        }
        let staple: PantryStaple = serde_json::from_str(&op.value_json).map_err(storage_err)?;
        self.upsert_pantry_staple(&staple)
    }

    fn materialize_meal_plan_op(&self, op: &SyncFieldOp) -> Result<(), MiseError> {
        let entry_id = MealPlanEntryId::parse(&op.entity_id).map_err(storage_err)?;
        if op.field == "deleted" {
            if let Some(item_hlc) =
                self.get_field_hlc(SyncEntityKind::MealPlanEntry, &op.entity_id, "item")?
            {
                if item_hlc > op.hlc {
                    return Ok(());
                }
            }
            self.delete_meal_plan_entry(entry_id)?;
            return Ok(());
        }
        if op.field != "item" {
            return Ok(());
        }
        if let Some(del_hlc) =
            self.get_field_hlc(SyncEntityKind::MealPlanEntry, &op.entity_id, "deleted")?
        {
            if del_hlc >= op.hlc {
                return Ok(());
            }
        }
        let entry: MealPlanEntry = serde_json::from_str(&op.value_json).map_err(storage_err)?;
        self.upsert_meal_plan_entry(&entry)
    }

    fn materialize_kitchen_profile_op(&self, op: &SyncFieldOp) -> Result<(), MiseError> {
        let mut profile = self.get_kitchen_profile_or_default()?;
        match op.field.as_str() {
            "role" => {
                profile.role = serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "household_size" => {
                profile.household_size =
                    serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "dietary_tags" => {
                profile.dietary_tags = serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "appliances" => {
                profile.appliances = serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "onboarding_completed" => {
                profile.onboarding_completed =
                    serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "developer_mode_enabled" => {
                profile.developer_mode_enabled =
                    serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            _ => return Ok(()),
        }
        profile.updated_at_ms = profile.updated_at_ms.max(op.hlc.physical_ms);
        self.upsert_kitchen_profile(&profile)
    }

    fn recipe_tombstone_blocks(
        &self,
        recipe_id: &str,
        op_hlc: &mise_core::HlcTimestamp,
    ) -> Result<bool, MiseError> {
        Ok(self
            .get_field_hlc(SyncEntityKind::Recipe, recipe_id, "deleted")?
            .is_some_and(|del_hlc| del_hlc >= *op_hlc))
    }

    fn has_newer_live_recipe_field(
        &self,
        recipe_id: &str,
        delete_hlc: &mise_core::HlcTimestamp,
    ) -> Result<bool, MiseError> {
        let mut stmt = self
            .conn()
            .prepare_cached(
                "SELECT hlc_physical, hlc_logical, hlc_node_id
                 FROM sync_field_state
                 WHERE entity_kind = ?1 AND entity_id = ?2 AND field != 'deleted'",
            )
            .map_err(storage_err)?;
        let mut rows = stmt
            .query(params![SyncEntityKind::Recipe.as_str(), recipe_id])
            .map_err(storage_err)?;
        while let Some(row) = rows.next().map_err(storage_err)? {
            let hlc = mise_core::HlcTimestamp::new(
                row.get::<_, i64>(0).map_err(storage_err)?,
                row.get::<_, u32>(1).map_err(storage_err)?,
                row.get::<_, String>(2).map_err(storage_err)?,
            );
            if hlc > *delete_hlc {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn materialize_recipe_op(&self, op: &SyncFieldOp) -> Result<(), MiseError> {
        let recipe_id = RecipeId::parse(&op.entity_id).map_err(storage_err)?;
        if op.field == "deleted" {
            if self.has_newer_live_recipe_field(&op.entity_id, &op.hlc)? {
                return Ok(());
            }
            self.delete_recipe(recipe_id)?;
            return Ok(());
        }
        if self.recipe_tombstone_blocks(&op.entity_id, &op.hlc)? {
            return Ok(());
        }
        self.ensure_recipe_shell(recipe_id, op.hlc.physical_ms)?;
        let mut recipe = self
            .get_recipe(recipe_id)?
            .ok_or_else(|| MiseError::Storage("missing recipe shell".into()))?;
        match op.field.as_str() {
            "title" => {
                recipe.title = serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "subtitle" => {
                recipe.subtitle = serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "base_servings" => {
                recipe.base_servings = serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "cover_media_id" => {
                recipe.cover_media_id =
                    serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "visibility" => {
                recipe.visibility =
                    serde_json::from_str::<Visibility>(&op.value_json).map_err(storage_err)?;
            }
            "origin" => {
                recipe.origin =
                    serde_json::from_str::<RecipeOrigin>(&op.value_json).map_err(storage_err)?;
            }
            "nutrition" => {
                recipe.nutrition = serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "prep_duration_secs" => {
                recipe.prep_duration_secs =
                    serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "cook_duration_secs" => {
                recipe.cook_duration_secs =
                    serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "total_duration_secs" => {
                recipe.total_duration_secs =
                    serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "locally_modified" => {
                recipe.locally_modified =
                    serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "created_at_ms" => {
                recipe.created_at_ms = serde_json::from_str(&op.value_json).map_err(storage_err)?;
            }
            "deleted" => {
                self.delete_recipe(recipe_id)?;
                return Ok(());
            }
            _ => {}
        }
        recipe.updated_at_ms = recipe.updated_at_ms.max(op.hlc.physical_ms);
        self.upsert_recipe(&recipe)
    }

    fn materialize_ingredient_op(&self, op: &SyncFieldOp) -> Result<(), MiseError> {
        let parent_id = op
            .parent_id
            .as_deref()
            .ok_or_else(|| MiseError::InvalidInput("missing parent_id".into()))?;
        let recipe_id = RecipeId::parse(parent_id).map_err(storage_err)?;
        if self.recipe_tombstone_blocks(parent_id, &op.hlc)? {
            return Ok(());
        }
        self.ensure_recipe_shell(recipe_id, op.hlc.physical_ms)?;

        if op.field == "deleted" {
            if let Some(item_hlc) =
                self.get_field_hlc(SyncEntityKind::IngredientLine, &op.entity_id, "item")?
            {
                if item_hlc > op.hlc {
                    return Ok(());
                }
            }
            self.conn()
                .execute(
                    "DELETE FROM ingredient_lines WHERE id = ?1",
                    params![op.entity_id],
                )
                .map_err(storage_err)?;
            return Ok(());
        }
        if op.field != "item" {
            return Ok(());
        }
        if let Some(del_hlc) =
            self.get_field_hlc(SyncEntityKind::IngredientLine, &op.entity_id, "deleted")?
        {
            if del_hlc >= op.hlc {
                return Ok(());
            }
        }
        let line: IngredientLine = serde_json::from_str(&op.value_json).map_err(storage_err)?;
        self.conn()
            .execute(
                "INSERT INTO ingredient_lines (
                    id, recipe_id, group_name, name, quantity, unit, note, position
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET
                    group_name = excluded.group_name,
                    name = excluded.name,
                    quantity = excluded.quantity,
                    unit = excluded.unit,
                    note = excluded.note,
                    position = excluded.position",
                params![
                    line.id.to_string(),
                    recipe_id.to_string(),
                    line.group,
                    line.name,
                    line.quantity,
                    line.unit,
                    line.note,
                    line.position,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    fn materialize_step_op(&self, op: &SyncFieldOp) -> Result<(), MiseError> {
        let parent_id = op
            .parent_id
            .as_deref()
            .ok_or_else(|| MiseError::InvalidInput("missing parent_id".into()))?;
        let recipe_id = RecipeId::parse(parent_id).map_err(storage_err)?;
        if self.recipe_tombstone_blocks(parent_id, &op.hlc)? {
            return Ok(());
        }
        self.ensure_recipe_shell(recipe_id, op.hlc.physical_ms)?;

        if op.field == "deleted" {
            if let Some(item_hlc) =
                self.get_field_hlc(SyncEntityKind::CookStep, &op.entity_id, "item")?
            {
                if item_hlc > op.hlc {
                    return Ok(());
                }
            }
            self.conn()
                .execute(
                    "DELETE FROM cook_steps WHERE id = ?1",
                    params![op.entity_id],
                )
                .map_err(storage_err)?;
            return Ok(());
        }
        if op.field != "item" {
            return Ok(());
        }
        if let Some(del_hlc) =
            self.get_field_hlc(SyncEntityKind::CookStep, &op.entity_id, "deleted")?
        {
            if del_hlc >= op.hlc {
                return Ok(());
            }
        }
        let step: CookStep = serde_json::from_str(&op.value_json).map_err(storage_err)?;
        let ing_json = serde_json::to_string(&step.ingredient_ids).map_err(storage_err)?;
        self.conn()
            .execute(
                "INSERT INTO cook_steps (
                    id, recipe_id, instruction, position, media_id,
                    ingredient_ids_json, suggested_duration_secs
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET
                    instruction = excluded.instruction,
                    position = excluded.position,
                    media_id = excluded.media_id,
                    ingredient_ids_json = excluded.ingredient_ids_json,
                    suggested_duration_secs = excluded.suggested_duration_secs",
                params![
                    step.id.to_string(),
                    recipe_id.to_string(),
                    step.instruction,
                    step.position,
                    step.media_id.as_ref().map(MediaId::as_str),
                    ing_json,
                    step.suggested_duration_secs,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }
}
