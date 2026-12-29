//! Read only fields exposed by recipe nodes in the Ironside semantic tree.

use crate::{MiseStore, RecipeQuery, storage_err};
use mise_core::MiseError;

impl MiseStore {
    pub fn recipe_labels(
        &self,
        query: &RecipeQuery,
    ) -> Result<Vec<(String, String, f64)>, MiseError> {
        if query.text.is_some() || query.collection_id.is_some() {
            return self.search_recipes(query).map(|recipes| {
                recipes
                    .into_iter()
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
