use crate::{MiseRuntime, dispatch_bridge_json, local_day};
use mise_core::MealSlot;
use serde_json::{Value, json};

fn request(rt: &MiseRuntime, op: &str, params: Value) -> Value {
    serde_json::from_str(&dispatch_bridge_json(
        rt,
        &json!({"op":op,"params":params}).to_string(),
    ))
    .unwrap()
}

#[test]
fn cloud_roundtrip_commits_only_confirmed_batches_and_preserves_offline_edits() {
    let mac = tempfile::tempdir().unwrap();
    let phone = tempfile::tempdir().unwrap();
    let open = |dir: &tempfile::TempDir| {
        MiseRuntime::open_persistent(dir.path(), Default::default())
            .unwrap()
            .0
    };
    let a = open(&mac);
    let b = open(&phone);
    let recipes = a.snapshot().recipes;
    let peek = |rt: &MiseRuntime| request(rt, "sync.peek_outbox", json!({}))["data"].clone();
    let merge = |rt: &MiseRuntime, seq: Value, ops: Value| {
        request(
            rt,
            "sync.commit_cloud",
            json!({"maxSeq":seq,"ops":ops,"account":"test"}),
        )
    };
    let last = |rt: &MiseRuntime| {
        rt.kernel_handle()
            .lock()
            .unwrap()
            .app()
            .store()
            .get_app_meta("last_cloud_success_ms")
            .unwrap()
    };
    for day in 0..3 {
        assert!(
            a.add_meal_plan_entry(
                &local_day(day),
                MealSlot::Dinner,
                recipes[day as usize].id,
                2.
            )
            .applied
        );
    }
    let outgoing = peek(&a);
    let batch = outgoing["ops"].clone();
    let cloud = |rt: &MiseRuntime, ops: Value| merge(rt, peek(rt)["maxSeq"].clone(), ops);
    assert_eq!(cloud(&b, batch.clone())["ok"], true);
    assert_eq!(cloud(&a, batch)["ok"], true);
    let stamp = last(&b).unwrap();
    let copy = b.snapshot();
    assert_eq!(copy.meal_plan.len(), 3);
    let item = copy
        .shopping_list
        .iter()
        .find(|i| {
            i.amounts
                .iter()
                .any(|amount| amount.source_recipes == [recipes[0].title.clone()])
        })
        .unwrap();
    assert!(b.toggle_shopping_item(item.id, true).applied);
    let third = copy
        .meal_plan
        .iter()
        .find(|meal| meal.recipe_id == recipes[2].id)
        .unwrap();
    assert!(
        a.revise_meal(third.id, &third.date, third.recipe_id, 4.)
            .applied
    );
    let b_pending = peek(&b);
    let a_pending = peek(&a);
    let mut broken = a_pending["ops"].clone();
    broken.as_array_mut().unwrap().push(json!({}));
    assert_eq!(cloud(&b, broken)["ok"], false);
    // The incoming edits are valid but belong to a different cloud account.
    // Rolling back must preserve both the offline purchase and its outbound sequence.
    let wrong_account = request(
        &b,
        "sync.commit_cloud",
        json!({"maxSeq":b_pending["maxSeq"],"ops":a_pending["ops"],"account":"other"}),
    );
    assert_eq!(wrong_account["ok"], false);
    assert_eq!(last(&open(&phone)), Some(stamp));
    assert_eq!(peek(&b), b_pending);
    assert!(b.snapshot().meal_plan.iter().all(|m| m.servings == 2.));
    assert_eq!(cloud(&b, a_pending["ops"].clone())["ok"], true);
    assert_eq!(cloud(&a, b_pending["ops"].clone())["ok"], true);
    for dir in [&mac, &phone] {
        let rt = open(dir);
        let copy = rt.snapshot();
        assert_eq!(copy.meal_plan.len(), 3);
        assert!(
            copy.meal_plan
                .iter()
                .any(|m| m.id == third.id && m.servings == 4.)
        );
        assert_eq!(
            copy.shopping_list
                .iter()
                .filter(|i| i.id == item.id && i.checked)
                .count(),
            1
        );
        assert_eq!(peek(&rt)["ops"], json!([]));
        assert!(last(&rt).is_some());
    }
}

#[test]
fn throttled_cloud_sync_noops_when_disabled_and_tracks_all_four_states_when_enabled() {
    use crate::SyncChannelState;
    use mise_core::{CookingTimerId, MiseError, PlatformCapabilities, ScheduledNotification};
    use std::sync::{Arc, Mutex};

    struct CloudCap {
        accept: Arc<Mutex<bool>>,
        batches: Arc<Mutex<Vec<String>>>,
    }
    impl PlatformCapabilities for CloudCap {
        fn set_screen_keep_awake(&mut self, _: bool) {}
        fn schedule_timer_notification(
            &mut self,
            _: ScheduledNotification,
        ) -> Result<(), MiseError> {
            Ok(())
        }
        fn cancel_timer_notification(&mut self, _: CookingTimerId) {}
        fn request_cloud_sync(&mut self, batch: &str) -> bool {
            self.batches.lock().unwrap().push(batch.to_string());
            *self.accept.lock().unwrap()
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let (rt, _) = MiseRuntime::open_persistent(dir.path(), Default::default()).unwrap();
    let accept = Arc::new(Mutex::new(true));
    let batches = Arc::new(Mutex::new(Vec::new()));
    rt.install_capabilities(Box::new(CloudCap {
        accept: Arc::clone(&accept),
        batches: Arc::clone(&batches),
    }));

    // 1. Disabled by default: request_cloud_sync_if_due is a strict no-op.
    assert!(!MiseRuntime::cloud_enabled());
    assert_eq!(
        rt.request_cloud_sync_if_due(MiseRuntime::DEFAULT_CLOUD_SYNC_THROTTLE_MS),
        None
    );
    assert!(batches.lock().unwrap().is_empty());
    assert_eq!(rt.cloud_sync_status().state, SyncChannelState::Idle);

    // 2. Enable channel in unit test to verify throttling and Waiting/Cancelled/Failed/Completed.
    rt.sync_tracker.lock().unwrap().cloud_enabled_override = Some(true);
    let recipe_id = rt.snapshot().recipes[0].id;
    assert!(
        rt.add_meal_plan_entry(&local_day(0), MealSlot::Dinner, recipe_id, 2.0)
            .applied
    );

    let seq1 = rt
        .request_cloud_sync_inner(10_000, Some(15_000))
        .expect("first request starts");
    assert!(seq1 > 0);
    assert_eq!(rt.cloud_sync_status().state, SyncChannelState::Waiting);
    // Duplicate request while Waiting is suppressed.
    assert_eq!(rt.request_cloud_sync_inner(12_000, Some(15_000)), None);

    // Cancelled callback clears Waiting and marks Cancelled.
    assert!(!rt.finish_cloud_sync(seq1, &json!({"cancelled": true})));
    assert_eq!(rt.cloud_sync_status().state, SyncChannelState::Cancelled);
    assert!(!rt.cloud_sync_status().retryable);

    // Within throttle window (20_000 - 10_000 < 15_000), automatic request is throttled.
    assert_eq!(rt.request_cloud_sync_inner(20_000, Some(15_000)), None);

    // After throttle window (26_000 - 10_000 >= 15_000), automatic request proceeds.
    let seq2 = rt
        .request_cloud_sync_inner(26_000, Some(15_000))
        .expect("post-throttle request starts");
    assert!(!rt.finish_cloud_sync(seq2, &json!({"ok": false, "error": "iCloud offline"})));
    let failed = rt.cloud_sync_status();
    assert_eq!(failed.state, SyncChannelState::Failed);
    assert!(failed.retryable);
    assert_eq!(failed.last_error.as_deref(), Some("iCloud offline"));
    assert!(failed.pending_changes.unwrap() > 0);

    // Explicit manual retry bypasses throttle and completes cleanly.
    let seq3 = rt
        .request_cloud_sync_inner(27_000, None)
        .expect("manual retry starts");
    assert!(rt.finish_cloud_sync(
        seq3,
        &json!({"ok": true, "maxSeq": seq3, "account": "acct-1", "ops": []})
    ));
    let done = rt.cloud_sync_status();
    assert_eq!(done.state, SyncChannelState::Completed);
    assert!(!done.retryable);
    assert_eq!(done.last_error, None);
    assert_eq!(done.pending_changes, Some(0));
    assert!(done.last_success_ms.is_some());
    assert!(done.last_success_local.is_some());

    // Host unavailable marks Failed & retryable.
    *accept.lock().unwrap() = false;
    assert_eq!(rt.request_cloud_sync_inner(50_000, None), None);
    assert_eq!(rt.cloud_sync_status().state, SyncChannelState::Failed);
    assert!(rt.cloud_sync_status().retryable);
}

#[test]
fn unverified_cross_device_transports_stay_gated_off_by_default() {
    assert!(!MiseRuntime::cloud_enabled());
    assert!(!crate::pairing::enabled());
}
