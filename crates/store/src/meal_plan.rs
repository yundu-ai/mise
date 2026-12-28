//! SQLite persistence for weekly `MealPlanEntry` records.

use mise_core::{MealPlanEntry, MealPlanEntryId, MealSlot, MiseError, RecipeId, validate_iso_date};
use rusqlite::{OptionalExtension, params};

use crate::{MiseStore, storage_err};

impl MiseStore {
    pub fn upsert_meal_plan_entry(&self, entry: &MealPlanEntry) -> Result<(), MiseError> {
        validate_iso_date(&entry.date)?;
        if !entry.servings.is_finite() || entry.servings <= 0.0 {
            return Err(MiseError::InvalidInput(
                "meal plan servings must be > 0".into(),
            ));
        }
        self.conn()
            .execute(
                "INSERT INTO meal_plan_entries (
                    id, plan_date, slot, recipe_id, servings, position, note, updated_at_ms
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET
                    plan_date = excluded.plan_date,
                    slot = excluded.slot,
                    recipe_id = excluded.recipe_id,
                    servings = excluded.servings,
                    position = excluded.position,
                    note = excluded.note,
                    updated_at_ms = excluded.updated_at_ms",
                params![
                    entry.id.to_string(),
                    entry.date,
                    entry.slot.as_str(),
                    entry.recipe_id.to_string(),
                    entry.servings,
                    entry.position,
                    entry.note,
                    entry.updated_at_ms,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub fn get_meal_plan_entry(
        &self,
        id: MealPlanEntryId,
    ) -> Result<Option<MealPlanEntry>, MiseError> {
        let row = self
            .conn()
            .query_row(
                "SELECT id, plan_date, slot, recipe_id, servings, position, note, updated_at_ms
                 FROM meal_plan_entries WHERE id = ?1",
                params![id.to_string()],
                decode_row,
            )
            .optional()
            .map_err(storage_err)?;
        row.transpose()
    }

    /// Lists `MealPlanEntry` rows filtered by optional inclusive `[start_date, end_date]`.
    pub fn list_meal_plan_range(
        &self,
        start_date: Option<&str>,
        end_date: Option<&str>,
    ) -> Result<Vec<MealPlanEntry>, MiseError> {
        if let Some(d) = start_date {
            validate_iso_date(d)?;
        }
        if let Some(d) = end_date {
            validate_iso_date(d)?;
        }
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, plan_date, slot, recipe_id, servings, position, note, updated_at_ms
                 FROM meal_plan_entries
                 WHERE (?1 IS NULL OR plan_date >= ?1)
                   AND (?2 IS NULL OR plan_date <= ?2)
                 ORDER BY plan_date ASC,
                   CASE slot WHEN 'breakfast' THEN 0 WHEN 'lunch' THEN 1 ELSE 2 END ASC,
                   position ASC",
            )
            .map_err(storage_err)?;
        let rows = stmt
            .query_map(params![start_date, end_date], decode_row)
            .map_err(storage_err)?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(storage_err)??);
        }
        Ok(out)
    }

    pub fn delete_meal_plan_entry(&self, id: MealPlanEntryId) -> Result<bool, MiseError> {
        let affected = self
            .conn()
            .execute(
                "DELETE FROM meal_plan_entries WHERE id = ?1",
                params![id.to_string()],
            )
            .map_err(storage_err)?;
        Ok(affected > 0)
    }
}

fn decode_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Result<MealPlanEntry, MiseError>> {
    let id_str: String = row.get(0)?;
    let date: String = row.get(1)?;
    let slot_str: String = row.get(2)?;
    let recipe_str: String = row.get(3)?;
    let servings: f64 = row.get(4)?;
    let position: f64 = row.get(5)?;
    let note: Option<String> = row.get(6)?;
    let updated_at_ms: i64 = row.get(7)?;
    Ok((|| {
        let id = MealPlanEntryId::parse(&id_str).map_err(storage_err)?;
        let slot = MealSlot::parse(&slot_str)?;
        let recipe_id = RecipeId::parse(&recipe_str).map_err(storage_err)?;
        Ok(MealPlanEntry {
            id,
            date,
            slot,
            recipe_id,
            servings,
            position,
            note,
            updated_at_ms,
        })
    })())
}
