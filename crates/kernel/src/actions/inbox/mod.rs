//! Typed `RecipeInbox` multi-source capture and embedded `AiProvider` micro-tool actions.
//! Every write proposal lands as a reviewable `RecipeDraft` under ADR-0003.

mod heuristics;
mod parse;
#[cfg(test)]
mod tests;

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use mise_core::{
    InboxSourceKind, InboxStatus, RecipeDraft, RecipeInboxItem, RecipeInboxItemId, RecipeOrigin,
    extract_json_ld_recipe_from_html, schema_org_to_recipe,
};
use serde_json::{Value, json};

use crate::actions::{object_schema, parse_recipe_id, req_str};
use crate::{MiseKernelApp, map_err};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.list_inbox_items",
            "List Recipe Inbox",
            "List captured RecipeInbox items and their parsing status",
            ActionRisk::Read,
            object_schema(json!({}), &[]),
        ),
        ActionDescriptor::new(
            "mise.submit_inbox_item",
            "Submit Recipe Inbox Item",
            "Capture text, public web HTML/JSON-LD, or OCR text into RecipeInbox and stage a RecipeDraft",
            ActionRisk::Write,
            object_schema(
                json!({
                    "source_kind": { "type": "string", "enum": ["text_paste", "share_sheet", "public_url", "photo_ocr"] },
                    "raw_payload": { "type": "string" },
                    "source_url": { "type": "string" }
                }),
                &["source_kind", "raw_payload"],
            ),
        ),
        ActionDescriptor::new(
            "mise.adapt_recipe_with_ai",
            "Adapt Recipe With AI",
            "Propose an adapted RecipeDraft respecting KitchenProfile dietary tags and leftovers",
            ActionRisk::Write,
            object_schema(
                json!({
                    "recipe_id": { "type": "string" },
                    "instruction": { "type": "string" }
                }),
                &["recipe_id", "instruction"],
            ),
        ),
        ActionDescriptor::new(
            "mise.estimate_nutrition_with_ai",
            "Estimate Nutrition With AI",
            "Propose a RecipeDraft with AI-estimated NutritionProfile",
            ActionRisk::Write,
            object_schema(
                json!({
                    "recipe_id": { "type": "string" }
                }),
                &["recipe_id"],
            ),
        ),
        ActionDescriptor::new(
            "mise.propose_weekly_meal_plan",
            "Propose Weekly Meal Plan",
            "Read-only AI suggestion of weekly dinners from the user's own Recipe library",
            ActionRisk::Read,
            object_schema(
                json!({
                    "start_date": { "type": "string" },
                    "days": { "type": "integer", "minimum": 1, "maximum": 7 }
                }),
                &["start_date"],
            ),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    match request.action.as_str() {
        "mise.list_inbox_items" => Some(handle_list(app)),
        "mise.submit_inbox_item" => Some(handle_submit(app, &request.params)),
        "mise.adapt_recipe_with_ai" => Some(handle_adapt(app, &request.params)),
        "mise.estimate_nutrition_with_ai" => Some(handle_nutrition(app, &request.params)),
        "mise.propose_weekly_meal_plan" => Some(handle_propose_plan(app, &request.params)),
        _ => None,
    }
}

fn handle_list(app: &MiseKernelApp) -> Result<Value, ActionError> {
    let items = app.store.list_inbox_items().map_err(map_err)?;
    Ok(json!({ "items": items }))
}

fn handle_submit(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let source_kind = InboxSourceKind::parse(req_str(params, "source_kind")?).map_err(map_err)?;
    let raw_payload = req_str(params, "raw_payload")?.to_string();
    let source_url = params
        .get("source_url")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let now = app.next_timestamp_ms();
    let mut item = RecipeInboxItem {
        id: RecipeInboxItemId::new(),
        source_kind,
        raw_payload: raw_payload.clone(),
        source_url,
        status: InboxStatus::Pending,
        created_at_ms: now,
        updated_at_ms: now,
    };

    // Fast path: deterministic zero-AI-cost Schema.org JSON-LD parsing.
    if let Some(json_ld) = extract_json_ld_recipe_from_html(&raw_payload)
        && let Ok(doc) = serde_json::from_str::<Value>(&json_ld)
        && let Ok(imported) = schema_org_to_recipe(&doc, "recipe-inbox", now)
    {
        let draft = RecipeDraft::new(
            None,
            imported.recipe,
            "recipe-inbox:json-ld",
            "Parsed deterministically from Schema.org JSON-LD",
            now,
        );
        stage(app, &mut item, &draft)?;
        return Ok(json!({
            "inbox_item": item,
            "draft": draft,
            "used_ai": false
        }));
    }

    let profile = app.kitchen_profile();
    let first = raw_payload.trim();
    let bare_url = parse::is_bare_url(first);
    if bare_url {
        if item.source_url.is_none() {
            item.source_url = Some(first.to_owned());
        }
        let mut recipe =
            mise_core::Recipe::new(first, profile.default_servings(), now).map_err(map_err)?;
        recipe.origin = RecipeOrigin::Imported {
            source_label: "recipe-inbox:url".into(),
            source_recipe_id: item.source_url.clone(),
            source_content_hash: None,
        };
        let draft = RecipeDraft::new(None, recipe, "recipe-inbox:manual", "", now);
        stage(app, &mut item, &draft)?;
        return Ok(json!({"inbox_item":item,"draft":draft,"used_ai":false}));
    }

    // Zero-AI deterministic plain-text / social-media / OCR extraction when no AiProvider is attached.
    if app.ai_provider.is_none() {
        let parsed = parse::parse_plain_text_recipe(
            &raw_payload,
            source_kind,
            item.source_url.as_deref(),
            profile.default_servings(),
            now,
        )
        .map_err(map_err)?;
        if item.source_url.is_none()
            && let Some(url) = parsed.extracted_url
        {
            item.source_url = Some(url);
        }
        let (recipe, proposed_by, rationale) = if parsed.structured {
            (
                parsed.recipe,
                "recipe-inbox:text",
                "Parsed deterministically from structured recipe text",
            )
        } else {
            // Unstructured notes without section headers or steps stay strictly source-only
            // (K1 contract: `source_saved` must never fabricate ingredients or steps).
            let mut shell =
                mise_core::Recipe::new(parsed.recipe.title, parsed.recipe.base_servings, now)
                    .map_err(map_err)?;
            shell.origin = parsed.recipe.origin;
            (shell, "recipe-inbox:manual", "")
        };
        let draft = RecipeDraft::new(None, recipe, proposed_by, rationale, now);
        stage(app, &mut item, &draft)?;
        return Ok(json!({"inbox_item":item,"draft":draft,"used_ai":false}));
    }

    // Configured AiProvider path -> RecipeDraft guardrail.
    let ai_result = match app.ai_provider.as_mut() {
        Some(provider) => {
            let name = provider.provider_name().to_string();
            provider
                .extract_recipe_from_text(&raw_payload, &profile, now)
                .map(|r| (r, name))
        }
        None => Err(mise_core::MiseError::PermissionDenied(
            "No AiProvider configured; enable Mise Pro or configure BYOK".into(),
        )),
    };

    match ai_result {
        Ok((recipe, provider_name)) => {
            let draft = RecipeDraft::new(
                None,
                recipe,
                format!("recipe-inbox:{provider_name}"),
                "Extracted from RecipeInbox via embedded AI micro-tool",
                now,
            );
            stage(app, &mut item, &draft)?;
            Ok(json!({
                "inbox_item": item,
                "draft": draft,
                "used_ai": true
            }))
        }
        Err(err) => {
            item.status = InboxStatus::Failed {
                reason: err.to_string(),
            };
            app.store.upsert_inbox_item(&item).map_err(map_err)?;
            Err(map_err(err))
        }
    }
}

fn handle_adapt(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let recipe_id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let instruction = req_str(params, "instruction")?;
    let recipe = app
        .store
        .get_recipe(recipe_id)
        .map_err(map_err)?
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("recipe `{recipe_id}` not found"),
        })?;
    let profile = app.kitchen_profile();
    let now = app.next_timestamp_ms();
    let provider = app
        .ai_provider
        .as_mut()
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: "No AiProvider configured".into(),
        })?;
    let provider_name = provider.provider_name().to_string();
    let adapted = provider
        .adapt_recipe(&recipe, instruction, &profile, now)
        .map_err(map_err)?;
    let draft = RecipeDraft::new(
        Some(recipe_id),
        adapted,
        format!("ai-adapt:{provider_name}"),
        instruction,
        now,
    );
    app.drafts.insert(draft.id, draft.clone());
    Ok(json!({ "draft": draft }))
}

fn handle_nutrition(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let recipe_id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    let mut recipe = app
        .store
        .get_recipe(recipe_id)
        .map_err(map_err)?
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("recipe `{recipe_id}` not found"),
        })?;
    let now = app.next_timestamp_ms();
    let provider = app
        .ai_provider
        .as_mut()
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: "No AiProvider configured".into(),
        })?;
    let provider_name = provider.provider_name().to_string();
    let nutrition = provider.estimate_nutrition(&recipe).map_err(map_err)?;
    recipe.nutrition = Some(nutrition.clone());
    recipe.updated_at_ms = now;
    let draft = RecipeDraft::new(
        Some(recipe_id),
        recipe,
        format!("ai-nutrition:{provider_name}"),
        "Estimated NutritionProfile via AI micro-tool",
        now,
    );
    app.drafts.insert(draft.id, draft.clone());
    Ok(json!({ "draft": draft, "nutrition": nutrition }))
}

fn handle_propose_plan(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let start_date = req_str(params, "start_date")?;
    let days = params.get("days").and_then(Value::as_u64).unwrap_or(5) as u8;
    let recipes = app
        .store
        .search_recipes(&Default::default())
        .map_err(map_err)?;
    let profile = app.kitchen_profile();
    let provider = app
        .ai_provider
        .as_mut()
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: "No AiProvider configured".into(),
        })?;
    let proposals = provider
        .propose_weekly_plan(&recipes, &profile, start_date, days)
        .map_err(map_err)?;
    let items: Vec<Value> = proposals
        .into_iter()
        .map(|(date, slot, recipe_id)| {
            json!({
                "date": date,
                "slot": slot.as_str(),
                "recipe_id": recipe_id,
                "servings": profile.default_servings()
            })
        })
        .collect();
    Ok(json!({ "proposals": items }))
}

fn stage(
    app: &mut MiseKernelApp,
    item: &mut RecipeInboxItem,
    draft: &RecipeDraft,
) -> Result<(), ActionError> {
    item.status = if draft.proposed_by == "recipe-inbox:manual" {
        InboxStatus::SourceSaved { draft_id: draft.id }
    } else {
        InboxStatus::Parsed { draft_id: draft.id }
    };
    let data = serde_json::to_string(draft).map_err(|e| super::invalid(e.to_string()))?;
    app.store
        .atomic(|| {
            app.store.upsert_inbox_item(item)?;
            app.store.set_app_meta(
                &format!("inbox-source/{}", draft.proposed_recipe.id),
                &item.id.to_string(),
            )?;
            app.store
                .set_app_meta(&format!("draft/{}", draft.id), &data)
        })
        .map_err(map_err)?;
    app.drafts.insert(draft.id, draft.clone());
    Ok(())
}
