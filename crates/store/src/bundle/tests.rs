use std::collections::BTreeMap;

use mise_core::{
    BUNDLE_SCHEMA_VERSION, BUNDLE_SCHEMA_VERSION_V1, BundleMetadata, Collection, CookLog, CookStep,
    DraftStatus, HlcClock, InMemorySyncTransport, IngredientLine, NutritionProfile, Recipe,
    RecipeBundleManifest, RecipeOrigin,
};
use tempfile::tempdir;

use super::zip_io::write_zip;
use super::{
    export_mise_bundle_with_meta, export_recipe_markdown, import_mise_bundle,
    import_recipe_markdown, pack_manifest_to_zip, validate_mise_bundle_bytes,
};
use crate::{
    MediaStore, MiseStore, build_starter_pack_bundle_bytes, reload_starter_pack,
    seed_starter_pack_if_needed,
};

fn sample_png() -> Vec<u8> {
    let img = image::RgbImage::from_pixel(40, 40, image::Rgb([220, 140, 60]));
    let mut cur = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut cur, image::ImageFormat::Png)
        .unwrap();
    cur.into_inner()
}

#[test]
fn mise_bundle_v2_round_trip_restores_collections_nutrition_media_and_rejects_bad_zips() {
    let dir_src = tempdir().unwrap();
    let dir_dst = tempdir().unwrap();
    let src_store = MiseStore::open(dir_src.path().join("src.db")).unwrap();
    let src_media = MediaStore::open(dir_src.path().join("media")).unwrap();
    let dst_store = MiseStore::open(dir_dst.path().join("dst.db")).unwrap();
    let dst_media = MediaStore::open(dir_dst.path().join("media")).unwrap();

    let asset = src_media
        .ingest_image(&src_store, &sample_png(), 1_000)
        .unwrap();
    let col = Collection::new("Patisserie", 1_000).unwrap();
    src_store.upsert_collection(&col).unwrap();

    let mut recipe = Recipe::new("Matcha Basque Cheesecake", 6.0, 1_000).unwrap();
    recipe.cover_media_id = Some(asset.id.clone());
    recipe.collection_ids.push(col.id);
    recipe.prep_duration_secs = Some(900);
    recipe.cook_duration_secs = Some(1_500);
    recipe.total_duration_secs = Some(2_400);
    recipe.nutrition = Some(NutritionProfile {
        serving_size: Some("1 slice".into()),
        calories_kcal: Some(380.0),
        protein_g: Some(8.5),
        fat_g: Some(26.0),
        carbohydrate_g: Some(29.0),
        sodium_mg: Some(210.0),
    });
    recipe.ingredients = vec![
        IngredientLine::new("Cream Cheese", 1024.0)
            .unwrap()
            .with_group("Batter")
            .with_amount(450.0, "g")
            .unwrap(),
        IngredientLine::new("Vanilla", 2048.0)
            .unwrap()
            .with_group("Batter")
            .with_note("少许"),
    ];
    recipe.steps = vec![
        CookStep::new("Bake at 220C until deeply caramelized", 1024.0)
            .unwrap()
            .with_duration_secs(1500)
            .unwrap(),
    ];
    src_store.upsert_recipe(&recipe).unwrap();

    let log = CookLog::new(
        recipe.id,
        1_500,
        Some(5),
        "Custard center set overnight",
        vec![asset.id.clone()],
    )
    .unwrap();
    src_store.upsert_cook_log(&log).unwrap();

    let meta = BundleMetadata {
        name: "Friend Patisserie Pack".into(),
        version: Some("1.0.0".into()),
        author: Some("Chef".into()),
        license: Some("CC-BY-4.0".into()),
        description: None,
        source_url: None,
    };
    let bundle_bytes = export_mise_bundle_with_meta(
        &src_store,
        &src_media,
        &[recipe.id],
        true,
        Some(meta),
        2_000,
    )
    .unwrap();

    let check = validate_mise_bundle_bytes(&bundle_bytes);
    assert!(
        check.valid,
        "exported v2 bundle must validate: {:?}",
        check.errors
    );
    assert_eq!(check.schema_version, Some(BUNDLE_SCHEMA_VERSION));
    assert_eq!(check.collection_count, 1);

    let report =
        import_mise_bundle(&dst_store, &dst_media, &bundle_bytes, "friend.mise", 3_000).unwrap();
    assert_eq!(report.imported_recipe_ids.len(), 1);
    assert_eq!(report.imported_collections, 1);
    assert_eq!(report.imported_cook_logs, 1);
    assert_eq!(report.imported_media_assets, 1);

    let imported_id = report.imported_recipe_ids[0];
    assert_ne!(imported_id, recipe.id);
    let imported = dst_store.get_recipe(imported_id).unwrap().unwrap();
    assert_eq!(imported.title, "Matcha Basque Cheesecake");
    assert_eq!(imported.nutrition, recipe.nutrition);
    assert_eq!(imported.prep_duration_secs, Some(900));
    assert_eq!(imported.collection_ids.len(), 1);
    assert_eq!(
        dst_store
            .get_collection(imported.collection_ids[0])
            .unwrap()
            .unwrap()
            .name,
        "Patisserie"
    );
    assert!(matches!(
        imported.origin,
        RecipeOrigin::Imported {
            ref source_label,
            source_recipe_id: Some(_),
            source_content_hash: Some(_),
        } if source_label == "friend.mise"
    ));
    assert!(dst_media.read_blob(&asset.id).unwrap().is_some());

    // Malicious path traversal archive must be rejected before mutating dst_store.
    let mut bad_zip = write_zip(&[("manifest.json", b"{}")]).unwrap();
    let needle = b"manifest.json";
    let replacement = b"../evil.jsonl";
    for i in 0..=bad_zip.len() - needle.len() {
        if &bad_zip[i..i + needle.len()] == needle {
            bad_zip[i..i + needle.len()].copy_from_slice(replacement);
        }
    }
    assert!(import_mise_bundle(&dst_store, &dst_media, &bad_zip, "evil.mise", 4_000).is_err());

    // Corrupted CRC-32 archive must be rejected before mutating dst_store.
    let mut bad_crc = bundle_bytes.clone();
    if let Some(byte) = bad_crc.get_mut(16) {
        *byte ^= 0xFF;
    }
    assert!(import_mise_bundle(&dst_store, &dst_media, &bad_crc, "crc.mise", 4_100).is_err());

    // SHA-256 media mismatch inside valid ZIP must be rejected before mutating dst_store.
    let tampered_blob = b"not-the-original-image-bytes".to_vec();
    let manifest_entries = super::zip_io::read_zip(&bundle_bytes).unwrap();
    let manifest_raw = manifest_entries.get("manifest.json").unwrap();
    let media_path = format!("media/{}", asset.id.as_str());
    let tampered_zip = write_zip(&[
        ("manifest.json", manifest_raw.as_slice()),
        (media_path.as_str(), tampered_blob.as_slice()),
    ])
    .unwrap();
    assert!(import_mise_bundle(&dst_store, &dst_media, &tampered_zip, "sha.mise", 4_200).is_err());

    assert_eq!(
        dst_store.search_recipes(&Default::default()).unwrap().len(),
        1
    );
}

#[test]
fn mise_bundle_v1_backward_compat_and_three_state_same_source_import() {
    let dir = tempdir().unwrap();
    let store = MiseStore::open(dir.path().join("mise.db")).unwrap();
    let media = MediaStore::open(dir.path().join("media")).unwrap();

    // 1. Backward-compatible v1 bundle read (no collections or bundle_meta).
    let mut v1_recipe = Recipe::new("Legacy Omelette", 1.0, 1_000).unwrap();
    v1_recipe.origin = RecipeOrigin::Imported {
        source_label: "upstream.pack".into(),
        source_recipe_id: Some("omelette-01".into()),
        source_content_hash: Some(v1_recipe.content_fingerprint()),
    };
    let v1_manifest = serde_json::json!({
        "schema_version": BUNDLE_SCHEMA_VERSION_V1,
        "exported_at_ms": 1_000,
        "recipes": [v1_recipe],
        "cook_logs": [],
        "media_assets": []
    });
    let v1_bytes = write_zip(&[(
        "manifest.json",
        serde_json::to_vec(&v1_manifest).unwrap().as_slice(),
    )])
    .unwrap();

    let r1 = import_mise_bundle(&store, &media, &v1_bytes, "upstream.pack", 2_000).unwrap();
    assert_eq!(r1.imported_recipe_ids.len(), 1);
    let live_id = r1.imported_recipe_ids[0];

    // 2. State A: re-importing identical content -> idempotent skip.
    let r2 = import_mise_bundle(&store, &media, &v1_bytes, "upstream.pack", 2_100).unwrap();
    assert!(r2.imported_recipe_ids.is_empty());
    assert!(r2.updated_recipe_ids.is_empty());
    assert_eq!(r2.skipped_recipe_ids, vec![live_id]);
    assert!(r2.conflict_drafts.is_empty());

    // 3. State B: upstream updated & locally unedited -> smooth in-place update.
    let col = Collection::new("Breakfast", 3_000).unwrap();
    let mut v2_recipe = Recipe::new("Legacy Omelette (V2)", 2.0, 3_000).unwrap();
    v2_recipe.collection_ids = vec![col.id];
    v2_recipe.prep_duration_secs = Some(300);
    v2_recipe.origin = RecipeOrigin::Imported {
        source_label: "upstream.pack".into(),
        source_recipe_id: Some("omelette-01".into()),
        source_content_hash: None,
    };
    let v2_manifest = RecipeBundleManifest {
        schema_version: BUNDLE_SCHEMA_VERSION,
        exported_at_ms: 3_000,
        bundle_meta: None,
        collections: vec![col],
        recipes: vec![v2_recipe.clone()],
        cook_logs: Vec::new(),
        media_assets: Vec::new(),
    };
    let v2_bytes = pack_manifest_to_zip(&v2_manifest, &BTreeMap::new()).unwrap();

    let r3 = import_mise_bundle(&store, &media, &v2_bytes, "upstream.pack", 3_100).unwrap();
    assert_eq!(r3.updated_recipe_ids, vec![live_id]);
    assert!(r3.conflict_drafts.is_empty());
    let updated = store.get_recipe(live_id).unwrap().unwrap();
    assert_eq!(updated.title, "Legacy Omelette (V2)");
    assert_eq!(updated.base_servings, 2.0);
    assert_eq!(updated.collection_ids.len(), 1);

    // 4. State C: mark local copy as edited, then import upstream v3 -> pending RecipeDraft, live Recipe untouched!
    let mut edited = updated.clone();
    edited.title = "My Private Omelette Tweaks".into();
    edited.locally_modified = true;
    store.upsert_recipe(&edited).unwrap();

    let mut v3_recipe = v2_recipe;
    v3_recipe.title = "Upstream Omelette V3".into();
    v3_recipe.base_servings = 3.0;
    let v3_manifest = RecipeBundleManifest {
        schema_version: BUNDLE_SCHEMA_VERSION,
        exported_at_ms: 4_000,
        bundle_meta: None,
        collections: Vec::new(),
        recipes: vec![v3_recipe],
        cook_logs: Vec::new(),
        media_assets: Vec::new(),
    };
    let v3_bytes = pack_manifest_to_zip(&v3_manifest, &BTreeMap::new()).unwrap();

    let r4 = import_mise_bundle(&store, &media, &v3_bytes, "upstream.pack", 4_100).unwrap();
    assert!(r4.imported_recipe_ids.is_empty());
    assert!(r4.updated_recipe_ids.is_empty());
    assert_eq!(r4.conflict_drafts.len(), 1);
    assert_eq!(r4.conflict_drafts[0].target_recipe_id, Some(live_id));
    assert_eq!(r4.conflict_drafts[0].status, DraftStatus::Pending);
    assert_eq!(
        r4.conflict_drafts[0].proposed_recipe.title,
        "Upstream Omelette V3"
    );

    // Live recipe remains untouched until human approval!
    let live_after = store.get_recipe(live_id).unwrap().unwrap();
    assert_eq!(live_after.title, "My Private Omelette Tweaks");
    assert!(live_after.locally_modified);
}

#[test]
fn starter_pack_seeds_once_respects_user_deletion_and_reloads_on_demand() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("mise.db");
    let media_dir = dir.path().join("media");

    // Verify embedded starter pack is a valid .mise v2 archive.
    let starter_bytes = build_starter_pack_bundle_bytes().unwrap();
    let check = validate_mise_bundle_bytes(&starter_bytes);
    assert!(
        check.valid,
        "starter pack must validate: {:?}",
        check.errors
    );
    assert!(check.recipe_count >= 4);
    assert!(check.collection_count >= 3);

    // First launch seeds once.
    {
        let store = MiseStore::open(&db_path).unwrap();
        let media = MediaStore::open(&media_dir).unwrap();
        let seed = seed_starter_pack_if_needed(&store, &media, 1_000).unwrap();
        assert!(seed.seeded);
        assert!(!seed.already_initialized);

        let recipes = store.search_recipes(&Default::default()).unwrap();
        assert_eq!(recipes.len(), check.recipe_count);

        // User deletes ALL starter recipes.
        for r in recipes {
            store.delete_recipe(r.id).unwrap();
        }
        assert!(
            store
                .search_recipes(&Default::default())
                .unwrap()
                .is_empty()
        );
    }

    // Reopen persistent DB: must NOT re-seed deleted starter recipes!
    {
        let store = MiseStore::open(&db_path).unwrap();
        let media = MediaStore::open(&media_dir).unwrap();
        let seed = seed_starter_pack_if_needed(&store, &media, 2_000).unwrap();
        assert!(!seed.seeded);
        assert!(seed.already_initialized);
        assert!(
            store
                .search_recipes(&Default::default())
                .unwrap()
                .is_empty()
        );

        // Explicit user-triggered reload brings them back.
        let reloaded = reload_starter_pack(&store, &media, 3_000).unwrap();
        assert_eq!(reloaded.imported_recipe_ids.len(), check.recipe_count);
    }
}

#[test]
fn sqlite_lossless_migration_and_hlc_lww_sync_for_v2_fields() {
    let dir = tempdir().unwrap();
    let db_a_path = dir.path().join("legacy_v1.db");
    // Pre-create a pure V1 recipes table lacking V2 columns, insert a row, then open with MiseStore.
    {
        let conn = rusqlite::Connection::open(&db_a_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE recipes (
                id TEXT PRIMARY KEY NOT NULL,
                title TEXT NOT NULL,
                subtitle TEXT,
                base_servings REAL NOT NULL,
                cover_media_id TEXT,
                visibility TEXT NOT NULL DEFAULT 'private',
                origin_json TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL,
                updated_at_ms INTEGER NOT NULL
            );",
        )
        .unwrap();
        let legacy_id = mise_core::RecipeId::new();
        conn.execute(
            "INSERT INTO recipes VALUES (?1, 'Legacy Dish', NULL, 2.0, NULL, 'private', '{\"kind\":\"original\"}', 100, 100)",
            rusqlite::params![legacy_id.to_string()],
        )
        .unwrap();
    }

    let store_a = MiseStore::open(&db_a_path).unwrap();
    let migrated = store_a.search_recipes(&Default::default()).unwrap();
    assert_eq!(migrated.len(), 1);
    assert_eq!(migrated[0].title, "Legacy Dish");
    assert_eq!(migrated[0].nutrition, None);
    assert!(!migrated[0].locally_modified);

    // Sync new V2 fields via HLC-LWW to device B.
    let store_b = MiseStore::open_in_memory().unwrap();
    let mut transport = InMemorySyncTransport::default();
    let mut clock_a = HlcClock::new("device-a");
    let mut clock_b = HlcClock::new("device-b");

    let mut enriched = migrated[0].clone();
    enriched.prep_duration_secs = Some(600);
    enriched.cook_duration_secs = Some(1_200);
    enriched.total_duration_secs = Some(1_800);
    enriched.locally_modified = true;
    enriched.nutrition = Some(NutritionProfile {
        serving_size: Some("1 bowl".into()),
        calories_kcal: Some(520.0),
        protein_g: Some(24.0),
        fat_g: Some(19.0),
        carbohydrate_g: Some(61.0),
        sodium_mg: Some(710.0),
    });

    store_a
        .record_recipe_snapshot(&enriched, &mut clock_a, 5_000)
        .unwrap();
    store_a
        .sync_with_transport(&mut transport, &mut clock_a, 5_010)
        .unwrap();
    store_b
        .sync_with_transport(&mut transport, &mut clock_b, 5_020)
        .unwrap();

    let synced_b = store_b.get_recipe(enriched.id).unwrap().unwrap();
    assert_eq!(synced_b.nutrition, enriched.nutrition);
    assert_eq!(synced_b.prep_duration_secs, Some(600));
    assert_eq!(synced_b.cook_duration_secs, Some(1_200));
    assert_eq!(synced_b.total_duration_secs, Some(1_800));
    assert!(synced_b.locally_modified);
}

#[test]
fn markdown_round_trip_preserves_dual_state_ingredients_and_step_durations() {
    let mut recipe = Recipe::new("Scallion Oil Noodles", 2.0, 1_000).unwrap();
    recipe.subtitle = Some("Shanghai midnight classic".into());
    recipe.ingredients = vec![
        IngredientLine::new("Wheat Noodles", 1024.0)
            .unwrap()
            .with_group("Main")
            .with_amount(200.0, "g")
            .unwrap(),
        IngredientLine::new("Scallions", 2048.0)
            .unwrap()
            .with_group("Oil")
            .with_note("1 bunch, julienned"),
        IngredientLine::new("Salt", 3072.).unwrap(),
    ];
    recipe.steps = vec![
        CookStep::new("Slow-fry scallions until dark amber", 1024.0)
            .unwrap()
            .with_duration_secs(600)
            .unwrap(),
        CookStep::new("Toss hot noodles with soy sauce and oil", 2048.0).unwrap(),
    ];

    let md = export_recipe_markdown(&recipe);
    let parsed = import_recipe_markdown(&md, "notes.md", 2_000).unwrap();

    assert_eq!(parsed.title, "Scallion Oil Noodles");
    assert_eq!(
        parsed.subtitle.as_deref(),
        Some("Shanghai midnight classic")
    );
    assert_eq!(parsed.base_servings, 2.0);
    assert_eq!(parsed.ingredients.len(), 3);
    assert_eq!(parsed.ingredients[2].group, None);
    assert_eq!(parsed.ingredients[0].group.as_deref(), Some("Main"));
    assert_eq!(parsed.ingredients[0].quantity, Some(200.0));
    assert_eq!(parsed.ingredients[0].unit.as_deref(), Some("g"));
    assert_eq!(parsed.ingredients[1].quantity, None);
    assert_eq!(
        parsed.ingredients[1].note.as_deref(),
        Some("1 bunch, julienned")
    );
    assert_eq!(parsed.steps[0].suggested_duration_secs, Some(600));
    assert_eq!(parsed.steps[1].suggested_duration_secs, None);
}

#[test]
fn bundle_export_requires_both_media_metadata_and_local_bytes() {
    let dir = tempdir().unwrap();
    let store = MiseStore::open_in_memory().unwrap();
    let media = MediaStore::open(dir.path()).unwrap();
    let asset = media.ingest_image(&store, &sample_png(), 1000).unwrap();
    let mut recipe = Recipe::new("Fish", 2., 1000).unwrap();
    recipe.cover_media_id = Some(asset.id.clone());
    store.upsert_recipe(&recipe).unwrap();
    let export = || export_mise_bundle_with_meta(&store, &media, &[recipe.id], false, None, 2000);
    assert!(export().is_ok());
    store.delete_media_asset(&asset.id).unwrap();
    assert!(matches!(export(), Err(mise_core::MiseError::NotFound(_))));
    store.upsert_media_asset(&asset).unwrap();
    std::fs::remove_file(media.blob_path(&asset.id)).unwrap();
    assert!(matches!(export(), Err(mise_core::MiseError::NotFound(_))));
}
