//! Persistence and HLC-LWW multi-device sync tests for `KitchenProfile`.

use mise_core::{CookingRole, HlcClock, InMemorySyncTransport, KitchenProfile};

use crate::MiseStore;

#[test]
fn kitchen_profile_persists_and_syncs_across_devices_via_hlc_lww() {
    let mut cloud = InMemorySyncTransport::new();
    let ios = MiseStore::open_in_memory().expect("ios store");
    let mac = MiseStore::open_in_memory().expect("mac store");
    let mut ios_clock = HlcClock::new("iphone");
    let mut mac_clock = HlcClock::new("mac");

    assert!(ios.get_kitchen_profile().unwrap().is_none());
    let profile = KitchenProfile {
        role: CookingRole::FamilyPlanner,
        household_size: 4,
        dietary_tags: vec!["快手家常".into(), "孩子不吃辣".into(), "快手家常".into()],
        appliances: vec!["炒锅".into(), "空气炸锅".into()],
        onboarding_completed: true,
        developer_mode_enabled: false,
        updated_at_ms: 1_000,
    };
    ios.record_kitchen_profile_snapshot(&profile, &mut ios_clock, 1_000)
        .expect("record profile");

    let saved = ios.get_kitchen_profile().unwrap().expect("saved profile");
    assert_eq!(saved.household_size, 4);
    assert_eq!(saved.dietary_tags, vec!["快手家常", "孩子不吃辣"]);
    assert!(!saved.is_developer_mode_visible());

    ios.sync_with_transport(&mut cloud, &mut ios_clock, 1_010)
        .expect("push");
    mac.sync_with_transport(&mut cloud, &mut mac_clock, 1_020)
        .expect("pull");

    let synced = mac.get_kitchen_profile().unwrap().expect("synced on mac");
    assert_eq!(synced.role, CookingRole::FamilyPlanner);
    assert_eq!(synced.household_size, 4);
    assert_eq!(synced.dietary_tags, vec!["快手家常", "孩子不吃辣"]);
    assert_eq!(synced.appliances, vec!["炒锅", "空气炸锅"]);
    assert!(synced.onboarding_completed);
    assert!(!synced.developer_mode_enabled);
}
