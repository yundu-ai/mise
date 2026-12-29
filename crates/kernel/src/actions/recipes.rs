//! Recipe, Collection, scaling, and Copy-on-Write Fork actions.

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use mise_core::{Collection, CollectionId, CookStep, IngredientLine, Recipe, Visibility};
use serde_json::{Value, json};

use super::{invalid, object_schema, parse_recipe_id, req_str};
use crate::{MiseKernelApp, map_err};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.create_recipe",
            "Create Recipe",
            "Create a new independently owned Recipe in the personal library",
            ActionRisk::Write,
            object_schema(
                json!({
                    "title": { "type": "string", "minLength": 1 },
                    "ingredients": {"type":"array"},
                    "steps": {"type":"array"},
                    "subtitle": { "type": ["string","null"] },
                    "base_servings": { "type": "number", "exclusiveMinimum": 0 },
                    "visibility": { "type": "string", "enum": ["private", "unlisted", "public"] },
                    "collection_ids": { "type": "array", "items": { "type": "string" } }
                }),
                &["title", "base_servings"],
            ),
        ),
        ActionDescriptor::new(
            "mise.update_recipe",
            "Update Recipe",
            "Update metadata fields of an existing Recipe",
            ActionRisk::Write,
            object_schema(
                json!({
                    "recipe_id": { "type": "string" },
                    "title": { "type": "string", "minLength": 1 },
                    "ingredients": {"type":"array"},
                    "steps": {"type":"array"},
                    "subtitle": { "type": ["string","null"] },
                    "base_servings": { "type": "number", "exclusiveMinimum": 0 },
                    "visibility": { "type": "string", "enum": ["private", "unlisted", "public"] }
                }),
                &["recipe_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.delete_recipe",
            "Delete Recipe",
            "Delete a Recipe from the personal library",
            ActionRisk::Destructive,
            object_schema(json!({ "recipe_id": { "type": "string" } }), &["recipe_id"]),
        ),
        ActionDescriptor::new(
            "mise.create_collection",
            "Create Collection",
            "Create a new Collection for grouping Recipes",
            ActionRisk::Write,
            object_schema(
                json!({ "name": { "type": "string", "minLength": 1 } }),
                &["name"],
            ),
        ),
        ActionDescriptor::new(
            "mise.assign_collection",
            "Assign Recipe to Collection",
            "Add a Recipe to a Collection (many-to-many)",
            ActionRisk::Write,
            object_schema(
                json!({
                    "recipe_id": { "type": "string" },
                    "collection_id": { "type": "string" }
                }),
                &["recipe_id", "collection_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.search_recipes",
            "Search Recipes",
            "Filter library Recipes offline by query text and optional Collection",
            ActionRisk::Read,
            object_schema(
                json!({
                    "text": { "type": ["string", "null"] },
                    "collection_id": { "type": ["string", "null"] }
                }),
                &[],
            ),
        ),
        ActionDescriptor::new(
            "mise.set_recipe_content",
            "Set Recipe Content",
            "Replace or reorder IngredientLines and CookSteps on a Recipe",
            ActionRisk::Write,
            object_schema(
                json!({
                    "recipe_id": { "type": "string" },
                    "ingredients": { "type": "array" },
                    "steps": { "type": "array" }
                }),
                &["recipe_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.scale_recipe",
            "Scale Recipe Ingredients",
            "Compute scaled IngredientLines for target servings without mutating the Recipe",
            ActionRisk::Read,
            object_schema(
                json!({
                    "recipe_id": { "type": "string" },
                    "target_servings": { "type": "number", "exclusiveMinimum": 0 }
                }),
                &["recipe_id", "target_servings"],
            ),
        ),
        ActionDescriptor::new(
            "mise.fork_recipe",
            "Fork Recipe",
            "Create an independent Copy-on-Write Recipe copy preserving RecipeOrigin provenance",
            ActionRisk::Write,
            object_schema(
                json!({
                    "recipe_id": { "type": "string" },
                    "source_author": { "type": ["string", "null"] }
                }),
                &["recipe_id"],
            ),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    match request.action.as_str() {
        "mise.create_recipe" => Some(create_recipe(app, &request.params)),
        "mise.update_recipe" => Some(update_recipe(app, &request.params)),
        "mise.delete_recipe" => Some(delete_recipe(app, &request.params)),
        "mise.create_collection" => Some(create_collection(app, &request.params)),
        "mise.assign_collection" => Some(assign_collection(app, &request.params)),
        "mise.search_recipes" => Some(search_recipes(app, &request.params)),
        "mise.set_recipe_content" => Some(set_recipe_content(app, &request.params)),
        "mise.scale_recipe" => Some(scale_recipe(app, &request.params)),
        "mise.fork_recipe" => Some(fork_recipe(app, &request.params)),
        _ => None,
    }
}

fn create_recipe(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let title = req_str(params, "title")?;
    let base_servings = params
        .get("base_servings")
        .and_then(Value::as_f64)
        .ok_or_else(|| invalid("missing numeric `base_servings`"))?;
    let now = app.next_timestamp_ms();
    let mut recipe = Recipe::new(title, base_servings, now).map_err(map_err)?;

    if let Some(sub) = params.get("subtitle").and_then(Value::as_str) {
        recipe.subtitle = Some(sub.to_string());
    }
    if let Some(vis) = params.get("visibility").and_then(Value::as_str) {
        recipe.visibility = Visibility::parse(vis).map_err(map_err)?;
    }
    if let Some(arr) = params.get("collection_ids").and_then(Value::as_array) {
        for item in arr {
            let raw = item
                .as_str()
                .ok_or_else(|| invalid("collection_ids entries must be strings"))?;
            let id = CollectionId::parse(raw).map_err(|e| invalid(e.to_string()))?;
            recipe.collection_ids.push(id);
        }
    }

    apply_content(&mut recipe, params)?;
    persist(app, &recipe)?;
    Ok(json!({ "recipe": recipe }))
}

fn update_recipe(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let mut recipe =
        app.store
            .get_recipe(id)
            .map_err(map_err)?
            .ok_or_else(|| ActionError::ExecutionFailed {
                reason: format!("recipe `{id}` not found"),
            })?;

    if let Some(title) = params.get("title").and_then(Value::as_str) {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(invalid("recipe title must not be empty"));
        }
        recipe.title = trimmed.to_string();
    }
    if let Some(sub) = params.get("subtitle") {
        recipe.subtitle = sub.as_str().map(ToOwned::to_owned);
    }
    if let Some(servings) = params.get("base_servings").and_then(Value::as_f64) {
        if !servings.is_finite() || servings <= 0.0 {
            return Err(invalid("base_servings must be positive"));
        }
        recipe.base_servings = servings;
    }
    if let Some(vis) = params.get("visibility").and_then(Value::as_str) {
        recipe.visibility = Visibility::parse(vis).map_err(map_err)?;
    }
    recipe.locally_modified = true;
    recipe.updated_at_ms = app.next_timestamp_ms();
    apply_content(&mut recipe, params)?;
    persist(app, &recipe)?;
    Ok(json!({ "recipe": recipe }))
}

fn delete_recipe(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let now = app.next_timestamp_ms();
    let deleted = app
        .store
        .atomic(|| {
            if app.store.get_recipe(id)?.is_none() {
                return Ok(false);
            }
            for e in app
                .store
                .list_meal_plan_range(None, None)?
                .iter()
                .filter(|e| e.recipe_id == id)
            {
                app.store
                    .record_meal_plan_tombstone(e.id, &mut app.hlc_clock, now)?;
            }
            app.store
                .record_recipe_field(id, "deleted", "true".into(), &mut app.hlc_clock, now)?;
            super::shopping::rebuild(&app.store, &mut app.hlc_clock, now, None, None)?;
            Ok(true)
        })
        .map_err(map_err)?;
    Ok(json!({ "deleted": deleted, "recipe_id": id }))
}

fn create_collection(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let name = req_str(params, "name")?;
    let now = app.next_timestamp_ms();
    let collection = Collection::new(name, now).map_err(map_err)?;
    app.store.upsert_collection(&collection).map_err(map_err)?;
    Ok(json!({ "collection": collection }))
}

fn assign_collection(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let recipe_id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let collection_id = CollectionId::parse(req_str(params, "collection_id")?)
        .map_err(|e| invalid(e.to_string()))?;
    app.store
        .assign_recipe_to_collection(recipe_id, collection_id)
        .map_err(map_err)?;
    Ok(json!({ "recipe_id": recipe_id, "collection_id": collection_id }))
}

fn search_recipes(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    if let Some(v) = params.get("text") {
        app.active_search_text = v.as_str().map(ToOwned::to_owned);
    }
    if let Some(v) = params.get("collection_id") {
        app.active_collection_filter = match v.as_str() {
            Some(raw) => Some(CollectionId::parse(raw).map_err(|e| invalid(e.to_string()))?),
            None => None,
        };
    }
    let matches = app
        .store
        .search_recipes(&app.active_query())
        .map_err(map_err)?;
    let summaries: Vec<_> = matches.iter().map(Recipe::summary).collect();
    Ok(json!({ "recipes": summaries, "count": summaries.len() }))
}

fn set_recipe_content(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let mut recipe =
        app.store
            .get_recipe(id)
            .map_err(map_err)?
            .ok_or_else(|| ActionError::ExecutionFailed {
                reason: format!("recipe `{id}` not found"),
            })?;

    recipe.locally_modified = true;
    recipe.updated_at_ms = app.next_timestamp_ms();
    apply_content(&mut recipe, params)?;
    persist(app, &recipe)?;
    Ok(json!({ "recipe": recipe }))
}

fn scale_recipe(app: &MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let target_servings = params
        .get("target_servings")
        .and_then(Value::as_f64)
        .ok_or_else(|| invalid("missing numeric `target_servings`"))?;
    let recipe =
        app.store
            .get_recipe(id)
            .map_err(map_err)?
            .ok_or_else(|| ActionError::ExecutionFailed {
                reason: format!("recipe `{id}` not found"),
            })?;
    let scaled = recipe
        .scaled_ingredients(target_servings)
        .map_err(map_err)?;
    Ok(json!({
        "recipe_id": id,
        "base_servings": recipe.base_servings,
        "target_servings": target_servings,
        "ingredients": scaled,
    }))
}

fn fork_recipe(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let source_author = params
        .get("source_author")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let original =
        app.store
            .get_recipe(id)
            .map_err(map_err)?
            .ok_or_else(|| ActionError::ExecutionFailed {
                reason: format!("recipe `{id}` not found"),
            })?;
    let now = app.next_timestamp_ms();
    let forked = original.fork(source_author, now);
    app.store.upsert_recipe(&forked).map_err(map_err)?;
    Ok(json!({ "recipe": forked }))
}

pub(super) fn apply_content(recipe: &mut Recipe, params: &Value) -> Result<(), ActionError> {
    if let Some(ing_val) = params.get("ingredients") {
        let ingredients: Vec<IngredientLine> =
            serde_json::from_value(ing_val.clone()).map_err(|e| invalid(e.to_string()))?;
        recipe.ingredients = ingredients;
    }
    if let Some(step_val) = params.get("steps") {
        let steps: Vec<CookStep> =
            serde_json::from_value(step_val.clone()).map_err(|e| invalid(e.to_string()))?;
        recipe.steps = steps;
    }

    if recipe
        .ingredients
        .iter()
        .any(|v| v.name.trim().is_empty() || v.quantity.is_some_and(|n| !n.is_finite() || n <= 0.0))
        || recipe
            .steps
            .iter()
            .any(|v| v.instruction.trim().is_empty() || v.suggested_duration_secs == Some(0))
    {
        return Err(invalid("invalid ingredient or cooking step"));
    }
    Ok(())
}

fn persist(app: &mut MiseKernelApp, recipe: &Recipe) -> Result<(), ActionError> {
    let now = recipe.updated_at_ms;
    app.store
        .atomic(|| {
            app.store
                .record_recipe_snapshot(recipe, &mut app.hlc_clock, now)?;
            if app
                .store
                .list_meal_plan_range(None, None)?
                .iter()
                .any(|e| e.recipe_id == recipe.id)
            {
                super::shopping::rebuild(&app.store, &mut app.hlc_clock, now, None, None)?;
            }
            Ok(())
        })
        .map_err(map_err)
}
