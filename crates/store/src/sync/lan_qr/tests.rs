use std::thread;

use mise_core::{
    CookingRole, HlcClock, InMemorySyncTransport, KitchenProfile, MealPlanEntry, MealSlot,
    QrSyncPayload, Recipe,
};
use tempfile::tempdir;

use super::crypto::{open_frame, seal_frame};
use super::{LanQrSyncHost, join_lan_qr_sync_session};
use crate::{MediaStore, MiseStore};

#[test]
fn expired_qr_payload_and_tampered_frames_are_rejected() {
    let payload = QrSyncPayload::new("s-1", "127.0.0.1:45000", [7u8; 32], "iPhone", 1_000, 5_000);
    let uri = payload.encode_uri().unwrap();
    assert!(QrSyncPayload::decode_and_verify(&uri, 3_000).is_ok());
    assert!(QrSyncPayload::decode_and_verify(&uri, 7_000).is_err());

    let mut sealed = seal_frame(&[7u8; 32], 1, b"secret-recipe-ops");
    assert_eq!(
        open_frame(&[7u8; 32], 1, &sealed).unwrap(),
        b"secret-recipe-ops"
    );
    let last = sealed.len() - 1;
    sealed[last] ^= 0xff;
    assert!(open_frame(&[7u8; 32], 1, &sealed).is_err());
}

#[test]
fn ios_to_mac_qr_sync_transfers_profile_meal_plan_recipes_media_and_coexists_with_cloud_sync() {
    let ios_dir = tempdir().unwrap();
    let mac_dir = tempdir().unwrap();
    let ios_db = ios_dir.path().join("ios.db");
    let ios_media_dir = ios_dir.path().join("media");
    let mac_db = mac_dir.path().join("mac.db");
    let mac_media_dir = mac_dir.path().join("media");

    let ios_store = MiseStore::open(&ios_db).unwrap();
    let ios_media = MediaStore::open(&ios_media_dir).unwrap();
    let mut ios_clock = HlcClock::new("iphone-17");

    // 1. User finishes KitchenProfile onboarding, adds a recipe with an image, and schedules a MealPlan on iOS.
    let profile = KitchenProfile {
        role: CookingRole::FamilyPlanner,
        household_size: 4,
        dietary_tags: vec!["快手家常".into(), "少油".into()],
        appliances: vec!["炒锅".into()],
        onboarding_completed: true,
        developer_mode_enabled: false,
        updated_at_ms: 1_000,
    };
    ios_store
        .record_kitchen_profile_snapshot(&profile, &mut ios_clock, 1_000)
        .unwrap();

    let png_bytes = sample_png_bytes();
    let cover_asset = ios_media
        .ingest_image(&ios_store, &png_bytes, 1_005)
        .unwrap();
    let mut recipe = Recipe::new("蒜蓉西兰花", 4.0, 1_010).unwrap();
    recipe.cover_media_id = Some(cover_asset.id.clone());
    ios_store
        .record_recipe_snapshot(&recipe, &mut ios_clock, 1_010)
        .unwrap();

    let entry = MealPlanEntry::new(
        "2026-12-28",
        MealSlot::Dinner,
        recipe.id,
        4.0,
        1024.0,
        1_015,
    )
    .unwrap();
    ios_store
        .record_meal_plan_upsert(&entry, &mut ios_clock, 1_015)
        .unwrap();

    // 2. iOS starts LAN QR host; fresh macOS scans QR URI and pulls full encrypted history.
    let host = LanQrSyncHost::bind("127.0.0.1:0", "iPhone 17", 2_000).unwrap();
    let qr_uri = host.payload().encode_uri().unwrap();

    let host_db = ios_db.clone();
    let host_media_dir = ios_media_dir.clone();
    let server_handle = thread::spawn(move || {
        let store = MiseStore::open(&host_db).unwrap();
        let media = MediaStore::open(&host_media_dir).unwrap();
        let mut clock = HlcClock::new("iphone-17");
        host.accept_and_sync_once(&store, &media, &mut clock, 2_010)
            .unwrap()
    });

    let mac_store = MiseStore::open(&mac_db).unwrap();
    let mac_media = MediaStore::open(&mac_media_dir).unwrap();
    let mut mac_clock = HlcClock::new("macbook-pro");

    let client_report = join_lan_qr_sync_session(
        &qr_uri,
        "MacBook Pro",
        &mac_store,
        &mac_media,
        &mut mac_clock,
        2_020,
    )
    .unwrap();
    let host_report = server_handle.join().unwrap();

    assert_eq!(client_report.peer_device_name, "iPhone 17");
    assert_eq!(host_report.peer_device_name, "MacBook Pro");
    assert_eq!(client_report.transferred_media, 1);
    assert!(mac_media.read_blob(&cover_asset.id).unwrap().is_some());

    let mac_profile = mac_store.get_kitchen_profile().unwrap().unwrap();
    assert_eq!(mac_profile.household_size, 4);
    assert!(mac_profile.onboarding_completed);
    assert_eq!(
        mac_store.get_recipe(recipe.id).unwrap().unwrap().title,
        "蒜蓉西兰花"
    );
    assert_eq!(mac_store.list_meal_plan_range(None, None).unwrap().len(), 1);

    // 3. Subsequent edits via simulated CloudKit transport converge with zero duplicates.
    let mut cloud = InMemorySyncTransport::new();
    mac_store
        .record_recipe_field(
            recipe.id,
            "title",
            serde_json::to_string("蒜蓉炒西兰花（Mac修订）").unwrap(),
            &mut mac_clock,
            3_000,
        )
        .unwrap();
    mac_store
        .sync_with_transport(&mut cloud, &mut mac_clock, 3_010)
        .unwrap();
    ios_store
        .sync_with_transport(&mut cloud, &mut ios_clock, 3_020)
        .unwrap();
    assert_eq!(
        ios_store.get_recipe(recipe.id).unwrap().unwrap().title,
        "蒜蓉炒西兰花（Mac修订）"
    );
    assert_eq!(
        ios_store.search_recipes(&Default::default()).unwrap().len(),
        1
    );
}

fn sample_png_bytes() -> Vec<u8> {
    let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([194, 89, 56, 255]));
    let mut cursor = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .unwrap();
    cursor.into_inner()
}
