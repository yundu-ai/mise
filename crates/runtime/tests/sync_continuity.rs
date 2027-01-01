//! Ticket 12: Two-isolated-SQLite-store sync convergence & observability tests covering
//! same-account CloudKit bridge, LAN QR `DeviceSyncSession`, failed-push retry retention,
//! and offline open-format exports (`.mise`, Markdown, Schema.org JSON-LD).

use std::collections::BTreeSet;
use std::net::Ipv4Addr;

use mise_core::{MealSlot, recipe_to_schema_org, validate_schema_org_recipe};
use mise_runtime::{
    MiseRuntime, RuntimeBootstrapOptions, SyncChannelState, dispatch_bridge_json, local_day,
    pairing,
};
use mise_store::{export_mise_bundle, export_recipe_markdown, validate_mise_bundle_bytes};
use serde_json::{Value, json};

fn open_rt(dir: &tempfile::TempDir) -> MiseRuntime {
    MiseRuntime::open_persistent(dir.path(), RuntimeBootstrapOptions::default())
        .expect("open persistent runtime")
        .0
}

fn bridge(rt: &MiseRuntime, op: &str, params: Value) -> Value {
    let raw = dispatch_bridge_json(rt, &json!({ "op": op, "params": params }).to_string());
    serde_json::from_str(&raw).expect("valid bridge json")
}

fn assert_no_duplicate_recipes_or_shopping_items(rt: &MiseRuntime) {
    let snap = rt.snapshot();
    let recipe_ids: BTreeSet<_> = snap.recipes.iter().map(|r| r.id).collect();
    assert_eq!(recipe_ids.len(), snap.recipes.len(), "duplicate recipes");
    let item_ids: BTreeSet<_> = snap.shopping_list.iter().map(|i| i.id).collect();
    assert_eq!(
        item_ids.len(),
        snap.shopping_list.len(),
        "duplicate shopping item ids"
    );
    let item_names: BTreeSet<_> = snap
        .shopping_list
        .iter()
        .filter(|i| !i.is_manual)
        .map(|i| i.ingredient_name.clone())
        .collect();
    let generated_count = snap.shopping_list.iter().filter(|i| !i.is_manual).count();
    assert_eq!(
        item_names.len(),
        generated_count,
        "duplicate generated shopping ingredient names"
    );
}

#[test]
fn two_store_cloudkit_bridge_offline_convergence_observability_and_failed_push_retry() {
    let mac_dir = tempfile::tempdir().unwrap();
    let phone_dir = tempfile::tempdir().unwrap();

    let mac = open_rt(&mac_dir);
    let phone = open_rt(&phone_dir);

    // Production builds keep CloudKit disabled by default: throttled request must no-op.
    assert!(!MiseRuntime::cloud_enabled());
    assert_eq!(
        mac.request_cloud_sync_if_due(MiseRuntime::DEFAULT_CLOUD_SYNC_THROTTLE_MS),
        None
    );

    // 1. Mac schedules 3 dinners and adjusts servings on dinner #1.
    let recipes = mac.snapshot().recipes;
    assert!(recipes.len() >= 3);
    let mut planned_ids = Vec::new();
    for day in 0..3 {
        let receipt = mac.add_meal_plan_entry(
            &local_day(day),
            MealSlot::Dinner,
            recipes[day as usize].id,
            2.0,
        );
        assert!(receipt.applied);
        let id: mise_core::MealPlanEntryId =
            serde_json::from_value(receipt.output.unwrap()["entry"]["id"].clone()).unwrap();
        planned_ids.push(id);
    }
    assert!(
        mac.revise_meal(planned_ids[0], &local_day(0), recipes[0].id, 4.0)
            .applied
    );
    assert!(mac.pending_cloud_changes().unwrap() > 0);

    // 2. Initial CloudKit sync: Mac -> iPhone.
    let mac_out1 = bridge(&mac, "sync.peek_outbox", json!({}))["data"].clone();
    let phone_out1 = bridge(&phone, "sync.peek_outbox", json!({}))["data"].clone();
    assert_eq!(
        bridge(
            &phone,
            "sync.commit_cloud",
            json!({
                "account": "household-icloud",
                "maxSeq": phone_out1["maxSeq"],
                "ops": mac_out1["ops"]
            })
        )["ok"],
        true
    );
    assert_eq!(
        bridge(
            &mac,
            "sync.commit_cloud",
            json!({
                "account": "household-icloud",
                "maxSeq": mac_out1["maxSeq"],
                "ops": phone_out1["ops"]
            })
        )["ok"],
        true
    );

    assert_eq!(mac.pending_cloud_changes(), Some(0));
    assert_eq!(phone.pending_cloud_changes(), Some(0));
    let phone_first_ts = phone
        .last_cloud_sync_ms()
        .expect("phone records cloud sync timestamp");
    assert_eq!(phone.cloud_sync_status().state, SyncChannelState::Completed);

    // 3. iPhone goes offline: checks two shopping items, closes, and reopens SQLite.
    let phone_snap = phone.snapshot();
    assert_eq!(phone_snap.meal_plan.len(), 3);
    let checked_ids: Vec<_> = phone_snap
        .shopping_list
        .iter()
        .filter(|i| {
            i.amounts
                .iter()
                .any(|a| a.source_recipes == [recipes[0].title.clone()])
        })
        .take(2)
        .map(|i| i.id)
        .collect();
    assert!(!checked_ids.is_empty());
    for &id in &checked_ids {
        assert!(phone.toggle_shopping_item(id, true).applied);
    }
    drop(phone);
    let phone = open_rt(&phone_dir);
    assert!(phone.pending_cloud_changes().unwrap() > 0);
    for &id in &checked_ids {
        assert!(
            phone
                .snapshot()
                .shopping_list
                .iter()
                .any(|i| i.id == id && i.checked),
            "offline checkmark must persist across reopen"
        );
    }

    // 4. Concurrently, Mac edits dinner #3 servings from 2 -> 6.
    assert!(
        mac.revise_meal(planned_ids[2], &local_day(2), recipes[2].id, 6.0)
            .applied
    );

    // 5. Simulate failed push on iPhone (account mismatch / network failure): outbox MUST remain!
    let phone_pending_before_fail = bridge(&phone, "sync.peek_outbox", json!({}))["data"].clone();
    let mac_pending = bridge(&mac, "sync.peek_outbox", json!({}))["data"].clone();
    let failed = bridge(
        &phone,
        "sync.commit_cloud",
        json!({
            "account": "wrong-account",
            "maxSeq": phone_pending_before_fail["maxSeq"],
            "ops": mac_pending["ops"]
        }),
    );
    assert_eq!(failed["ok"], false);
    let fail_status = phone.cloud_sync_status();
    assert_eq!(fail_status.state, SyncChannelState::Failed);
    assert!(fail_status.retryable);
    assert!(fail_status.last_error.is_some());
    assert_eq!(fail_status.last_success_ms, Some(phone_first_ts));
    assert_eq!(
        bridge(&phone, "sync.peek_outbox", json!({}))["data"],
        phone_pending_before_fail,
        "failed push must retain outbox verbatim for retry"
    );

    // 6. Both reconnect and retry with the valid account -> bidirectional convergence.
    assert_eq!(
        bridge(
            &phone,
            "sync.commit_cloud",
            json!({
                "account": "household-icloud",
                "maxSeq": phone_pending_before_fail["maxSeq"],
                "ops": mac_pending["ops"]
            })
        )["ok"],
        true
    );
    assert_eq!(
        bridge(
            &mac,
            "sync.commit_cloud",
            json!({
                "account": "household-icloud",
                "maxSeq": mac_pending["maxSeq"],
                "ops": phone_pending_before_fail["ops"]
            })
        )["ok"],
        true
    );

    // 7. Reopen BOTH SQLite stores from disk and verify convergence + observability.
    drop(mac);
    drop(phone);
    for dir in [&mac_dir, &phone_dir] {
        let rt = open_rt(dir);
        assert_no_duplicate_recipes_or_shopping_items(&rt);
        let snap = rt.snapshot();
        assert_eq!(snap.meal_plan.len(), 3);
        assert!(
            snap.meal_plan
                .iter()
                .any(|m| m.id == planned_ids[0] && (m.servings - 4.0).abs() < 1e-6)
        );
        assert!(
            snap.meal_plan
                .iter()
                .any(|m| m.id == planned_ids[2] && (m.servings - 6.0).abs() < 1e-6)
        );
        for &id in &checked_ids {
            assert_eq!(
                snap.shopping_list
                    .iter()
                    .filter(|i| i.id == id && i.checked)
                    .count(),
                1,
                "offline checked shopping item must survive concurrent sync and reopen"
            );
        }
        let obs = rt.sync_observability();
        assert_eq!(obs.cloud.pending_changes, Some(0));
        assert!(obs.cloud.last_success_ms.is_some());
        assert!(obs.cloud.last_success_local.is_some());
        assert_eq!(obs.cloud.state, SyncChannelState::Completed);
        assert_eq!(obs.cloud.last_error, None);
    }
}

#[test]
fn two_store_lan_qr_session_convergence_observability_and_offline_open_exports() {
    let mac_dir = tempfile::tempdir().unwrap();
    let phone_dir = tempfile::tempdir().unwrap();

    let mac = open_rt(&mac_dir);
    let phone = open_rt(&phone_dir);

    let run_qr_pair = || {
        std::thread::scope(|scope| {
            let (tx, rx) = std::sync::mpsc::channel();
            let mac_path = mac_dir.path();
            let host = scope.spawn(move || {
                pairing::host(mac_path, Ipv4Addr::LOCALHOST, |uri| {
                    tx.send(uri.to_owned()).unwrap();
                    Ok(())
                })
            });
            let uri = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            let join_report = pairing::join(phone_dir.path(), &uri).unwrap();
            let host_report = host.join().unwrap().unwrap();
            (host_report, join_report)
        })
    };

    // 1. Mac schedules 3 dinners & adjusts servings.
    let recipes = mac.snapshot().recipes;
    let mut meal_ids = Vec::new();
    for day in 0..3 {
        let receipt = mac.add_meal_plan_entry(
            &local_day(day),
            MealSlot::Dinner,
            recipes[day as usize].id,
            2.0,
        );
        assert!(receipt.applied);
        meal_ids.push(
            serde_json::from_value::<mise_core::MealPlanEntryId>(
                receipt.output.unwrap()["entry"]["id"].clone(),
            )
            .unwrap(),
        );
    }
    assert!(
        mac.revise_meal(meal_ids[1], &local_day(1), recipes[1].id, 3.0)
            .applied
    );

    // 2. First LAN QR transfer: Mac <-> iPhone.
    run_qr_pair();
    assert_eq!(
        phone.snapshot().recipes.len(),
        recipes.len(),
        "shared starter recipes"
    );
    assert!(mac.last_qr_transfer_ms().is_some());
    assert!(phone.last_qr_transfer_ms().is_some());
    assert_eq!(phone.qr_sync_status().state, SyncChannelState::Completed);

    // 3. Verify QR cancelled & failed-retryable observability states.
    assert!(!phone.finish_qr_sync(&json!({"cancelled": true})));
    assert_eq!(phone.qr_sync_status().state, SyncChannelState::Cancelled);
    assert!(!phone.finish_qr_sync(&json!({"ok": false, "error": "peer unreachable"})));
    assert_eq!(phone.qr_sync_status().state, SyncChannelState::Failed);
    assert!(phone.qr_sync_status().retryable);
    assert_eq!(
        phone.qr_sync_status().last_error.as_deref(),
        Some("peer unreachable")
    );

    // 4. iPhone goes offline, checks shopping item, reopens; Mac concurrently edits dinner #3.
    let phone_item = phone
        .snapshot()
        .shopping_list
        .iter()
        .find(|i| {
            i.amounts
                .iter()
                .any(|a| a.source_recipes == [recipes[0].title.clone()])
        })
        .expect("shopping item for dinner 1")
        .id;
    assert!(phone.toggle_shopping_item(phone_item, true).applied);
    drop(phone);
    let phone = open_rt(&phone_dir);
    assert!(
        mac.revise_meal(meal_ids[2], &local_day(2), recipes[2].id, 5.0)
            .applied
    );

    // Invalid QR URI fails cleanly without erasing prior last_qr_transfer_ms.
    let prev_ts = phone.last_qr_transfer_ms();
    assert!(pairing::join(phone_dir.path(), "mise-sync://invalid").is_err());
    assert_eq!(phone.last_qr_transfer_ms(), prev_ts);

    // 5. Second LAN QR transfer converges both stores.
    run_qr_pair();
    assert!(phone.finish_qr_sync(&json!({"ok": true})));
    assert_eq!(phone.qr_sync_status().state, SyncChannelState::Completed);

    drop(mac);
    drop(phone);
    for dir in [&mac_dir, &phone_dir] {
        let rt = open_rt(dir);
        assert_no_duplicate_recipes_or_shopping_items(&rt);
        let snap = rt.snapshot();
        assert_eq!(snap.meal_plan.len(), 3);
        assert!(
            snap.meal_plan
                .iter()
                .any(|m| m.id == meal_ids[1] && (m.servings - 3.0).abs() < 1e-6)
        );
        assert!(
            snap.meal_plan
                .iter()
                .any(|m| m.id == meal_ids[2] && (m.servings - 5.0).abs() < 1e-6)
        );
        assert!(
            snap.shopping_list
                .iter()
                .any(|i| i.id == phone_item && i.checked)
        );
        assert!(rt.last_qr_transfer_ms().is_some());
        assert_eq!(rt.qr_sync_status().state, SyncChannelState::Completed);
    }

    // 6. Verify offline open-format exports (.mise RecipeBundle, Markdown, Schema.org JSON-LD).
    let rt = open_rt(&mac_dir);
    let snap = rt.snapshot();
    let recipe_ids: Vec<_> = snap.recipes.iter().map(|r| r.id).collect();
    let bundle_bytes = {
        let handle = rt.kernel_handle();
        let kernel = handle.lock().unwrap();
        export_mise_bundle(
            kernel.app().store(),
            kernel.app().media(),
            &recipe_ids,
            true,
            1_750_000_000_000,
        )
        .expect("export .mise bundle offline")
    };
    let check = validate_mise_bundle_bytes(&bundle_bytes);
    assert!(check.valid, "invalid .mise bundle: {:?}", check.errors);
    assert_eq!(check.recipe_count, snap.recipes.len());

    let md = export_recipe_markdown(&snap.recipes[0]);
    assert!(md.contains(&snap.recipes[0].title));
    assert!(md.contains("## Ingredients"));
    assert!(md.contains("## Steps"));

    let json_ld = recipe_to_schema_org(&snap.recipes[0], &snap.collections, &[]);
    let contract = validate_schema_org_recipe(&json_ld);
    assert!(
        contract.valid,
        "invalid Schema.org RecipeContract: {:?}",
        contract.errors
    );
}
