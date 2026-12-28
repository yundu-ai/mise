//! SQLite persistence for `ShoppingListItem` and `PantryStaple`.

use mise_core::{
    AisleCategory, MiseError, PantryStaple, ShoppingAmountEntry, ShoppingListItem,
    ShoppingListItemId, normalize_ingredient_key,
};
use rusqlite::{OptionalExtension, params};

use crate::{MiseStore, storage_err};

impl MiseStore {
    pub fn upsert_shopping_item(&self, item: &ShoppingListItem) -> Result<(), MiseError> {
        let amounts_json = serde_json::to_string(&item.amounts).map_err(storage_err)?;
        self.conn()
            .execute(
                "INSERT INTO shopping_list_items (
                    id, ingredient_name, aisle, amounts_json, checked, in_pantry, is_manual, updated_at_ms
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET
                    ingredient_name = excluded.ingredient_name,
                    aisle = excluded.aisle,
                    amounts_json = excluded.amounts_json,
                    checked = excluded.checked,
                    in_pantry = excluded.in_pantry,
                    is_manual = excluded.is_manual,
                    updated_at_ms = excluded.updated_at_ms",
                params![
                    item.id.to_string(),
                    item.ingredient_name,
                    item.aisle.as_str(),
                    amounts_json,
                    i64::from(item.checked),
                    i64::from(item.in_pantry),
                    i64::from(item.is_manual),
                    item.updated_at_ms,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub fn get_shopping_item(
        &self,
        id: ShoppingListItemId,
    ) -> Result<Option<ShoppingListItem>, MiseError> {
        let row = self
            .conn()
            .query_row(
                "SELECT id, ingredient_name, aisle, amounts_json, checked, in_pantry, is_manual, updated_at_ms
                 FROM shopping_list_items WHERE id = ?1",
                params![id.to_string()],
                decode_shopping_row,
            )
            .optional()
            .map_err(storage_err)?;
        row.transpose()
    }

    pub fn list_shopping_items(&self) -> Result<Vec<ShoppingListItem>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, ingredient_name, aisle, amounts_json, checked, in_pantry, is_manual, updated_at_ms
                 FROM shopping_list_items
                 ORDER BY CASE aisle
                    WHEN 'produce' THEN 0
                    WHEN 'meat_seafood_eggs' THEN 1
                    WHEN 'pantry_seasonings' THEN 2
                    WHEN 'chilled_frozen' THEN 3
                    ELSE 4 END ASC,
                    ingredient_name ASC",
            )
            .map_err(storage_err)?;
        let rows = stmt
            .query_map([], decode_shopping_row)
            .map_err(storage_err)?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(storage_err)??);
        }
        Ok(out)
    }

    pub fn delete_shopping_item(&self, id: ShoppingListItemId) -> Result<bool, MiseError> {
        let affected = self
            .conn()
            .execute(
                "DELETE FROM shopping_list_items WHERE id = ?1",
                params![id.to_string()],
            )
            .map_err(storage_err)?;
        Ok(affected > 0)
    }

    pub fn upsert_pantry_staple(&self, staple: &PantryStaple) -> Result<(), MiseError> {
        let key = normalize_ingredient_key(&staple.ingredient_name);
        if key.is_empty() {
            return Err(MiseError::InvalidInput(
                "pantry staple ingredient_name cannot be empty".into(),
            ));
        }
        self.conn()
            .execute(
                "INSERT INTO pantry_staples (ingredient_key, ingredient_name, updated_at_ms)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(ingredient_key) DO UPDATE SET
                    ingredient_name = excluded.ingredient_name,
                    updated_at_ms = excluded.updated_at_ms",
                params![key, staple.ingredient_name.trim(), staple.updated_at_ms],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub fn delete_pantry_staple(&self, ingredient_name: &str) -> Result<bool, MiseError> {
        let key = normalize_ingredient_key(ingredient_name);
        let affected = self
            .conn()
            .execute(
                "DELETE FROM pantry_staples WHERE ingredient_key = ?1",
                params![key],
            )
            .map_err(storage_err)?;
        Ok(affected > 0)
    }

    pub fn list_pantry_staples(&self) -> Result<Vec<PantryStaple>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT ingredient_name, updated_at_ms FROM pantry_staples ORDER BY ingredient_name ASC",
            )
            .map_err(storage_err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(PantryStaple {
                    ingredient_name: r.get(0)?,
                    updated_at_ms: r.get(1)?,
                })
            })
            .map_err(storage_err)?;
        rows.collect::<Result<_, _>>().map_err(storage_err)
    }
}

fn decode_shopping_row(
    row: &rusqlite::Row<'_>,
) -> rusqlite::Result<Result<ShoppingListItem, MiseError>> {
    let id_str: String = row.get(0)?;
    let ingredient_name: String = row.get(1)?;
    let aisle_str: String = row.get(2)?;
    let amounts_json: String = row.get(3)?;
    let checked: i64 = row.get(4)?;
    let in_pantry: i64 = row.get(5)?;
    let is_manual: i64 = row.get(6)?;
    let updated_at_ms: i64 = row.get(7)?;
    Ok((|| {
        let id = ShoppingListItemId::parse(&id_str).map_err(storage_err)?;
        let aisle = AisleCategory::parse(&aisle_str)?;
        let amounts: Vec<ShoppingAmountEntry> =
            serde_json::from_str(&amounts_json).map_err(storage_err)?;
        Ok(ShoppingListItem {
            id,
            ingredient_name,
            aisle,
            amounts,
            checked: checked != 0,
            in_pantry: in_pantry != 0,
            is_manual: is_manual != 0,
            updated_at_ms,
        })
    })())
}
