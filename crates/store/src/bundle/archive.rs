//! `.mise` `RecipeBundle` export and validated atomic import.

use std::collections::{BTreeMap, BTreeSet};

use mise_core::{
    BUNDLE_SCHEMA_VERSION, CookLog, CookLogId, MediaAsset, MediaId, MiseError,
    RecipeBundleManifest, RecipeId, RecipeOrigin, Visibility,
};

use super::zip_io::{read_zip, write_zip};
use crate::{MediaStore, MiseStore, compute_media_id, storage_err};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BundleImportReport {
    pub imported_recipe_ids: Vec<RecipeId>,
    pub imported_cook_logs: usize,
    pub imported_media_assets: usize,
}

/// Exports `recipe_ids` (optionally with `CookLog`s) and all referenced `MediaAsset` blobs
/// into a self-contained `.mise` ZIP archive.
pub fn export_mise_bundle(
    store: &MiseStore,
    media: &MediaStore,
    recipe_ids: &[RecipeId],
    include_cook_logs: bool,
    exported_at_ms: i64,
) -> Result<Vec<u8>, MiseError> {
    let mut recipes = Vec::new();
    let mut cook_logs = Vec::new();
    let mut media_ids = BTreeSet::new();

    for &rid in recipe_ids {
        let recipe = store
            .get_recipe(rid)?
            .ok_or_else(|| MiseError::NotFound(format!("recipe `{rid}` not found")))?;
        if let Some(ref cover) = recipe.cover_media_id {
            media_ids.insert(cover.clone());
        }
        for step in &recipe.steps {
            if let Some(ref m) = step.media_id {
                media_ids.insert(m.clone());
            }
        }
        if include_cook_logs {
            let logs = store.list_cook_logs(rid)?;
            for log in &logs {
                for m in &log.media_ids {
                    media_ids.insert(m.clone());
                }
            }
            cook_logs.extend(logs);
        }
        recipes.push(recipe);
    }

    let mut media_assets = Vec::new();
    let mut owned_blobs: Vec<(String, Vec<u8>)> = Vec::new();
    for mid in media_ids {
        if let Some(asset) = store.get_media_asset(&mid)? {
            if let Some(bytes) = media.read_blob(&mid)? {
                owned_blobs.push((format!("media/{}", mid.as_str()), bytes));
                media_assets.push(asset);
            }
        }
    }

    let manifest = RecipeBundleManifest {
        schema_version: BUNDLE_SCHEMA_VERSION,
        exported_at_ms,
        recipes,
        cook_logs,
        media_assets,
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest).map_err(storage_err)?;

    let mut entries: Vec<(&str, &[u8])> = Vec::with_capacity(1 + owned_blobs.len());
    entries.push(("manifest.json", &manifest_bytes));
    for (path, bytes) in &owned_blobs {
        entries.push((path.as_str(), bytes.as_slice()));
    }
    write_zip(&entries)
}

/// Validates and imports a `.mise` ZIP archive.
/// Every imported `Recipe` becomes an independently owned copy with `RecipeOrigin::Imported`,
/// and `MediaAsset` blobs are deduplicated by SHA-256. Any validation error aborts before mutation.
pub fn import_mise_bundle(
    store: &MiseStore,
    media: &MediaStore,
    zip_bytes: &[u8],
    source_label: impl Into<String>,
    now_ms: i64,
) -> Result<BundleImportReport, MiseError> {
    let entries = read_zip(zip_bytes)?;
    let manifest_bytes = entries
        .get("manifest.json")
        .ok_or_else(|| MiseError::InvalidInput("missing manifest.json in .mise bundle".into()))?;
    let manifest: RecipeBundleManifest = serde_json::from_slice(manifest_bytes)
        .map_err(|e| MiseError::InvalidInput(format!("invalid bundle manifest: {e}")))?;

    if manifest.schema_version != BUNDLE_SCHEMA_VERSION {
        return Err(MiseError::InvalidInput(format!(
            "unsupported bundle schema_version {}",
            manifest.schema_version
        )));
    }

    // Pre-validate all referenced media blobs before mutating store or media directory.
    let mut verified_media: Vec<(&MediaAsset, &[u8])> = Vec::new();
    for asset in &manifest.media_assets {
        let entry_path = format!("media/{}", asset.id.as_str());
        let blob = entries.get(&entry_path).ok_or_else(|| {
            MiseError::InvalidInput(format!("missing media blob `{entry_path}` in bundle"))
        })?;
        let actual_id: MediaId = compute_media_id(blob);
        if actual_id != asset.id {
            return Err(MiseError::InvalidInput(format!(
                "media checksum mismatch for `{}`",
                asset.id
            )));
        }
        verified_media.push((asset, blob.as_slice()));
    }

    // Commit verified media blobs (deduplicated by SHA-256).
    for (asset, blob) in &verified_media {
        media.put_verified_blob(store, asset, blob)?;
    }

    let source_label = source_label.into();
    let mut id_map: BTreeMap<RecipeId, RecipeId> = BTreeMap::new();
    let mut report = BundleImportReport {
        imported_media_assets: verified_media.len(),
        ..BundleImportReport::default()
    };

    for orig in manifest.recipes {
        let mut copy = orig.fork(None, now_ms);
        copy.visibility = Visibility::Private;
        copy.origin = RecipeOrigin::Imported {
            source_label: source_label.clone(),
        };
        id_map.insert(orig.id, copy.id);
        store.upsert_recipe(&copy)?;
        report.imported_recipe_ids.push(copy.id);
    }

    for log in manifest.cook_logs {
        if let Some(&new_recipe_id) = id_map.get(&log.recipe_id) {
            let new_log = CookLog {
                id: CookLogId::new(),
                recipe_id: new_recipe_id,
                cooked_at_ms: log.cooked_at_ms,
                rating: log.rating,
                notes: log.notes,
                media_ids: log.media_ids,
            };
            store.upsert_cook_log(&new_log)?;
            report.imported_cook_logs += 1;
        }
    }

    Ok(report)
}
