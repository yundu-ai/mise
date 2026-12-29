//! Approval-gated AI `RecipeDraft` staging, review, accept, and discard actions (ADR-0003).

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use mise_core::{
    CookStep, DraftStatus, IngredientLine, Recipe, RecipeDraft, RecipeDraftId, RecipeOrigin,
};
use serde_json::{Value, json};

use super::{invalid, object_schema, parse_recipe_id, req_str};
use crate::{MiseKernelApp, map_err};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.propose_draft",
            "Propose Recipe Draft",
            "Stage an AI or Agent recipe creation/modification proposal without mutating live recipes",
            ActionRisk::Write,
            object_schema(
                json!({
                    "target_recipe_id": { "type": ["string", "null"] },
                    "title": { "type": "string", "minLength": 1 },
                    "subtitle": { "type": ["string", "null"] },
                    "base_servings": { "type": "number", "exclusiveMinimum": 0 },
                    "ingredients": { "type": "array" },
                    "steps": { "type": "array" },
                    "provider": { "type": "string" },
                    "rationale": { "type": "string" }
                }),
                &["title", "base_servings"],
            ),
        ),
        ActionDescriptor::new(
            "mise.list_drafts",
            "List Recipe Drafts",
            "List staged RecipeDrafts awaiting human confirmation",
            ActionRisk::Read,
            object_schema(json!({}), &[]),
        ),
        ActionDescriptor::new(
            "mise.accept_draft",
            "Accept Recipe Draft",
            "Commit an approved RecipeDraft into the live SQLite recipe library",
            ActionRisk::Write,
            object_schema(
                json!({ "draft_id": { "type": "string" }, "revision":{"type":"object"} }),
                &["draft_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.discard_draft",
            "Discard Recipe Draft",
            "Discard a staged RecipeDraft without modifying live recipes",
            ActionRisk::Write,
            object_schema(json!({ "draft_id": { "type": "string" } }), &["draft_id"]),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    match request.action.as_str() {
        "mise.propose_draft" => Some(propose_draft(app, request)),
        "mise.list_drafts" => Some(list_drafts(app)),
        "mise.accept_draft" => Some(accept_draft(app, &request.params)),
        "mise.discard_draft" => Some(discard_draft(app, &request.params)),
        _ => None,
    }
}

fn propose_draft(app: &mut MiseKernelApp, request: &ActionRequest) -> Result<Value, ActionError> {
    let params = &request.params;
    let target_recipe_id = params
        .get("target_recipe_id")
        .and_then(Value::as_str)
        .map(parse_recipe_id)
        .transpose()?;

    if let Some(target_id) = target_recipe_id {
        if app.store.get_recipe(target_id).map_err(map_err)?.is_none() {
            return Err(ActionError::ExecutionFailed {
                reason: format!("target recipe `{target_id}` not found"),
            });
        }
    }

    let title = req_str(params, "title")?;
    let base_servings = params
        .get("base_servings")
        .and_then(Value::as_f64)
        .ok_or_else(|| invalid("missing numeric `base_servings`"))?;
    let now = app.next_timestamp_ms();

    let mut proposed = Recipe::new(title, base_servings, now).map_err(map_err)?;
    if let Some(target_id) = target_recipe_id {
        proposed.id = target_id;
    }
    if let Some(sub) = params.get("subtitle").and_then(Value::as_str) {
        proposed.subtitle = Some(sub.to_string());
    }
    if let Some(ing_val) = params.get("ingredients") {
        proposed.ingredients = serde_json::from_value::<Vec<IngredientLine>>(ing_val.clone())
            .map_err(|e| invalid(e.to_string()))?;
    }
    if let Some(step_val) = params.get("steps") {
        proposed.steps = serde_json::from_value::<Vec<CookStep>>(step_val.clone())
            .map_err(|e| invalid(e.to_string()))?;
    }
    let provider = params
        .get("provider")
        .and_then(Value::as_str)
        .unwrap_or(&request.actor.id);
    if target_recipe_id.is_none() {
        proposed.origin = RecipeOrigin::AiGenerated {
            provider: provider.to_string(),
        };
    }

    let rationale = params
        .get("rationale")
        .and_then(Value::as_str)
        .unwrap_or("");
    let draft = RecipeDraft::new(
        target_recipe_id,
        proposed,
        request.actor.id.clone(),
        rationale,
        now,
    );
    app.drafts.insert(draft.id, draft.clone());
    Ok(json!({ "draft": draft }))
}

fn list_drafts(app: &MiseKernelApp) -> Result<Value, ActionError> {
    let pending: Vec<_> = app
        .drafts
        .values()
        .filter(|d| d.status == DraftStatus::Pending)
        .cloned()
        .collect();
    Ok(json!({ "drafts": pending, "count": pending.len() }))
}

fn accept_draft(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id =
        RecipeDraftId::parse(req_str(params, "draft_id")?).map_err(|e| invalid(e.to_string()))?;
    let now = app.next_timestamp_ms();

    let draft = app
        .drafts
        .get_mut(&id)
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("draft `{id}` not found"),
        })?;
    if draft.status != DraftStatus::Pending {
        return Err(ActionError::ExecutionFailed {
            reason: format!("draft `{id}` is not pending"),
        });
    }

    let mut recipe = draft.proposed_recipe.clone();
    if let Some(revision) = params.get("revision") {
        recipe.title = req_str(revision, "title")?.trim().to_owned();
        recipe.base_servings = revision["base_servings"].as_f64().unwrap_or_default();
        if recipe.title.is_empty() || recipe.base_servings <= 0.0 {
            return Err(invalid("invalid draft"));
        }
        recipe.subtitle = revision["subtitle"].as_str().map(str::to_owned);
        recipe.visibility =
            mise_core::Visibility::parse(req_str(revision, "visibility")?).map_err(map_err)?;
        super::recipes::apply_content(&mut recipe, revision)?;
    }
    recipe.updated_at_ms = now;
    if let Some(target_id) = draft.target_recipe_id {
        let existing = app
            .store
            .get_recipe(target_id)
            .map_err(map_err)?
            .ok_or_else(|| ActionError::ExecutionFailed {
                reason: format!("target recipe `{target_id}` no longer exists"),
            })?;
        recipe.created_at_ms = existing.created_at_ms;
        if matches!(recipe.origin, RecipeOrigin::Imported { .. })
            && recipe.origin.source_content_hash().is_some()
        {
            recipe.locally_modified = false;
        } else {
            recipe.origin = existing.origin;
            recipe.locally_modified = true;
        }
        if recipe.collection_ids.is_empty() {
            recipe.collection_ids = existing.collection_ids;
        }
        if recipe.cover_media_id.is_none() {
            recipe.cover_media_id = existing.cover_media_id;
        }
        if recipe.nutrition.is_none() {
            recipe.nutrition = existing.nutrition;
        }
        recipe.visibility = existing.visibility;
    }

    app.store
        .atomic(|| {
            app.store
                .record_recipe_snapshot(&recipe, &mut app.hlc_clock, now)?;
            if app
                .store
                .list_meal_plan_range(None, None)?
                .iter()
                .any(|e| e.recipe_id == recipe.id)
            {
                super::shopping::rebuild(&app.store, &mut app.hlc_clock, now, None, None)?;
            }
            app.store.set_app_meta(&format!("draft/{id}"), "")
        })
        .map_err(map_err)?;
    draft.status = DraftStatus::Accepted;
    Ok(json!({ "draft_id": id, "recipe": recipe }))
}

fn discard_draft(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let id =
        RecipeDraftId::parse(req_str(params, "draft_id")?).map_err(|e| invalid(e.to_string()))?;
    let draft = app
        .drafts
        .get_mut(&id)
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("draft `{id}` not found"),
        })?;
    if draft.status != DraftStatus::Pending {
        return Err(ActionError::ExecutionFailed {
            reason: format!("draft `{id}` is not pending"),
        });
    }
    app.store
        .set_app_meta(&format!("draft/{id}"), "")
        .map_err(map_err)?;
    draft.status = DraftStatus::Discarded;
    Ok(json!({ "draft_id": id, "status": "discarded" }))
}
