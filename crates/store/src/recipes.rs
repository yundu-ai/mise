//! Recipe persistence, source provenance lookup, app metadata, and offline search queries.

use mise_core::{
    CollectionId, CookStep, CookStepId, IngredientLine, IngredientLineId, MediaId, MiseError,
    NutritionProfile, Recipe, RecipeId, RecipeOrigin, Visibility,
};
use rusqlite::{OptionalExtension, params};

use crate::{MiseStore, storage_err};

/// Offline search and filter criteria for recipes.
#[derive(Debug, Clone, Default)]
pub struct RecipeQuery {
    pub text: Option<String>,
    pub collection_id: Option<CollectionId>,
}

impl MiseStore {
    pub fn get_app_meta(&self, key: &str) -> Result<Option<String>, MiseError> {
        self.conn()
            .query_row(
                "SELECT value FROM app_meta WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_err)
    }

    pub fn set_app_meta(&self, key: &str, value: &str) -> Result<(), MiseError> {
        self.conn()
            .execute(
                "INSERT INTO app_meta (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    pub fn upsert_recipe(&self, recipe: &Recipe) -> Result<(), MiseError> {
        self.conn()
            .execute_batch("SAVEPOINT upsert_recipe;")
            .map_err(storage_err)?;
        let res = (|| -> Result<(), MiseError> {
            let origin_json = serde_json::to_string(&recipe.origin).map_err(storage_err)?;
            let nutrition_json = recipe
                .nutrition
                .as_ref()
                .map(serde_json::to_string)
                .transpose()
                .map_err(storage_err)?;
            let (source_label, source_recipe_id, source_content_hash) = match &recipe.origin {
                RecipeOrigin::Imported {
                    source_label,
                    source_recipe_id,
                    source_content_hash,
                } => (
                    Some(source_label.as_str()),
                    source_recipe_id.as_deref(),
                    source_content_hash.as_deref(),
                ),
                _ => (None, None, None),
            };
            self.conn()
                .execute(
                    "INSERT INTO recipes (
                        id, title, subtitle, base_servings, cover_media_id,
                        visibility, origin_json, created_at_ms, updated_at_ms,
                        nutrition_json, prep_duration_secs, cook_duration_secs,
                        total_duration_secs, source_label, source_recipe_id,
                        source_content_hash, locally_modified
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)
                     ON CONFLICT(id) DO UPDATE SET
                        title = excluded.title,
                        subtitle = excluded.subtitle,
                        base_servings = excluded.base_servings,
                        cover_media_id = excluded.cover_media_id,
                        visibility = excluded.visibility,
                        origin_json = excluded.origin_json,
                        updated_at_ms = excluded.updated_at_ms,
                        nutrition_json = excluded.nutrition_json,
                        prep_duration_secs = excluded.prep_duration_secs,
                        cook_duration_secs = excluded.cook_duration_secs,
                        total_duration_secs = excluded.total_duration_secs,
                        source_label = excluded.source_label,
                        source_recipe_id = excluded.source_recipe_id,
                        source_content_hash = excluded.source_content_hash,
                        locally_modified = excluded.locally_modified",
                    params![
                        recipe.id.to_string(),
                        recipe.title,
                        recipe.subtitle,
                        recipe.base_servings,
                        recipe.cover_media_id.as_ref().map(MediaId::as_str),
                        recipe.visibility.as_str(),
                        origin_json,
                        recipe.created_at_ms,
                        recipe.updated_at_ms,
                        nutrition_json,
                        recipe.prep_duration_secs,
                        recipe.cook_duration_secs,
                        recipe.total_duration_secs,
                        source_label,
                        source_recipe_id,
                        source_content_hash,
                        i64::from(recipe.locally_modified),
                    ],
                )
                .map_err(storage_err)?;

            self.replace_recipe_collections(recipe.id, &recipe.collection_ids)?;
            self.replace_recipe_ingredients(recipe.id, &recipe.ingredients)?;
            self.replace_recipe_steps(recipe.id, &recipe.steps)?;
            Ok(())
        })();

        match res {
            Ok(()) => {
                self.conn()
                    .execute_batch("RELEASE SAVEPOINT upsert_recipe;")
                    .map_err(storage_err)?;
                Ok(())
            }
            Err(err) => {
                let _ = self.conn().execute_batch(
                    "ROLLBACK TO SAVEPOINT upsert_recipe; RELEASE SAVEPOINT upsert_recipe;",
                );
                Err(err)
            }
        }
    }

    /// Finds an imported `Recipe` matching `(source_label, source_recipe_id)` for idempotent re-imports.
    pub fn find_recipe_by_source(
        &self,
        source_label: &str,
        source_recipe_id: &str,
    ) -> Result<Option<Recipe>, MiseError> {
        let raw_id: Option<String> = self
            .conn()
            .query_row(
                "SELECT id FROM recipes WHERE source_label = ?1 AND source_recipe_id = ?2 LIMIT 1",
                params![source_label, source_recipe_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_err)?;
        match raw_id {
            Some(raw) => {
                let id = RecipeId::parse(&raw).map_err(storage_err)?;
                self.get_recipe(id)
            }
            None => Ok(None),
        }
    }

    pub fn get_recipe(&self, id: RecipeId) -> Result<Option<Recipe>, MiseError> {
        let row = self
            .conn()
            .query_row(
                "SELECT id, title, subtitle, base_servings, cover_media_id,
                        visibility, origin_json, created_at_ms, updated_at_ms,
                        nutrition_json, prep_duration_secs, cook_duration_secs,
                        total_duration_secs, locally_modified
                 FROM recipes WHERE id = ?1",
                params![id.to_string()],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, f64>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, i64>(7)?,
                        row.get::<_, i64>(8)?,
                        row.get::<_, Option<String>>(9)?,
                        row.get::<_, Option<u32>>(10)?,
                        row.get::<_, Option<u32>>(11)?,
                        row.get::<_, Option<u32>>(12)?,
                        row.get::<_, i64>(13)?,
                    ))
                },
            )
            .optional()
            .map_err(storage_err)?;

        match row {
            Some((
                raw_id,
                title,
                subtitle,
                base_servings,
                raw_cover,
                raw_vis,
                origin_json,
                created_at_ms,
                updated_at_ms,
                nutrition_json,
                prep_duration_secs,
                cook_duration_secs,
                total_duration_secs,
                locally_modified_int,
            )) => {
                let id = RecipeId::parse(&raw_id).map_err(storage_err)?;
                let cover_media_id = raw_cover.map(MediaId::parse).transpose()?;
                let visibility = Visibility::parse(&raw_vis)?;
                let origin: RecipeOrigin =
                    serde_json::from_str(&origin_json).map_err(storage_err)?;
                let nutrition: Option<NutritionProfile> = nutrition_json
                    .as_deref()
                    .map(serde_json::from_str)
                    .transpose()
                    .map_err(storage_err)?;
                let collection_ids = self.list_recipe_collection_ids(id)?;
                let ingredients = self.list_recipe_ingredients(id)?;
                let steps = self.list_recipe_steps(id)?;
                Ok(Some(Recipe {
                    id,
                    title,
                    subtitle,
                    base_servings,
                    cover_media_id,
                    visibility,
                    origin,
                    collection_ids,
                    ingredients,
                    steps,
                    nutrition,
                    prep_duration_secs,
                    cook_duration_secs,
                    total_duration_secs,
                    locally_modified: locally_modified_int != 0,
                    created_at_ms,
                    updated_at_ms,
                }))
            }
            None => Ok(None),
        }
    }

    pub fn delete_recipe(&self, id: RecipeId) -> Result<bool, MiseError> {
        let rows = self
            .conn()
            .execute("DELETE FROM recipes WHERE id = ?1", params![id.to_string()])
            .map_err(storage_err)?;
        Ok(rows > 0)
    }

    pub fn search_recipes(&self, query: &RecipeQuery) -> Result<Vec<Recipe>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare("SELECT id FROM recipes ORDER BY updated_at_ms DESC, title ASC")
            .map_err(storage_err)?;
        let ids: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .map_err(storage_err)?
            .collect::<Result<_, _>>()
            .map_err(storage_err)?;

        let needle = query
            .text
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase);

        let mut results = Vec::new();
        for raw_id in ids {
            let id = RecipeId::parse(&raw_id).map_err(storage_err)?;
            let Some(recipe) = self.get_recipe(id)? else {
                continue;
            };
            if let Some(col_id) = query.collection_id {
                if !recipe.collection_ids.contains(&col_id) {
                    continue;
                }
            }
            if let Some(ref q) = needle {
                let in_title = recipe.title.to_lowercase().contains(q);
                let in_subtitle = recipe
                    .subtitle
                    .as_deref()
                    .is_some_and(|s| s.to_lowercase().contains(q));
                let in_ingredients = recipe
                    .ingredients
                    .iter()
                    .any(|ing| ing.name.to_lowercase().contains(q));
                if !in_title && !in_subtitle && !in_ingredients {
                    continue;
                }
            }
            results.push(recipe);
        }
        Ok(results)
    }

    fn replace_recipe_ingredients(
        &self,
        recipe_id: RecipeId,
        ingredients: &[IngredientLine],
    ) -> Result<(), MiseError> {
        self.conn()
            .execute(
                "DELETE FROM ingredient_lines WHERE recipe_id = ?1",
                params![recipe_id.to_string()],
            )
            .map_err(storage_err)?;
        for line in ingredients {
            self.conn()
                .execute(
                    "INSERT INTO ingredient_lines (
                        id, recipe_id, group_name, name, quantity, unit, note, position
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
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
        }
        Ok(())
    }

    fn list_recipe_ingredients(
        &self,
        recipe_id: RecipeId,
    ) -> Result<Vec<IngredientLine>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, group_name, name, quantity, unit, note, position
                 FROM ingredient_lines WHERE recipe_id = ?1
                 ORDER BY position ASC, id ASC",
            )
            .map_err(storage_err)?;
        let rows: Vec<_> = stmt
            .query_map(params![recipe_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<f64>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, f64>(6)?,
                ))
            })
            .map_err(storage_err)?
            .collect::<Result<_, _>>()
            .map_err(storage_err)?;

        rows.into_iter()
            .map(|(raw_id, group, name, quantity, unit, note, position)| {
                Ok(IngredientLine {
                    id: IngredientLineId::parse(&raw_id).map_err(storage_err)?,
                    group,
                    name,
                    quantity,
                    unit,
                    note,
                    position,
                })
            })
            .collect()
    }

    fn replace_recipe_steps(
        &self,
        recipe_id: RecipeId,
        steps: &[CookStep],
    ) -> Result<(), MiseError> {
        self.conn()
            .execute(
                "DELETE FROM cook_steps WHERE recipe_id = ?1",
                params![recipe_id.to_string()],
            )
            .map_err(storage_err)?;
        for step in steps {
            let ing_json = serde_json::to_string(&step.ingredient_ids).map_err(storage_err)?;
            self.conn()
                .execute(
                    "INSERT INTO cook_steps (
                        id, recipe_id, instruction, position, media_id,
                        ingredient_ids_json, suggested_duration_secs
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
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
        }
        Ok(())
    }

    fn list_recipe_steps(&self, recipe_id: RecipeId) -> Result<Vec<CookStep>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, instruction, position, media_id, ingredient_ids_json, suggested_duration_secs
                 FROM cook_steps WHERE recipe_id = ?1
                 ORDER BY position ASC, id ASC",
            )
            .map_err(storage_err)?;
        let rows: Vec<_> = stmt
            .query_map(params![recipe_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, f64>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<u32>>(5)?,
                ))
            })
            .map_err(storage_err)?
            .collect::<Result<_, _>>()
            .map_err(storage_err)?;

        rows.into_iter()
            .map(
                |(raw_id, instruction, position, raw_media, ing_json, suggested_duration_secs)| {
                    let id = CookStepId::parse(&raw_id).map_err(storage_err)?;
                    let media_id = raw_media.map(MediaId::parse).transpose()?;
                    let ingredient_ids: Vec<IngredientLineId> =
                        serde_json::from_str(&ing_json).map_err(storage_err)?;
                    Ok(CookStep {
                        id,
                        instruction,
                        position,
                        media_id,
                        ingredient_ids,
                        suggested_duration_secs,
                    })
                },
            )
            .collect()
    }

    pub(crate) fn replace_recipe_collections(
        &self,
        recipe_id: RecipeId,
        collection_ids: &[CollectionId],
    ) -> Result<(), MiseError> {
        self.conn()
            .execute(
                "DELETE FROM recipe_collections WHERE recipe_id = ?1",
                params![recipe_id.to_string()],
            )
            .map_err(storage_err)?;
        for col_id in collection_ids {
            self.conn()
                .execute(
                    "INSERT OR IGNORE INTO recipe_collections (recipe_id, collection_id) VALUES (?1, ?2)",
                    params![recipe_id.to_string(), col_id.to_string()],
                )
                .map_err(storage_err)?;
        }
        Ok(())
    }

    pub(crate) fn list_recipe_collection_ids(
        &self,
        recipe_id: RecipeId,
    ) -> Result<Vec<CollectionId>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT collection_id FROM recipe_collections WHERE recipe_id = ?1 ORDER BY collection_id ASC",
            )
            .map_err(storage_err)?;
        let rows: Vec<String> = stmt
            .query_map(params![recipe_id.to_string()], |row| row.get(0))
            .map_err(storage_err)?
            .collect::<Result<_, _>>()
            .map_err(storage_err)?;
        rows.into_iter()
            .map(|raw| CollectionId::parse(&raw).map_err(storage_err))
            .collect()
    }
}
