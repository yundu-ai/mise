//! Authoritative Schema.org `Recipe`, `.mise` `RecipeBundle` v2, and `StarterPack` kernel actions.

use std::fs;

use ironside_core::agent::{ActionDescriptor, ActionError, ActionRequest, ActionRisk};
use mise_core::{
    BundleMetadata, CollectionId, ContractKind, Recipe, RecipeDraft, RecipeId, RecipeOrigin,
    recipe_to_schema_org, schema_org_to_recipe, validate_contract_document,
};
use mise_store::{
    export_mise_bundle_with_meta, import_mise_bundle, parse_starter_pack_locale,
    reload_starter_pack_for,
};
use serde_json::{Value, json};

use super::{invalid, object_schema, parse_recipe_id, req_str};
use crate::{MiseKernelApp, map_err};

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        ActionDescriptor::new(
            "mise.validate_recipe_contract",
            "Validate Recipe Contract",
            "Validate a Schema.org Recipe JSON-LD document or .mise v2 manifest against JSON Schema Draft 2020-12",
            ActionRisk::Read,
            object_schema(
                json!({
                    "document": { "type": "object" },
                    "kind": { "type": "string", "enum": ["schema_org_recipe", "bundle_manifest_v2"] }
                }),
                &["document"],
            ),
        ),
        ActionDescriptor::new(
            "mise.import_schema_org",
            "Import Schema.org Recipe",
            "Validate and import a Schema.org Recipe JSON-LD document with Collection mapping and conflict protection",
            ActionRisk::Write,
            object_schema(
                json!({
                    "document": { "type": "object" },
                    "source_label": { "type": "string", "minLength": 1 }
                }),
                &["document"],
            ),
        ),
        ActionDescriptor::new(
            "mise.export_schema_org",
            "Export Schema.org Recipe",
            "Export a stored Recipe and its Collections as a compliant Schema.org Recipe JSON-LD document",
            ActionRisk::Read,
            object_schema(json!({ "recipe_id": { "type": "string" } }), &["recipe_id"]),
        ),
        ActionDescriptor::new(
            "mise.export_recipe_markdown",
            "Export Recipe Markdown",
            "Return one local recipe as Markdown with servings, ingredients, steps and timers",
            ActionRisk::Read,
            object_schema(json!({ "recipe_id": { "type": "string" } }), &["recipe_id"]),
        ),
        ActionDescriptor::new(
            "mise.import_recipe_bundle",
            "Import .mise RecipeBundle",
            "Validate and import a .mise v1/v2 archive from file path or base64 payload with idempotent conflict protection",
            ActionRisk::Write,
            object_schema(
                json!({
                    "bundle_path": { "type": "string", "minLength": 1 },
                    "bundle_base64": { "type": "string", "minLength": 1 },
                    "source_label": { "type": "string", "minLength": 1 }
                }),
                &[],
            ),
        ),
        ActionDescriptor::new(
            "mise.export_recipe_bundle",
            "Export .mise RecipeBundle",
            "Export selected or all Recipes, Collections, NutritionProfiles, MediaAssets, and optional CookLogs to a .mise v2 archive",
            ActionRisk::Read,
            object_schema(
                json!({
                    "recipe_ids": { "type": "array", "items": { "type": "string" } },
                    "include_cook_logs": { "type": "boolean" },
                    "bundle_meta": { "type": "object" },
                    "output_path": { "type": "string", "minLength": 1 }
                }),
                &[],
            ),
        ),
        ActionDescriptor::new(
            "mise.reload_starter_pack",
            "Reload StarterPack",
            "Reload the built-in copyright-original StarterPack idempotently on demand",
            ActionRisk::Write,
            object_schema(
                json!({
                    "locale": { "type": "string", "minLength": 2 }
                }),
                &[],
            ),
        ),
    ]
}

pub(super) fn try_dispatch(
    app: &mut MiseKernelApp,
    request: &ActionRequest,
) -> Option<Result<Value, ActionError>> {
    match request.action.as_str() {
        "mise.validate_recipe_contract" => Some(validate_recipe_contract(&request.params)),
        "mise.import_schema_org" => Some(import_schema_org(app, &request.params)),
        "mise.export_schema_org" => Some(export_schema_org(app, &request.params)),
        "mise.export_recipe_markdown" => Some(export_markdown(app, &request.params)),
        "mise.import_recipe_bundle" => Some(import_recipe_bundle(app, &request.params)),
        "mise.export_recipe_bundle" => Some(export_recipe_bundle(app, &request.params)),
        "mise.reload_starter_pack" => Some(reload_starter_pack_action(app, &request.params)),
        _ => None,
    }
}

fn validate_recipe_contract(params: &Value) -> Result<Value, ActionError> {
    let document = params
        .get("document")
        .filter(|v| v.is_object())
        .ok_or_else(|| invalid("missing object `document`"))?;
    let explicit_kind = match params.get("kind").and_then(Value::as_str) {
        Some("schema_org_recipe") => Some(ContractKind::SchemaOrgRecipe),
        Some("bundle_manifest_v2") => Some(ContractKind::BundleManifestV2),
        Some(other) => return Err(invalid(format!("unknown contract kind `{other}`"))),
        None => None,
    };
    let report = validate_contract_document(document, explicit_kind);
    serde_json::to_value(report).map_err(|e| invalid(e.to_string()))
}

fn import_schema_org(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let document = params
        .get("document")
        .filter(|v| v.is_object())
        .ok_or_else(|| invalid("missing object `document`"))?;
    let source_label = params
        .get("source_label")
        .and_then(Value::as_str)
        .unwrap_or("schema_org");
    let now = app.next_timestamp_ms();
    let parsed = schema_org_to_recipe(document, source_label, now).map_err(map_err)?;

    let mut collection_ids = Vec::new();
    for name in &parsed.collection_names {
        let col = app
            .store
            .ensure_collection_by_name(name, now)
            .map_err(map_err)?;
        if !collection_ids.contains(&col.id) {
            collection_ids.push(col.id);
        }
    }

    let mut incoming = parsed.recipe;
    incoming.collection_ids = collection_ids;

    // Three-state idempotency when external `identifier` matches an existing imported recipe.
    if let Some((lbl, sid)) = incoming.origin.external_source() {
        let lbl = lbl.to_string();
        let sid = sid.to_string();
        let incoming_hash = incoming.content_fingerprint();
        if let Some(existing) = app
            .store
            .find_recipe_by_source(&lbl, &sid)
            .map_err(map_err)?
        {
            if existing.origin.source_content_hash() == Some(incoming_hash.as_str()) {
                return Ok(json!({
                    "outcome": "skipped",
                    "recipe": existing,
                    "collection_names": parsed.collection_names,
                }));
            }
            let proposed =
                merge_imported_recipe(&existing, &incoming, &lbl, &sid, &incoming_hash, now);
            if existing.locally_modified {
                let draft = RecipeDraft::new(
                    Some(existing.id),
                    proposed,
                    format!("schema_org:{lbl}"),
                    format!(
                        "Upstream Schema.org update detected for `{}` while local edits exist",
                        existing.title
                    ),
                    now,
                );
                app.drafts.insert(draft.id, draft.clone());
                return Ok(json!({
                    "outcome": "draft_created",
                    "draft": draft,
                    "recipe": existing,
                }));
            }
            app.store.upsert_recipe(&proposed).map_err(map_err)?;
            return Ok(json!({
                "outcome": "updated",
                "recipe": proposed,
                "collection_names": parsed.collection_names,
            }));
        }
    }

    app.store.upsert_recipe(&incoming).map_err(map_err)?;
    Ok(json!({
        "outcome": "imported",
        "recipe": incoming,
        "collection_names": parsed.collection_names,
        "image_refs": parsed.image_refs,
    }))
}

fn recipe_for_export(app: &MiseKernelApp, params: &Value) -> Result<Recipe, ActionError> {
    let id = parse_recipe_id(req_str(params, "recipe_id")?)?;
    app.store
        .get_recipe(id)
        .map_err(map_err)?
        .ok_or_else(|| ActionError::ExecutionFailed {
            reason: format!("recipe `{id}` not found"),
        })
}

fn export_markdown(app: &MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let recipe = recipe_for_export(app, params)?;
    let markdown = mise_store::export_recipe_markdown(&recipe);
    Ok(json!({ "recipe_id": recipe.id, "markdown": markdown }))
}

fn export_schema_org(app: &MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let recipe = recipe_for_export(app, params)?;
    let collections = app.store.list_collections().map_err(map_err)?;
    let document = recipe_to_schema_org(&recipe, &collections, &[]);
    Ok(json!({ "recipe_id": recipe.id, "document": document }))
}

fn import_recipe_bundle(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let (zip_bytes, default_label) =
        if let Some(path) = params.get("bundle_path").and_then(Value::as_str) {
            let bytes = fs::read(path).map_err(|e| ActionError::ExecutionFailed {
                reason: format!("failed to read bundle `{path}`: {e}"),
            })?;
            (bytes, path.to_string())
        } else if let Some(b64) = params.get("bundle_base64").and_then(Value::as_str) {
            let bytes = decode_base64(b64).map_err(invalid)?;
            (bytes, "inline.mise".to_string())
        } else {
            return Err(invalid("expected either `bundle_path` or `bundle_base64`"));
        };

    let source_label = params
        .get("source_label")
        .and_then(Value::as_str)
        .unwrap_or(&default_label);
    let now = app.next_timestamp_ms();
    let report = import_mise_bundle(&app.store, &app.media, &zip_bytes, source_label, now)
        .map_err(map_err)?;

    for draft in &report.conflict_drafts {
        app.drafts.insert(draft.id, draft.clone());
    }

    Ok(json!({ "report": report }))
}

fn export_recipe_bundle(app: &mut MiseKernelApp, params: &Value) -> Result<Value, ActionError> {
    let recipe_ids: Vec<RecipeId> = match params.get("recipe_ids").and_then(Value::as_array) {
        Some(arr) => {
            let mut ids = Vec::with_capacity(arr.len());
            for v in arr {
                let raw = v
                    .as_str()
                    .ok_or_else(|| invalid("recipe_ids entries must be strings"))?;
                ids.push(parse_recipe_id(raw)?);
            }
            ids
        }
        None => app
            .store
            .search_recipes(&Default::default())
            .map_err(map_err)?
            .into_iter()
            .map(|r| r.id)
            .collect(),
    };

    let include_cook_logs = params
        .get("include_cook_logs")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let bundle_meta: Option<BundleMetadata> = match params.get("bundle_meta") {
        Some(v) if !v.is_null() => {
            Some(serde_json::from_value(v.clone()).map_err(|e| invalid(e.to_string()))?)
        }
        _ => None,
    };

    let now = app.next_timestamp_ms();
    let bytes = export_mise_bundle_with_meta(
        &app.store,
        &app.media,
        &recipe_ids,
        include_cook_logs,
        bundle_meta,
        now,
    )
    .map_err(map_err)?;

    let output_path = params
        .get("output_path")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    if let Some(ref path) = output_path {
        fs::write(path, &bytes).map_err(|e| ActionError::ExecutionFailed {
            reason: format!("failed to write bundle `{path}`: {e}"),
        })?;
    }

    Ok(json!({
        "recipe_count": recipe_ids.len(),
        "byte_len": bytes.len(),
        "output_path": output_path,
        "bundle_base64": encode_base64(&bytes),
    }))
}

fn reload_starter_pack_action(
    app: &mut MiseKernelApp,
    params: &Value,
) -> Result<Value, ActionError> {
    let now = app.next_timestamp_ms();
    let raw_locale = params
        .get("locale")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| app.store.get_app_meta("device_locale").ok().flatten());
    let locale = parse_starter_pack_locale(raw_locale.as_deref());
    let report = reload_starter_pack_for(&app.store, &app.media, locale, now).map_err(map_err)?;
    for draft in &report.conflict_drafts {
        app.drafts.insert(draft.id, draft.clone());
    }
    Ok(json!({ "report": report, "locale": locale.tag() }))
}

fn merge_imported_recipe(
    existing: &Recipe,
    incoming: &Recipe,
    source_label: &str,
    source_recipe_id: &str,
    incoming_hash: &str,
    now: i64,
) -> Recipe {
    let mut updated = incoming.fork(None, now);
    updated.id = existing.id;
    updated.created_at_ms = existing.created_at_ms;
    updated.updated_at_ms = now;
    updated.visibility = existing.visibility;
    updated.locally_modified = false;
    let mut cols: Vec<CollectionId> = existing.collection_ids.clone();
    for &cid in &incoming.collection_ids {
        if !cols.contains(&cid) {
            cols.push(cid);
        }
    }
    updated.collection_ids = cols;
    updated.origin = RecipeOrigin::Imported {
        source_label: source_label.to_string(),
        source_recipe_id: Some(source_recipe_id.to_string()),
        source_content_hash: Some(incoming_hash.to_string()),
    };
    updated
}

pub(crate) fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub(crate) fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let cleaned: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if cleaned.len() % 4 != 0 {
        return Err("invalid base64 length".into());
    }
    let mut out = Vec::with_capacity(cleaned.len() / 4 * 3);
    for chunk in cleaned.chunks(4) {
        let v0 = b64_val(chunk[0])?;
        let v1 = b64_val(chunk[1])?;
        out.push((v0 << 2) | (v1 >> 4));
        if chunk[2] != b'=' {
            let v2 = b64_val(chunk[2])?;
            out.push(((v1 & 0x0F) << 4) | (v2 >> 2));
            if chunk[3] != b'=' {
                let v3 = b64_val(chunk[3])?;
                out.push(((v2 & 0x03) << 6) | v3);
            }
        }
    }
    Ok(out)
}

fn b64_val(byte: u8) -> Result<u8, String> {
    match byte {
        b'A'..=b'Z' => Ok(byte - b'A'),
        b'a'..=b'z' => Ok(byte - b'a' + 26),
        b'0'..=b'9' => Ok(byte - b'0' + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        other => Err(format!("invalid base64 character `{}`", other as char)),
    }
}
