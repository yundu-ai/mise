//! Validated atomic `.mise` v1/v2 import with `Collection` restoration and three-state same-source handling.

use std::collections::BTreeMap;

use mise_core::{
    CollectionId, CookLog, CookLogId, MiseError, Recipe, RecipeDraft, RecipeId, RecipeOrigin,
    Visibility,
};
use serde::{Deserialize, Serialize};

use super::archive::prevalidate_zip_and_manifest;
use crate::{MediaStore, MiseStore, storage_err};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BundleImportReport {
    pub imported_recipe_ids: Vec<RecipeId>,
    pub updated_recipe_ids: Vec<RecipeId>,
    pub skipped_recipe_ids: Vec<RecipeId>,
    pub conflict_drafts: Vec<RecipeDraft>,
    pub imported_collections: usize,
    pub imported_cook_logs: usize,
    pub imported_media_assets: usize,
}

/// Validates and atomically imports a `.mise` v1 or v2 ZIP archive.
///
/// Pre-validates ZIP path safety, CRC-32, Draft 2020-12 manifest contract (for v2), and SHA-256
/// media digests before any mutation. For recipes matching an existing `(source_label, source_recipe_id)`:
/// - unchanged content fingerprint -> idempotent skip;
/// - changed fingerprint & locally unedited -> smooth in-place update;
/// - changed fingerprint & locally edited -> leave live `Recipe` intact and emit a pending `RecipeDraft`.
pub fn import_mise_bundle(
    store: &MiseStore,
    media: &MediaStore,
    zip_bytes: &[u8],
    source_label: impl Into<String>,
    now_ms: i64,
) -> Result<BundleImportReport, MiseError> {
    import_mise_bundle_with_policy(
        store,
        media,
        zip_bytes,
        source_label,
        now_ms,
        ImportPolicy::External,
    )
}

pub(crate) enum ImportPolicy {
    External,
    Seed,
    Reload,
}

/// Same atomic import as [`import_mise_bundle`], optionally routing every hash-mismatched
/// same-source recipe through `RecipeDraft` even when `locally_modified` is still `false`.
pub(crate) fn import_mise_bundle_with_policy(
    store: &MiseStore,
    media: &MediaStore,
    zip_bytes: &[u8],
    source_label: impl Into<String>,
    now_ms: i64,
    policy: ImportPolicy,
) -> Result<BundleImportReport, MiseError> {
    let verified = prevalidate_zip_and_manifest(zip_bytes)?;
    let manifest = verified.manifest;
    let verified_media = verified.media;
    let caller_source_label = source_label.into();

    // Commit verified media blobs first (content-addressed, idempotent by SHA-256).
    for (asset, blob) in &verified_media {
        media.put_verified_blob(store, asset, blob)?;
    }

    store
        .conn()
        .execute_batch("SAVEPOINT import_mise_bundle;")
        .map_err(storage_err)?;

    let exec = (|| -> Result<BundleImportReport, MiseError> {
        let mut report = BundleImportReport {
            imported_media_assets: verified_media.len(),
            ..BundleImportReport::default()
        };

        // 1. Restore Collections deduplicated by name.
        let mut col_id_map: BTreeMap<CollectionId, CollectionId> = BTreeMap::new();
        for col in &manifest.collections {
            let existed = store.find_collection_by_name(&col.name)?.is_some();
            let resolved = store.ensure_collection_by_name(&col.name, now_ms)?;
            if !existed {
                report.imported_collections += 1;
            }
            col_id_map.insert(col.id, resolved.id);
        }

        // 2. Import Recipes with three-state same-source conflict protection.
        let mut recipe_id_map: BTreeMap<RecipeId, RecipeId> = BTreeMap::new();
        for orig in manifest.recipes {
            let mapped_cols: Vec<CollectionId> = orig
                .collection_ids
                .iter()
                .filter_map(|old_cid| col_id_map.get(old_cid).copied())
                .collect();

            let (effective_label, effective_source_id) = match orig.origin.external_source() {
                Some((lbl, sid)) => (lbl.to_string(), sid.to_string()),
                None => (caller_source_label.clone(), orig.id.to_string()),
            };
            let incoming_hash = orig.content_fingerprint();

            if let Some(existing) =
                store.find_recipe_by_source(&effective_label, &effective_source_id)?
            {
                if existing.origin.source_content_hash() == Some(incoming_hash.as_str()) {
                    report.skipped_recipe_ids.push(existing.id);
                    recipe_id_map.insert(orig.id, existing.id);
                    continue;
                }

                if existing.locally_modified || matches!(policy, ImportPolicy::Reload) {
                    let proposed = build_updated_copy(
                        &existing,
                        &orig,
                        &mapped_cols,
                        &effective_label,
                        &effective_source_id,
                        &incoming_hash,
                        now_ms,
                    );
                    let draft = RecipeDraft::new(
                        Some(existing.id),
                        proposed,
                        format!("bundle:{effective_label}"),
                        format!(
                            "Upstream update detected for `{}` while local edits exist",
                            existing.title
                        ),
                        now_ms,
                    );
                    report.conflict_drafts.push(draft);
                    recipe_id_map.insert(orig.id, existing.id);
                    continue;
                }

                let updated = build_updated_copy(
                    &existing,
                    &orig,
                    &mapped_cols,
                    &effective_label,
                    &effective_source_id,
                    &incoming_hash,
                    now_ms,
                );
                store.upsert_recipe(&updated)?;
                report.updated_recipe_ids.push(updated.id);
                recipe_id_map.insert(orig.id, updated.id);
                continue;
            }

            let mut copy = orig.fork(None, now_ms);
            // Only the locally constructed pack may claim reserved identities.
            if !matches!(policy, ImportPolicy::External) {
                crate::starter_pack::assign_ids(&mut copy, &effective_source_id)?;
                if store.get_recipe(copy.id)?.is_some() {
                    return Err(MiseError::Storage(
                        "starter identity already occupied".into(),
                    ));
                }
            }
            copy.visibility = Visibility::Private;
            copy.collection_ids = mapped_cols;
            copy.locally_modified = false;
            copy.origin = RecipeOrigin::Imported {
                source_label: effective_label,
                source_recipe_id: Some(effective_source_id),
                source_content_hash: Some(incoming_hash),
            };
            recipe_id_map.insert(orig.id, copy.id);
            store.upsert_recipe(&copy)?;
            report.imported_recipe_ids.push(copy.id);
        }

        // 3. Import optional CookLogs mapped to newly imported/updated recipes.
        for log in manifest.cook_logs {
            if let Some(&target_recipe_id) = recipe_id_map.get(&log.recipe_id) {
                let is_skipped = report.skipped_recipe_ids.contains(&target_recipe_id);
                if is_skipped {
                    continue;
                }
                let new_log = CookLog {
                    id: CookLogId::new(),
                    recipe_id: target_recipe_id,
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
    })();

    match exec {
        Ok(report) => {
            store
                .conn()
                .execute_batch("RELEASE SAVEPOINT import_mise_bundle;")
                .map_err(storage_err)?;
            Ok(report)
        }
        Err(err) => {
            let _ = store.conn().execute_batch(
                "ROLLBACK TO SAVEPOINT import_mise_bundle; RELEASE SAVEPOINT import_mise_bundle;",
            );
            Err(err)
        }
    }
}

fn build_updated_copy(
    existing: &Recipe,
    incoming: &Recipe,
    mapped_cols: &[CollectionId],
    source_label: &str,
    source_recipe_id: &str,
    incoming_hash: &str,
    now_ms: i64,
) -> Recipe {
    let mut forked = incoming.fork(None, now_ms);
    forked.id = existing.id;
    forked.created_at_ms = existing.created_at_ms;
    forked.updated_at_ms = now_ms;
    forked.visibility = existing.visibility;
    forked.locally_modified = false;

    let mut cols = existing.collection_ids.clone();
    for &cid in mapped_cols {
        if !cols.contains(&cid) {
            cols.push(cid);
        }
    }
    forked.collection_ids = cols;
    forked.origin = RecipeOrigin::Imported {
        source_label: source_label.to_string(),
        source_recipe_id: Some(source_recipe_id.to_string()),
        source_content_hash: Some(incoming_hash.to_string()),
    };
    forked
}
