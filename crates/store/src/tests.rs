use mise_core::{Collection, Recipe, Visibility};
use tempfile::tempdir;

use crate::{MiseStore, RecipeQuery};

#[test]
fn recipe_and_collection_persist_across_reopen() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("mise.db");

    let (recipe_id, weeknight_id, feast_id) = {
        let store = MiseStore::open(&db_path).expect("open store");
        let weeknight = Collection::new("Quick Weeknight", 1_000).expect("collection");
        let feast = Collection::new("Holiday Feast", 1_001).expect("collection");
        store.upsert_collection(&weeknight).expect("save weeknight");
        store.upsert_collection(&feast).expect("save feast");

        let mut recipe = Recipe::new("Tomato Scrambled Eggs", 2.0, 1_010).expect("recipe");
        recipe.subtitle = Some("Silky home-style stir-fry".into());
        recipe.collection_ids = vec![weeknight.id, feast.id];
        store.upsert_recipe(&recipe).expect("save recipe");
        (recipe.id, weeknight.id, feast.id)
    };

    let reopened = MiseStore::open(&db_path).expect("reopen store");
    let loaded = reopened
        .get_recipe(recipe_id)
        .expect("get recipe")
        .expect("recipe must exist");

    assert_eq!(loaded.title, "Tomato Scrambled Eggs");
    assert_eq!(loaded.base_servings, 2.0);
    assert_eq!(loaded.visibility, Visibility::Private);
    assert!(loaded.collection_ids.contains(&weeknight_id));
    assert!(loaded.collection_ids.contains(&feast_id));

    let by_collection = reopened
        .search_recipes(&RecipeQuery {
            text: Some("tomato".into()),
            collection_id: Some(weeknight_id),
        })
        .expect("search");
    assert_eq!(by_collection.len(), 1);
    assert_eq!(by_collection[0].id, recipe_id);

    assert!(reopened.delete_recipe(recipe_id).expect("delete"));
    assert!(
        reopened
            .get_recipe(recipe_id)
            .expect("get after delete")
            .is_none()
    );
}

fn encode_test_png(width: u32, height: u32, rgb: [u8; 3]) -> Vec<u8> {
    let img = image::RgbImage::from_pixel(width, height, image::Rgb(rgb));
    let mut cursor = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .expect("encode png");
    cursor.into_inner()
}

#[test]
fn cook_log_timeline_is_isolated_from_recipe_mutations() {
    use mise_core::CookLog;

    let store = MiseStore::open_in_memory().expect("open");
    let recipe = Recipe::new("Ramen Broth", 2.0, 1_000).expect("recipe");
    store.upsert_recipe(&recipe).expect("save recipe");

    let log1 = CookLog::new(recipe.id, 2_000, Some(4), "Slightly salty", vec![]).expect("log1");
    let log2 =
        CookLog::new(recipe.id, 3_000, Some(5), "Reduced tare by 10%", vec![]).expect("log2");
    store.upsert_cook_log(&log1).expect("save log1");
    store.upsert_cook_log(&log2).expect("save log2");

    let reloaded = store.get_recipe(recipe.id).unwrap().unwrap();
    assert_eq!(reloaded.updated_at_ms, 1_000);

    let timeline = store.list_cook_logs(recipe.id).expect("list logs");
    assert_eq!(timeline.len(), 2);
    assert_eq!(timeline[0].id, log2.id);
    assert_eq!(timeline[1].id, log1.id);

    // Deleting the recipe cascades cleanly without dangling rows.
    assert!(store.delete_recipe(recipe.id).unwrap());
    assert!(store.list_cook_logs(recipe.id).unwrap().is_empty());
}

#[test]
fn media_asset_deduplicates_normalizes_and_gc_preserves_referenced_blobs() {
    use mise_core::{CookLog, MAX_MEDIA_LONG_EDGE};

    use crate::MediaStore;

    let dir = tempdir().expect("tempdir");
    let store = MiseStore::open(dir.path().join("mise.db")).expect("db");
    let media = MediaStore::open(dir.path().join("media")).expect("media");

    // 1. Oversized image is resized to long edge <= 2048px.
    let big_png = encode_test_png(2400, 1200, [200, 100, 60]);
    let big_asset = media
        .ingest_image(&store, &big_png, 1_000)
        .expect("ingest big");
    assert!(big_asset.width <= MAX_MEDIA_LONG_EDGE);
    assert!(big_asset.height <= MAX_MEDIA_LONG_EDGE);
    assert_eq!(big_asset.width, MAX_MEDIA_LONG_EDGE);

    // 2. Identical image bytes deduplicate to the same SHA-256 MediaId.
    let dup_asset = media
        .ingest_image(&store, &big_png, 1_001)
        .expect("ingest dup");
    assert_eq!(dup_asset.id, big_asset.id);

    // 3. Second image becomes unreferenced after recipe deletion, while first stays referenced.
    let orphan_png = encode_test_png(64, 64, [20, 180, 90]);
    let orphan_asset = media
        .ingest_image(&store, &orphan_png, 1_002)
        .expect("ingest orphan");
    assert_ne!(orphan_asset.id, big_asset.id);

    let mut recipe = Recipe::new("Matcha Tart", 4.0, 1_005).expect("recipe");
    recipe.cover_media_id = Some(big_asset.id.clone());
    store.upsert_recipe(&recipe).expect("save recipe");

    // Also attach a CookLog referencing big_asset.
    let log = CookLog::new(
        recipe.id,
        1_010,
        Some(5),
        "Crisp crust",
        vec![big_asset.id.clone()],
    )
    .expect("log");
    store.upsert_cook_log(&log).expect("save log");

    let report = media.collect_garbage(&store).expect("gc");
    assert_eq!(report.removed_files, 1);
    assert_eq!(report.removed_metadata_rows, 1);
    assert_eq!(report.retained_assets, 1);
    assert!(media.read_blob(&big_asset.id).unwrap().is_some());
    assert!(media.read_blob(&orphan_asset.id).unwrap().is_none());
}
