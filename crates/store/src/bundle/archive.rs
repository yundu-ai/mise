//! `.mise` `RecipeBundle` v2 export, deterministic archive packing, and pre-mutation validation.

use std::collections::{BTreeMap, BTreeSet};

use mise_core::{
    BUNDLE_SCHEMA_VERSION, BUNDLE_SCHEMA_VERSION_V1, BundleMetadata, CollectionId,
    ContractValidationReport, MediaAsset, MediaId, MiseError, RecipeBundleManifest, RecipeId,
    validate_bundle_manifest,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::zip_io::{read_zip, write_zip};
use crate::{MediaStore, MiseStore, compute_media_id, storage_err};

/// Detailed offline validation result for a `.mise` ZIP archive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BundleArchiveValidation {
    pub valid: bool,
    pub schema_version: Option<u32>,
    pub recipe_count: usize,
    pub collection_count: usize,
    pub media_asset_count: usize,
    pub manifest_report: Option<ContractValidationReport>,
    pub errors: Vec<String>,
}

/// Exports `recipe_ids` (including referenced `Collection`s, optional `CookLog`s, and `MediaAsset`s)
/// into a self-contained `.mise` v2 ZIP archive.
pub fn export_mise_bundle(
    store: &MiseStore,
    media: &MediaStore,
    recipe_ids: &[RecipeId],
    include_cook_logs: bool,
    exported_at_ms: i64,
) -> Result<Vec<u8>, MiseError> {
    export_mise_bundle_with_meta(
        store,
        media,
        recipe_ids,
        include_cook_logs,
        None,
        exported_at_ms,
    )
}

/// Exports `recipe_ids` into a `.mise` v2 ZIP archive with optional `BundleMetadata`.
pub fn export_mise_bundle_with_meta(
    store: &MiseStore,
    media: &MediaStore,
    recipe_ids: &[RecipeId],
    include_cook_logs: bool,
    bundle_meta: Option<BundleMetadata>,
    exported_at_ms: i64,
) -> Result<Vec<u8>, MiseError> {
    let mut recipes = Vec::new();
    let mut cook_logs = Vec::new();
    let mut collection_ids = BTreeSet::<CollectionId>::new();
    let mut media_ids = BTreeSet::<MediaId>::new();

    for &rid in recipe_ids {
        let recipe = store
            .get_recipe(rid)?
            .ok_or_else(|| MiseError::NotFound(format!("recipe `{rid}` not found")))?;
        for &cid in &recipe.collection_ids {
            collection_ids.insert(cid);
        }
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

    let mut collections = Vec::new();
    for cid in collection_ids {
        if let Some(col) = store.get_collection(cid)? {
            collections.push(col);
        }
    }

    let mut media_assets = Vec::new();
    let mut owned_blobs: BTreeMap<MediaId, Vec<u8>> = BTreeMap::new();
    for mid in media_ids {
        let asset = store
            .get_media_asset(&mid)?
            .ok_or_else(|| MiseError::NotFound(format!("media metadata for {mid}")))?;
        let bytes = media
            .read_blob(&mid)?
            .ok_or_else(|| MiseError::NotFound(format!("local media file for {mid}")))?;
        owned_blobs.insert(mid, bytes);
        media_assets.push(asset);
    }

    let manifest = RecipeBundleManifest {
        schema_version: BUNDLE_SCHEMA_VERSION,
        exported_at_ms,
        bundle_meta,
        collections,
        recipes,
        cook_logs,
        media_assets,
    };
    pack_manifest_to_zip(&manifest, &owned_blobs)
}

/// Packs an explicit `RecipeBundleManifest` v2 + content-addressed blobs into a `.mise` archive,
/// validating the manifest against Draft 2020-12 before encoding.
pub fn pack_manifest_to_zip(
    manifest: &RecipeBundleManifest,
    blobs: &BTreeMap<MediaId, Vec<u8>>,
) -> Result<Vec<u8>, MiseError> {
    if manifest.schema_version == BUNDLE_SCHEMA_VERSION {
        let value = serde_json::to_value(manifest).map_err(storage_err)?;
        let report = validate_bundle_manifest(&value);
        if !report.valid {
            let msg = report
                .errors
                .iter()
                .map(|e| format!("{}: {}", e.instance_path, e.message))
                .collect::<Vec<_>>()
                .join("; ");
            return Err(MiseError::InvalidInput(format!(
                "bundle manifest v2 failed schema validation: {msg}"
            )));
        }
    }

    let manifest_bytes = serde_json::to_vec_pretty(manifest).map_err(storage_err)?;
    let mut named_blobs: Vec<(String, &[u8])> = Vec::with_capacity(manifest.media_assets.len());
    for asset in &manifest.media_assets {
        let bytes = blobs.get(&asset.id).ok_or_else(|| {
            MiseError::InvalidInput(format!("missing blob bytes for media `{}`", asset.id))
        })?;
        let actual = compute_media_id(bytes);
        if actual != asset.id {
            return Err(MiseError::InvalidInput(format!(
                "media checksum mismatch while packing `{}`",
                asset.id
            )));
        }
        named_blobs.push((format!("media/{}", asset.id.as_str()), bytes.as_slice()));
    }

    let mut entries: Vec<(&str, &[u8])> = Vec::with_capacity(1 + named_blobs.len());
    entries.push(("manifest.json", &manifest_bytes));
    for (path, bytes) in &named_blobs {
        entries.push((path.as_str(), bytes));
    }
    write_zip(&entries)
}

/// Validates a `.mise` ZIP archive completely without mutating any store or media directory.
pub fn validate_mise_bundle_bytes(zip_bytes: &[u8]) -> BundleArchiveValidation {
    let entries = match read_zip(zip_bytes) {
        Ok(e) => e,
        Err(err) => {
            return BundleArchiveValidation {
                valid: false,
                schema_version: None,
                recipe_count: 0,
                collection_count: 0,
                media_asset_count: 0,
                manifest_report: None,
                errors: vec![err.to_string()],
            };
        }
    };

    let Some(manifest_bytes) = entries.get("manifest.json") else {
        return BundleArchiveValidation {
            valid: false,
            schema_version: None,
            recipe_count: 0,
            collection_count: 0,
            media_asset_count: 0,
            manifest_report: None,
            errors: vec!["missing manifest.json in .mise bundle".into()],
        };
    };

    let raw_json: Value = match serde_json::from_slice(manifest_bytes) {
        Ok(v) => v,
        Err(err) => {
            return BundleArchiveValidation {
                valid: false,
                schema_version: None,
                recipe_count: 0,
                collection_count: 0,
                media_asset_count: 0,
                manifest_report: None,
                errors: vec![format!("invalid JSON in manifest.json: {err}")],
            };
        }
    };

    let schema_version = raw_json
        .get("schema_version")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok());

    let mut errors = Vec::new();
    let mut manifest_report = None;
    match schema_version {
        Some(BUNDLE_SCHEMA_VERSION) => {
            let report = validate_bundle_manifest(&raw_json);
            if !report.valid {
                for e in &report.errors {
                    errors.push(format!("{}: {}", e.instance_path, e.message));
                }
            }
            manifest_report = Some(report);
        }
        Some(BUNDLE_SCHEMA_VERSION_V1) => {}
        Some(other) => {
            errors.push(format!("unsupported bundle schema_version {other}"));
        }
        None => {
            errors.push("missing or invalid integer schema_version".into());
        }
    }

    let manifest: RecipeBundleManifest = match serde_json::from_value(raw_json) {
        Ok(m) => m,
        Err(err) => {
            errors.push(format!("failed to decode manifest: {err}"));
            return BundleArchiveValidation {
                valid: false,
                schema_version,
                recipe_count: 0,
                collection_count: 0,
                media_asset_count: 0,
                manifest_report,
                errors,
            };
        }
    };

    for asset in &manifest.media_assets {
        let entry_path = format!("media/{}", asset.id.as_str());
        match entries.get(&entry_path) {
            None => errors.push(format!("missing media blob `{entry_path}` in bundle")),
            Some(blob) => {
                let actual = compute_media_id(blob);
                if actual != asset.id {
                    errors.push(format!("media checksum mismatch for `{}`", asset.id));
                }
            }
        }
    }

    BundleArchiveValidation {
        valid: errors.is_empty(),
        schema_version,
        recipe_count: manifest.recipes.len(),
        collection_count: manifest.collections.len(),
        media_asset_count: manifest.media_assets.len(),
        manifest_report,
        errors,
    }
}

pub(super) struct VerifiedBundle {
    pub(super) manifest: RecipeBundleManifest,
    pub(super) media: Vec<(MediaAsset, Vec<u8>)>,
}

pub(super) fn prevalidate_zip_and_manifest(zip_bytes: &[u8]) -> Result<VerifiedBundle, MiseError> {
    let entries = read_zip(zip_bytes)?;
    let manifest_bytes = entries
        .get("manifest.json")
        .ok_or_else(|| MiseError::InvalidInput("missing manifest.json in .mise bundle".into()))?;
    let raw_json: Value = serde_json::from_slice(manifest_bytes)
        .map_err(|e| MiseError::InvalidInput(format!("invalid bundle manifest JSON: {e}")))?;

    let version = raw_json
        .get("schema_version")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .ok_or_else(|| MiseError::InvalidInput("missing integer schema_version".into()))?;

    match version {
        BUNDLE_SCHEMA_VERSION => {
            let report = validate_bundle_manifest(&raw_json);
            if !report.valid {
                let msg = report
                    .errors
                    .iter()
                    .map(|e| format!("{}: {}", e.instance_path, e.message))
                    .collect::<Vec<_>>()
                    .join("; ");
                return Err(MiseError::InvalidInput(format!(
                    "bundle manifest v2 validation failed: {msg}"
                )));
            }
        }
        BUNDLE_SCHEMA_VERSION_V1 => {}
        other => {
            return Err(MiseError::InvalidInput(format!(
                "unsupported bundle schema_version {other}"
            )));
        }
    }

    let manifest: RecipeBundleManifest = serde_json::from_value(raw_json)
        .map_err(|e| MiseError::InvalidInput(format!("invalid bundle manifest: {e}")))?;

    let mut verified_media = Vec::with_capacity(manifest.media_assets.len());
    for asset in &manifest.media_assets {
        let entry_path = format!("media/{}", asset.id.as_str());
        let blob = entries.get(&entry_path).ok_or_else(|| {
            MiseError::InvalidInput(format!("missing media blob `{entry_path}` in bundle"))
        })?;
        let actual_id = compute_media_id(blob);
        if actual_id != asset.id {
            return Err(MiseError::InvalidInput(format!(
                "media checksum mismatch for `{}`",
                asset.id
            )));
        }
        verified_media.push((asset.clone(), blob.clone()));
    }

    Ok(VerifiedBundle {
        manifest,
        media: verified_media,
    })
}
