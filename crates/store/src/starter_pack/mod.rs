//! Copyright-original bilingual built-in `StarterPack` packaged as a valid `.mise` v2 `RecipeBundle`.

mod en;
#[cfg(test)]
mod tests;
mod zh;

use std::collections::BTreeMap;

use mise_core::{
    BUNDLE_SCHEMA_VERSION, BundleMetadata, Collection, CollectionId, MiseError, Recipe,
    RecipeBundleManifest, RecipeOrigin,
};
use mise_i18n::AppLocale;
use serde::{Deserialize, Serialize};

use crate::bundle::{ImportPolicy, import_mise_bundle_with_policy};
use crate::{BundleImportReport, MediaStore, MiseStore, pack_manifest_to_zip};

pub const META_STARTER_PACK_SEEDED: &str = "starter_pack_seeded";
pub const STARTER_PACK_SOURCE_LABEL: &str = "mise.starter_pack";

pub(super) const COL_WEEKNIGHT_ID: &str = "10000000-0000-4000-8000-000000000001";
pub(super) const COL_BRAISE_ID: &str = "10000000-0000-4000-8000-000000000002";
pub(super) const COL_BREAKFAST_ID: &str = "10000000-0000-4000-8000-000000000003";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StarterPackSeedReport {
    pub seeded: bool,
    pub already_initialized: bool,
    pub import_report: Option<BundleImportReport>,
}

/// Builds the copyright-original built-in `StarterPack` in the default `zh-CN` locale.
pub fn build_starter_pack_bundle_bytes() -> Result<Vec<u8>, MiseError> {
    build_starter_pack_bundle_bytes_for(AppLocale::ZhCn)
}

/// Builds the copyright-original built-in `StarterPack` for the requested [`AppLocale`].
///
/// Both locales share identical fixed collection UUIDs and `source_recipe_id` slugs so that
/// reloading in another language detects same-source recipes and emits `RecipeDraft` conflicts.
pub fn build_starter_pack_bundle_bytes_for(locale: AppLocale) -> Result<Vec<u8>, MiseError> {
    let ts = 1_735_000_000_000_i64;
    let (bundle_desc, collections, recipes) = match locale {
        AppLocale::ZhCn => zh::build_pack_contents(ts)?,
        AppLocale::EnUs => en::build_pack_contents(ts)?,
    };

    let manifest = RecipeBundleManifest {
        schema_version: BUNDLE_SCHEMA_VERSION,
        exported_at_ms: ts,
        bundle_meta: Some(BundleMetadata {
            name: "Mise Starter Pack".into(),
            version: Some("2.0.0".into()),
            author: Some("Mise Original Kitchen".into()),
            license: Some("CC0-1.0".into()),
            description: Some(bundle_desc.into()),
            source_url: None,
        }),
        collections,
        recipes,
        cook_logs: Vec::new(),
        media_assets: Vec::new(),
    };

    pack_manifest_to_zip(&manifest, &BTreeMap::new())
}

/// Seeds the built-in `StarterPack` exactly once per store using the default `zh-CN` locale.
pub fn seed_starter_pack_if_needed(
    store: &MiseStore,
    media: &MediaStore,
    now_ms: i64,
) -> Result<StarterPackSeedReport, MiseError> {
    seed_starter_pack_if_needed_for(store, media, AppLocale::ZhCn, now_ms)
}

/// Seeds the built-in `StarterPack` in the resolved `locale` exactly once per store.
///
/// If the user later deletes all starter recipes or switches display language, subsequent
/// launches observe `starter_pack_seeded = "1"` and never overwrite or re-insert them.
pub fn seed_starter_pack_if_needed_for(
    store: &MiseStore,
    media: &MediaStore,
    locale: AppLocale,
    now_ms: i64,
) -> Result<StarterPackSeedReport, MiseError> {
    if store.get_app_meta(META_STARTER_PACK_SEEDED)?.as_deref() == Some("1") {
        return Ok(StarterPackSeedReport {
            seeded: false,
            already_initialized: true,
            import_report: None,
        });
    }

    let bytes = build_starter_pack_bundle_bytes_for(locale)?;
    let report = import_mise_bundle_with_policy(
        store,
        media,
        &bytes,
        STARTER_PACK_SOURCE_LABEL,
        now_ms,
        ImportPolicy::Seed,
    )?;
    store.set_app_meta(META_STARTER_PACK_SEEDED, "1")?;

    Ok(StarterPackSeedReport {
        seeded: true,
        already_initialized: false,
        import_report: Some(report),
    })
}

/// Explicitly reloads the built-in `StarterPack` on user demand in the default `zh-CN` locale.
pub fn reload_starter_pack(
    store: &MiseStore,
    media: &MediaStore,
    now_ms: i64,
) -> Result<BundleImportReport, MiseError> {
    reload_starter_pack_for(store, media, AppLocale::ZhCn, now_ms)
}

/// Explicitly reloads the built-in `StarterPack` for `locale`.
///
/// Any existing same-source recipe with a different content fingerprint (whether locally edited
/// or previously seeded in another language) is emitted as a pending `RecipeDraft` so live
/// user recipes are never silently overwritten.
pub fn reload_starter_pack_for(
    store: &MiseStore,
    media: &MediaStore,
    locale: AppLocale,
    now_ms: i64,
) -> Result<BundleImportReport, MiseError> {
    let bytes = build_starter_pack_bundle_bytes_for(locale)?;
    let report = import_mise_bundle_with_policy(
        store,
        media,
        &bytes,
        STARTER_PACK_SOURCE_LABEL,
        now_ms,
        ImportPolicy::Reload,
    )?;
    store.set_app_meta(META_STARTER_PACK_SEEDED, "1")?;
    Ok(report)
}

/// Parses an optional BCP-47 locale tag into an [`AppLocale`], defaulting to `en-US`.
pub fn parse_starter_pack_locale(raw: Option<&str>) -> AppLocale {
    raw.and_then(AppLocale::from_tag).unwrap_or(AppLocale::EnUs)
}

pub(super) fn fixed_collection(uuid_str: &str, name: &str, ts: i64) -> Collection {
    Collection {
        id: CollectionId::parse(uuid_str).expect("valid static UUID"),
        name: name.to_string(),
        created_at_ms: ts,
        updated_at_ms: ts,
    }
}

pub(super) fn attach_starter_origin(recipe: &mut Recipe, slug: &str) {
    let hash = recipe.content_fingerprint();
    recipe.origin = RecipeOrigin::Imported {
        source_label: STARTER_PACK_SOURCE_LABEL.into(),
        source_recipe_id: Some(slug.into()),
        source_content_hash: Some(hash),
    };
}

// Slots and child positions are persistent across locales. Never reuse a slot.
pub(crate) fn assign_ids(recipe: &mut Recipe, slug: &str) -> Result<(), MiseError> {
    use mise_core::{CookStepId, IngredientLineId, RecipeId};
    let slot = match slug {
        "starter/ginger-scallion-noodles" => 1,
        "starter/miso-citrus-salmon" => 2,
        "starter/braised-beef-daikon" => 3,
        "starter/silky-steamed-egg" => 4,
        _ => return Err(MiseError::Storage("unknown starter recipe".into())),
    };
    let uuid = |kind: u8, index: usize| format!("2000000{kind}-0000-4000-800{slot}-{index:012x}");
    recipe.id = RecipeId::parse(&uuid(0, 0)).map_err(crate::storage_err)?;
    let mut lines = BTreeMap::new();
    for (index, line) in recipe.ingredients.iter_mut().enumerate() {
        let old = line.id;
        line.id = IngredientLineId::parse(&uuid(1, index)).map_err(crate::storage_err)?;
        lines.insert(old, line.id);
    }
    for (index, step) in recipe.steps.iter_mut().enumerate() {
        step.id = CookStepId::parse(&uuid(2, index)).map_err(crate::storage_err)?;
        for id in &mut step.ingredient_ids {
            *id = *lines
                .get(id)
                .ok_or_else(|| MiseError::Storage("missing starter ingredient".into()))?;
        }
    }
    Ok(())
}
