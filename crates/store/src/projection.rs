//! Read only fields exposed by recipe nodes in the Ironside semantic tree.

use crate::{MiseStore, RecipeQuery, storage_err};
use mise_core::{
    CollectionId, IngredientLine, IngredientLineId, MediaId, MiseError, Recipe, RecipeId,
    Visibility,
};

impl MiseStore {
    pub fn recipe_labels(
        &self,
        query: &RecipeQuery,
    ) -> Result<Vec<(String, String, f64)>, MiseError> {
        if query.text.is_some() || query.collection_id.is_some() {
            return self.library_rows().map(|recipes| {
                recipes
                    .into_iter()
                    .filter(query.predicate())
                    .map(|r| (r.id.to_string(), r.title, r.base_servings))
                    .collect()
            });
        }
        let mut stmt = self.conn().prepare_cached(
            "SELECT id, title, base_servings FROM recipes ORDER BY updated_at_ms DESC, title ASC",
        ).map_err(storage_err)?;
        stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .map_err(storage_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(storage_err)
    }
}

pub(crate) fn read_recipe(row: &rusqlite::Row<'_>) -> Result<Recipe, MiseError> {
    let cover: Option<String> = row.get("cover_media_id").map_err(storage_err)?;
    let nutrition: Option<String> = row.get("nutrition_json").map_err(storage_err)?;
    Ok(Recipe {
        id: RecipeId::parse(
            row.get_ref("id")
                .map_err(storage_err)?
                .as_str()
                .map_err(storage_err)?,
        )
        .map_err(storage_err)?,
        title: row.get("title").map_err(storage_err)?,
        subtitle: row.get("subtitle").map_err(storage_err)?,
        base_servings: row.get("base_servings").map_err(storage_err)?,
        cover_media_id: cover.map(MediaId::parse).transpose()?,
        visibility: Visibility::parse(
            row.get_ref("visibility")
                .map_err(storage_err)?
                .as_str()
                .map_err(storage_err)?,
        )?,
        origin: serde_json::from_str(
            row.get_ref("origin_json")
                .map_err(storage_err)?
                .as_str()
                .map_err(storage_err)?,
        )
        .map_err(storage_err)?,
        nutrition: nutrition
            .as_deref()
            .map(serde_json::from_str)
            .transpose()
            .map_err(storage_err)?,
        prep_duration_secs: row.get("prep_duration_secs").map_err(storage_err)?,
        cook_duration_secs: row.get("cook_duration_secs").map_err(storage_err)?,
        total_duration_secs: row.get("total_duration_secs").map_err(storage_err)?,
        locally_modified: row.get("locally_modified").map_err(storage_err)?,
        created_at_ms: row.get("created_at_ms").map_err(storage_err)?,
        updated_at_ms: row.get("updated_at_ms").map_err(storage_err)?,
        ingredients: vec![],
        collection_ids: vec![],
        steps: vec![],
    })
}

impl MiseStore {
    /// Read-only library row models. Steps are loaded only on opening a detail.
    pub fn library_rows(&self) -> Result<Vec<Recipe>, MiseError> {
        let mut query = self
            .conn()
            .prepare_cached("SELECT * FROM recipes ORDER BY updated_at_ms DESC, title ASC")
            .map_err(storage_err)?;
        let mut rows = query.query([]).map_err(storage_err)?;
        let mut recipes = Vec::new();
        let mut index = std::collections::HashMap::new();
        while let Some(row) = rows.next().map_err(storage_err)? {
            let recipe = read_recipe(row)?;
            index.insert(recipe.id.to_string(), recipes.len());
            recipes.push(recipe);
        }
        let mut query = self
            .conn()
            .prepare_cached(
                "SELECT recipe_id, collection_id FROM recipe_collections ORDER BY recipe_id, collection_id",
            )
            .map_err(storage_err)?;
        let mut rows = query.query([]).map_err(storage_err)?;
        while let Some(row) = rows.next().map_err(storage_err)? {
            let rid = row
                .get_ref(0)
                .map_err(storage_err)?
                .as_str()
                .map_err(storage_err)?;
            if let Some(&i) = index.get(rid) {
                let cid = row
                    .get_ref(1)
                    .map_err(storage_err)?
                    .as_str()
                    .map_err(storage_err)?;
                recipes[i]
                    .collection_ids
                    .push(CollectionId::parse(cid).map_err(storage_err)?);
            }
        }
        let mut query = self
            .conn()
            .prepare_cached(
                "SELECT recipe_id, id, name, group_name, quantity, unit, note, position
             FROM ingredient_lines ORDER BY recipe_id, position, id",
            )
            .map_err(storage_err)?;
        let mut rows = query.query([]).map_err(storage_err)?;
        while let Some(row) = rows.next().map_err(storage_err)? {
            let rid = row
                .get_ref(0)
                .map_err(storage_err)?
                .as_str()
                .map_err(storage_err)?;
            if let Some(&i) = index.get(rid) {
                let id = row
                    .get_ref(1)
                    .map_err(storage_err)?
                    .as_str()
                    .map_err(storage_err)?;
                recipes[i].ingredients.push(IngredientLine {
                    id: IngredientLineId::parse(id).map_err(storage_err)?,
                    name: row.get(2).map_err(storage_err)?,
                    group: row.get(3).map_err(storage_err)?,
                    quantity: row.get(4).map_err(storage_err)?,
                    unit: row.get(5).map_err(storage_err)?,
                    note: row.get(6).map_err(storage_err)?,
                    position: row.get(7).map_err(storage_err)?,
                });
            }
        }
        Ok(recipes)
    }
}
