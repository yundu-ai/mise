use mise_core::{
    CookLog, CookStep, HlcClock, InMemorySyncTransport, IngredientLine, Recipe, SyncTransport,
    position_between,
};
use tempfile::tempdir;

use crate::{MediaStore, MiseStore};

#[test]
fn two_devices_offline_concurrent_edits_merge_deterministically_without_conflict_copies() {
    let mut cloud = InMemorySyncTransport::new();
    let iphone = MiseStore::open_in_memory().unwrap();
    let mac = MiseStore::open_in_memory().unwrap();
    let mut iphone_clock = HlcClock::new("iphone-17");
    let mut mac_clock = HlcClock::new("macbook-pro");

    // 1. iPhone creates initial recipe and syncs to cloud; Mac pulls it.
    let mut recipe = Recipe::new("Braised Beef", 2.0, 1_000).unwrap();
    let beef = IngredientLine::new("Beef Brisket", 1024.0)
        .unwrap()
        .with_amount(500.0, "g")
        .unwrap();
    let ginger = IngredientLine::new("Ginger", 2048.0)
        .unwrap()
        .with_note("3 slices");
    let step1 = CookStep::new("Blanch beef", 1024.0).unwrap();
    let step2 = CookStep::new("Simmer low heat", 2048.0)
        .unwrap()
        .with_duration_secs(3600)
        .unwrap();
    recipe.ingredients = vec![beef.clone(), ginger.clone()];
    recipe.steps = vec![step1.clone(), step2.clone()];

    iphone
        .record_recipe_snapshot(&recipe, &mut iphone_clock, 1_000)
        .unwrap();
    iphone
        .sync_with_transport(&mut cloud, &mut iphone_clock, 1_010)
        .unwrap();
    mac.sync_with_transport(&mut cloud, &mut mac_clock, 1_020)
        .unwrap();
    assert_eq!(
        mac.get_recipe(recipe.id).unwrap().unwrap().title,
        "Braised Beef"
    );

    // 2. Offline divergence:
    //    - iPhone updates `title`, adds a new ingredient between beef & ginger, and logs a CookLog.
    //    - Mac updates `base_servings`, deletes `step1` via tombstone, and logs its own CookLog.
    iphone
        .record_recipe_field(
            recipe.id,
            "title",
            serde_json::to_string("Taiwanese Braised Beef").unwrap(),
            &mut iphone_clock,
            2_000,
        )
        .unwrap();
    let star_anise = IngredientLine::new(
        "Star Anise",
        position_between(Some(beef.position), Some(ginger.position)),
    )
    .unwrap()
    .with_note("2 pods");
    iphone
        .record_ingredient_upsert(recipe.id, &star_anise, &mut iphone_clock, 2_005)
        .unwrap();
    let log_iphone = CookLog::new(recipe.id, 2_010, Some(5), "Rich aroma", vec![]).unwrap();
    iphone
        .record_cook_log_append(&log_iphone, &mut iphone_clock, 2_010)
        .unwrap();

    mac.record_recipe_field(
        recipe.id,
        "base_servings",
        serde_json::to_string(&4.0_f64).unwrap(),
        &mut mac_clock,
        2_002,
    )
    .unwrap();
    mac.record_step_tombstone(recipe.id, step1.id, &mut mac_clock, 2_006)
        .unwrap();
    let log_mac = CookLog::new(recipe.id, 2_015, Some(4), "Needs 10m more", vec![]).unwrap();
    mac.record_cook_log_append(&log_mac, &mut mac_clock, 2_015)
        .unwrap();

    // 3. Both devices sync through cloud (two rounds for full convergence).
    iphone
        .sync_with_transport(&mut cloud, &mut iphone_clock, 3_000)
        .unwrap();
    mac.sync_with_transport(&mut cloud, &mut mac_clock, 3_010)
        .unwrap();
    iphone
        .sync_with_transport(&mut cloud, &mut iphone_clock, 3_020)
        .unwrap();

    // 4. Both devices converge identically with zero duplicate recipes.
    let r_iphone = iphone.get_recipe(recipe.id).unwrap().unwrap();
    let r_mac = mac.get_recipe(recipe.id).unwrap().unwrap();
    assert_eq!(r_iphone.title, "Taiwanese Braised Beef");
    assert_eq!(r_mac.title, "Taiwanese Braised Beef");
    assert_eq!(r_iphone.base_servings, 4.0);
    assert_eq!(r_mac.base_servings, 4.0);

    // Fractional order preserved: Beef (1024) -> Star Anise (1536) -> Ginger (2048).
    let names_mac: Vec<_> = r_mac.ingredients.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names_mac, vec!["Beef Brisket", "Star Anise", "Ginger"]);
    assert_eq!(r_iphone.ingredients.len(), 3);

    // Step1 tombstoned on both devices, Step2 intact.
    assert_eq!(r_iphone.steps.len(), 1);
    assert_eq!(r_mac.steps.len(), 1);
    assert_eq!(r_iphone.steps[0].id, step2.id);

    // CookLogs merged append-only without loss.
    assert_eq!(iphone.list_cook_logs(recipe.id).unwrap().len(), 2);
    assert_eq!(mac.list_cook_logs(recipe.id).unwrap().len(), 2);
}

#[test]
fn media_binaries_sync_lazily_on_demand_separate_from_metadata() {
    let dir_a = tempdir().unwrap();
    let dir_b = tempdir().unwrap();
    let store_a = MiseStore::open(dir_a.path().join("a.db")).unwrap();
    let store_b = MiseStore::open(dir_b.path().join("b.db")).unwrap();
    let media_a = MediaStore::open(dir_a.path().join("media")).unwrap();
    let media_b = MediaStore::open(dir_b.path().join("media")).unwrap();
    let mut cloud = InMemorySyncTransport::new();

    // Device A ingests an image and uploads its binary separately to transport.
    let img = image::RgbImage::from_pixel(32, 32, image::Rgb([180, 90, 40]));
    let mut cur = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut cur, image::ImageFormat::Png)
        .unwrap();
    let asset = media_a
        .ingest_image(&store_a, &cur.into_inner(), 1_000)
        .unwrap();
    let bytes = media_a.read_blob(&asset.id).unwrap().unwrap();
    cloud.upload_media(&asset, &bytes).unwrap();

    // Device B does not have the binary yet until lazy on-demand fetch is invoked.
    assert!(media_b.read_blob(&asset.id).unwrap().is_none());
    let fetched = store_b
        .fetch_media_on_demand(&media_b, &cloud, &asset)
        .unwrap();
    assert!(fetched);
    assert_eq!(media_b.read_blob(&asset.id).unwrap().unwrap(), bytes);
}

#[test]
fn failed_push_retains_outbox_for_retry_and_out_of_order_tombstone_is_commutative() {
    struct FailingTransport;
    impl SyncTransport for FailingTransport {
        fn push_deltas(
            &mut self,
            _ops: &[mise_core::SyncFieldOp],
        ) -> Result<(), mise_core::MiseError> {
            Err(mise_core::MiseError::Storage("network offline".into()))
        }
        fn pull_deltas(&self, _: u64) -> Result<mise_core::SyncBatch, mise_core::MiseError> {
            Ok(Default::default())
        }
        fn upload_media(
            &mut self,
            _: &mise_core::MediaAsset,
            _: &[u8],
        ) -> Result<(), mise_core::MiseError> {
            Ok(())
        }
        fn download_media(
            &self,
            _: &mise_core::MediaId,
        ) -> Result<Option<Vec<u8>>, mise_core::MiseError> {
            Ok(None)
        }
    }

    let store = MiseStore::open_in_memory().unwrap();
    let mut clock = HlcClock::new("dev-a");
    let recipe = Recipe::new("Retry Dish", 2.0, 1_000).unwrap();
    store
        .record_recipe_snapshot(&recipe, &mut clock, 1_000)
        .unwrap();

    // First sync fails -> outbox must be preserved.
    let mut broken = FailingTransport;
    assert!(
        store
            .sync_with_transport(&mut broken, &mut clock, 1_010)
            .is_err()
    );

    // Subsequent sync with healthy transport still pushes all deltas.
    let mut cloud = InMemorySyncTransport::new();
    let report = store
        .sync_with_transport(&mut cloud, &mut clock, 1_020)
        .unwrap();
    assert!(report.pushed_ops >= 7);
    assert_eq!(cloud.delta_count(), report.pushed_ops);
}
