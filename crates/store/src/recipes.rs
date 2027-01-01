//! Recipe persistence, source provenance lookup, app metadata, and offline search queries.

use mise_core::{
    CollectionId, CookStep, CookStepId, IngredientLine, IngredientLineId, MediaId, MiseError,
    Recipe, RecipeId, RecipeOrigin,
};
use rusqlite::{OptionalExtension, params};

use crate::{MiseStore, storage_err};

/// Offline search and filter criteria for recipes.
#[derive(Debug, Clone, Default)]
pub struct RecipeQuery {
    pub text: Option<String>,
    pub collection_id: Option<CollectionId>,
}

impl RecipeQuery {
    pub(crate) fn predicate(&self) -> impl Fn(&Recipe) -> bool + '_ {
        let needle = self
            .text
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase);
        let needle_has_case = needle.as_deref().is_some_and(|q| {
            q.chars()
                .any(|c| c.is_alphabetic() && c.to_uppercase().any(|u| u != c))
        });

        move |recipe| {
            if let Some(col_id) = self.collection_id {
                if !recipe.collection_ids.contains(&col_id) {
                    return false;
                }
            }
            if let Some(ref q) = needle {
                let matches_str = |haystack: &str| {
                    if !needle_has_case {
                        return haystack.contains(q.as_str());
                    }
                    if haystack.is_ascii() && q.is_ascii() {
                        return haystack
                            .as_bytes()
                            .windows(q.len())
                            .any(|w| w.eq_ignore_ascii_case(q.as_bytes()));
                    }
                    haystack.to_lowercase().contains(q.as_str())
                };
                let in_title = matches_str(&recipe.title);
                let in_subtitle = recipe.subtitle.as_deref().is_some_and(matches_str);
                let in_ingredients = recipe.ingredients.iter().any(|ing| matches_str(&ing.name));
                if !in_title && !in_subtitle && !in_ingredients {
                    return false;
                }
            }
            true
        }
    }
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
        let mut stmt = self
            .conn()
            .prepare_cached("SELECT * FROM recipes WHERE id = ?1")
            .map_err(storage_err)?;
        let mut rows = stmt.query([id.to_string()]).map_err(storage_err)?;
        let Some(row) = rows.next().map_err(storage_err)? else {
            return Ok(None);
        };
        let mut recipe = crate::projection::read_recipe(row)?;
        recipe.collection_ids = self.list_recipe_collection_ids(id)?;
        recipe.ingredients = self.list_recipe_ingredients(id)?;
        recipe.steps = self.list_recipe_steps(id)?;
        Ok(Some(recipe))
    }

    pub fn delete_recipe(&self, id: RecipeId) -> Result<bool, MiseError> {
        let rows = self
            .conn()
            .execute("DELETE FROM recipes WHERE id = ?1", params![id.to_string()])
            .map_err(storage_err)?;
        Ok(rows > 0)
    }

    pub fn search_recipes(&self, query: &RecipeQuery) -> Result<Vec<Recipe>, MiseError> {
        let matches = query.predicate();
        let mut results: Vec<Recipe> = self.library_rows()?.into_iter().filter(matches).collect();
        if results.is_empty() {
            return Ok(results);
        }
        let mut index = std::collections::HashMap::with_capacity(results.len());
        for (i, recipe) in results.iter().enumerate() {
            index.insert(recipe.id.to_string(), i);
        }
        let mut stmt = self
            .conn()
            .prepare_cached(
                "SELECT recipe_id, id, instruction, position, media_id, ingredient_ids_json, suggested_duration_secs
                 FROM cook_steps
                 ORDER BY recipe_id, position ASC, id ASC",
            )
            .map_err(storage_err)?;
        let mut rows = stmt.query([]).map_err(storage_err)?;
        while let Some(row) = rows.next().map_err(storage_err)? {
            let recipe_id = row
                .get_ref(0)
                .map_err(storage_err)?
                .as_str()
                .map_err(storage_err)?;
            let Some(&i) = index.get(recipe_id) else {
                continue;
            };
            let raw_id = row
                .get_ref(1)
                .map_err(storage_err)?
                .as_str()
                .map_err(storage_err)?;
            let raw_media: Option<String> = row.get(4).map_err(storage_err)?;
            let ing_json = row
                .get_ref(5)
                .map_err(storage_err)?
                .as_str()
                .map_err(storage_err)?;
            results[i].steps.push(CookStep {
                id: CookStepId::parse(raw_id).map_err(storage_err)?,
                instruction: row.get(2).map_err(storage_err)?,
                position: row.get(3).map_err(storage_err)?,
                media_id: raw_media.map(MediaId::parse).transpose()?,
                ingredient_ids: serde_json::from_str(ing_json).map_err(storage_err)?,
                suggested_duration_secs: row.get(6).map_err(storage_err)?,
            });
        }
        Ok(results)
    }

    fn replace_recipe_ingredients(
        &self,
        recipe_id: RecipeId,
        ingredients: &[IngredientLine],
    ) -> Result<(), MiseError> {
        let rid = recipe_id.to_string();
        self.conn()
            .prepare_cached("DELETE FROM ingredient_lines WHERE recipe_id = ?1")
            .map_err(storage_err)?
            .execute(params![&rid])
            .map_err(storage_err)?;
        let mut insert = self
            .conn()
            .prepare_cached(
                "INSERT INTO ingredient_lines (
                    id, recipe_id, group_name, name, quantity, unit, note, position
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )
            .map_err(storage_err)?;
        for line in ingredients {
            insert
                .execute(params![
                    line.id.to_string(),
                    &rid,
                    line.group,
                    line.name,
                    line.quantity,
                    line.unit,
                    line.note,
                    line.position,
                ])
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
            .prepare_cached(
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
        let rid = recipe_id.to_string();
        self.conn()
            .prepare_cached("DELETE FROM cook_steps WHERE recipe_id = ?1")
            .map_err(storage_err)?
            .execute(params![&rid])
            .map_err(storage_err)?;
        let mut insert = self
            .conn()
            .prepare_cached(
                "INSERT INTO cook_steps (
                    id, recipe_id, instruction, position, media_id,
                    ingredient_ids_json, suggested_duration_secs
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )
            .map_err(storage_err)?;
        for step in steps {
            let ing_json = serde_json::to_string(&step.ingredient_ids).map_err(storage_err)?;
            insert
                .execute(params![
                    step.id.to_string(),
                    &rid,
                    step.instruction,
                    step.position,
                    step.media_id.as_ref().map(MediaId::as_str),
                    ing_json,
                    step.suggested_duration_secs,
                ])
                .map_err(storage_err)?;
        }
        Ok(())
    }

    fn list_recipe_steps(&self, recipe_id: RecipeId) -> Result<Vec<CookStep>, MiseError> {
        let mut stmt = self
            .conn()
            .prepare_cached(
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
        let rid = recipe_id.to_string();
        self.conn()
            .prepare_cached("DELETE FROM recipe_collections WHERE recipe_id = ?1")
            .map_err(storage_err)?
            .execute(params![&rid])
            .map_err(storage_err)?;
        let mut insert = self
            .conn()
            .prepare_cached(
                "INSERT OR IGNORE INTO recipe_collections (recipe_id, collection_id) VALUES (?1, ?2)",
            )
            .map_err(storage_err)?;
        for col_id in collection_ids {
            insert
                .execute(params![&rid, col_id.to_string()])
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
            .prepare_cached(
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
