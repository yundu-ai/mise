use mise_core::{
    CookingRole, EntitlementTier, KitchenProfile, MealSlot, NoopPlatformBridge, Visibility,
};
use mise_i18n::{AppLocale, LayoutDir, LocalePreference};
use serde_json::{Value, json};

use crate::{MiseRuntime, RuntimeBootstrapOptions, dispatch_bridge_json};

#[test]
fn persistent_runtime_single_source_of_truth_survives_restart_and_runs_bridge_ops() {
    let dir = tempfile::tempdir().expect("tempdir");
    let data_dir = dir.path().join("mise-runtime-test");

    let (rt, seeded) =
        MiseRuntime::open_persistent(&data_dir, RuntimeBootstrapOptions::default()).expect("open");
    assert!(seeded);

    let snap = rt.snapshot();
    assert!(snap.recipes.len() >= 4);
    let first_recipe_id = snap.recipes[0].id;

    // 1. Onboarding profile persists through Kernel Action.
    let profile = KitchenProfile {
        role: CookingRole::FamilyPlanner,
        household_size: 3,
        dietary_tags: vec!["快手家常".into()],
        appliances: vec!["空气炸锅".into()],
        onboarding_completed: true,
        developer_mode_enabled: false,
        updated_at_ms: 0,
    };
    assert!(rt.save_kitchen_profile(&profile).applied);

    // 2. Scheduling a meal automatically updates SQLite MealPlan + ShoppingList.
    assert!(
        rt.add_meal_plan_entry(&crate::local_day(0), MealSlot::Dinner, first_recipe_id, 3.0)
            .applied
    );
    let after_plan = rt.snapshot();
    assert_eq!(after_plan.meal_plan.len(), 1);
    assert!(!after_plan.shopping_list.is_empty());

    // 3. Starting a timer pushes notification to PlatformCapabilities and advances via tick_timers.
    rt.install_capabilities(Box::new(NoopPlatformBridge::default()));
    assert!(rt.start_timer("Simmer Broth", 10, None, None).applied);
    assert!(rt.tick_timers(2_000));
    let after_tick = rt.snapshot();
    assert_eq!(after_tick.tray_timers.len(), 1);
    assert_eq!(after_tick.tray_timers[0].remaining_ms, 8_000);

    // 4. Native Intent & Sync JSON bridge talks to the exact same SQLite runtime.
    let tonight_raw = dispatch_bridge_json(
        &rt,
        &json!({ "op": "intents.tonight_meal_plan" }).to_string(),
    );
    let tonight: Value = serde_json::from_str(&tonight_raw).expect("valid json");
    assert_eq!(tonight["ok"], true);
    assert_eq!(tonight["data"].as_array().unwrap().len(), 1);

    let first_shop_id = after_plan.shopping_list[0].id.to_string();
    let toggle_raw = dispatch_bridge_json(
        &rt,
        &json!({
            "op": "intents.toggle_shopping_item",
            "params": { "id": first_shop_id, "checked": true }
        })
        .to_string(),
    );
    let toggled: Value = serde_json::from_str(&toggle_raw).expect("valid json");
    assert_eq!(toggled["ok"], true);
    assert_eq!(toggled["data"]["updated"]["isChecked"], true);
    assert_eq!(toggled["data"]["previousChecked"], false);

    // 5. Outbox peek -> ack preserves push-first-ack-later sync invariant.
    let peek_raw = dispatch_bridge_json(&rt, &json!({ "op": "sync.peek_outbox" }).to_string());
    let peek: Value = serde_json::from_str(&peek_raw).expect("valid json");
    assert_eq!(peek["ok"], true);
    let max_seq = peek["data"]["maxSeq"].as_i64().unwrap();
    assert!(max_seq > 0);
    assert!(!peek["data"]["ops"].as_array().unwrap().is_empty());

    let ack_raw = dispatch_bridge_json(
        &rt,
        &json!({ "op": "sync.ack_outbox", "params": { "maxSeq": max_seq } }).to_string(),
    );
    let ack: Value = serde_json::from_str(&ack_raw).expect("valid json");
    assert_eq!(ack["ok"], true);

    let peek_after: Value = serde_json::from_str(&dispatch_bridge_json(
        &rt,
        &json!({ "op": "sync.peek_outbox" }).to_string(),
    ))
    .unwrap();
    assert!(peek_after["data"]["ops"].as_array().unwrap().is_empty());

    // 6. Save recipe edit and reopen from disk to confirm zero split-brain drift.
    assert!(
        rt.save_recipe(
            Some(first_recipe_id),
            "Runtime Persisted Dish",
            Some("Verified across reopen"),
            snap.recipes[0].base_servings,
            Visibility::Private,
        )
        .applied
    );
    drop(rt);

    let (reopened, seeded_again) =
        MiseRuntime::open_persistent(&data_dir, RuntimeBootstrapOptions::default())
            .expect("reopen");
    assert!(!seeded_again);
    let reopened_snap = reopened.snapshot();
    assert!(reopened_snap.kitchen_profile.onboarding_completed);
    assert_eq!(reopened_snap.kitchen_profile.household_size, 3);
    assert!(
        reopened_snap
            .recipes
            .iter()
            .any(|r| r.title == "Runtime Persisted Dish")
    );
    assert_eq!(reopened_snap.meal_plan.len(), 1);
    assert!(reopened_snap.shopping_list.iter().any(|i| i.checked));
    reopened.set_entitlement_tier(EntitlementTier::Pro {
        family_shared: false,
    });
    assert!(reopened.entitlement_tier().is_pro());
}

#[test]
fn device_locale_preference_negotiates_persists_locally_and_never_touches_sync_outbox() {
    let dir = tempfile::tempdir().expect("tempdir");
    let data_dir = dir.path().join("mise-locale-test");

    let (rt, _) =
        MiseRuntime::open_persistent(&data_dir, RuntimeBootstrapOptions::default()).expect("open");

    // Unknown OS locales fall back cleanly to en-US.
    let bridge = NoopPlatformBridge {
        preferred_locales: vec!["fr-FR".into(), "de-DE".into()],
        ..Default::default()
    };
    rt.install_capabilities(Box::new(bridge));
    assert_eq!(rt.locale_preference(), LocalePreference::System);
    assert_eq!(rt.resolved_locale(), AppLocale::EnUs);
    assert_eq!(rt.i18n_context().layout_dir(), LayoutDir::Ltr);

    // Chinese regional variant negotiates to zh-CN.
    let zh_bridge = NoopPlatformBridge {
        preferred_locales: vec!["zh-Hans-SG".into(), "en-US".into()],
        ..Default::default()
    };
    rt.install_capabilities(Box::new(zh_bridge));
    assert_eq!(rt.resolved_locale(), AppLocale::ZhCn);

    // Baseline KitchenProfile + drain any initial outbox records.
    let profile_before = rt.snapshot().kitchen_profile;
    let outbox_before: Value = serde_json::from_str(&dispatch_bridge_json(
        &rt,
        &json!({ "op": "sync.peek_outbox" }).to_string(),
    ))
    .unwrap();
    let seq_before = outbox_before["data"]["maxSeq"].as_i64().unwrap_or(0);

    // Manual override beats OS preferred locales without changing KitchenProfile or sync_outbox.
    assert_eq!(
        rt.set_locale_preference(LocalePreference::Explicit(AppLocale::EnUs))
            .unwrap(),
        AppLocale::EnUs
    );
    assert_eq!(rt.resolved_locale(), AppLocale::EnUs);
    assert_eq!(rt.snapshot().kitchen_profile, profile_before);

    let outbox_after: Value = serde_json::from_str(&dispatch_bridge_json(
        &rt,
        &json!({ "op": "sync.peek_outbox" }).to_string(),
    ))
    .unwrap();
    assert_eq!(
        outbox_after["data"]["maxSeq"].as_i64().unwrap_or(0),
        seq_before
    );
    assert_eq!(
        outbox_after["data"]["ops"].as_array().unwrap().len(),
        outbox_before["data"]["ops"].as_array().unwrap().len()
    );

    // Reopen persists device-local manual override across restarts.
    drop(rt);
    let (reopened, _) = MiseRuntime::open_persistent(&data_dir, RuntimeBootstrapOptions::default())
        .expect("reopen");
    let zh_bridge2 = NoopPlatformBridge {
        preferred_locales: vec!["zh-CN".into()],
        ..Default::default()
    };
    reopened.install_capabilities(Box::new(zh_bridge2));
    assert_eq!(
        reopened.locale_preference(),
        LocalePreference::Explicit(AppLocale::EnUs)
    );
    assert_eq!(reopened.resolved_locale(), AppLocale::EnUs);

    // Switching back to System follows OS preferred locales again.
    assert_eq!(
        reopened
            .set_locale_preference(LocalePreference::System)
            .unwrap(),
        AppLocale::ZhCn
    );
    assert_eq!(reopened.resolved_locale(), AppLocale::ZhCn);
}

#[test]
fn starter_pack_seeds_in_resolved_locale_and_switching_language_never_overwrites() {
    let dir = tempfile::tempdir().expect("tempdir");

    // 1. Chinese OS cold start seeds zh-CN StarterPack.
    let zh_dir = dir.path().join("zh-start");
    let zh_cap = NoopPlatformBridge {
        preferred_locales: vec!["zh-CN".into()],
        ..Default::default()
    };
    let (zh_rt, zh_seeded) = MiseRuntime::open_persistent_with_capabilities(
        &zh_dir,
        RuntimeBootstrapOptions::default(),
        Box::new(zh_cap),
    )
    .expect("open zh");
    assert!(zh_seeded);
    let zh_recipes = zh_rt.snapshot().recipes;
    assert!(zh_recipes.iter().any(|r| r.title == "姜葱捞面"));

    // Switching language to English must NOT overwrite persisted recipes.
    zh_rt
        .set_locale_preference(LocalePreference::Explicit(AppLocale::EnUs))
        .unwrap();
    assert!(
        zh_rt
            .snapshot()
            .recipes
            .iter()
            .any(|r| r.title == "姜葱捞面")
    );

    // Explicitly reloading StarterPack after switching emits pending en-US RecipeDrafts.
    let reload = zh_rt.reload_starter_pack();
    assert!(reload.applied);
    let drafts = zh_rt.snapshot().pending_drafts;
    assert_eq!(drafts.len(), 4);
    assert!(
        drafts
            .iter()
            .any(|d| d.proposed_recipe.title == "Ginger Scallion Noodles")
    );
    assert!(
        zh_rt
            .snapshot()
            .recipes
            .iter()
            .any(|r| r.title == "姜葱捞面")
    );

    // 2. English OS cold start seeds en-US StarterPack.
    let en_dir = dir.path().join("en-start");
    let en_cap = NoopPlatformBridge {
        preferred_locales: vec!["en-US".into()],
        ..Default::default()
    };
    let (en_rt, en_seeded) = MiseRuntime::open_persistent_with_capabilities(
        &en_dir,
        RuntimeBootstrapOptions::default(),
        Box::new(en_cap),
    )
    .expect("open en");
    assert!(en_seeded);
    assert!(
        en_rt
            .snapshot()
            .recipes
            .iter()
            .any(|r| r.title == "Ginger Scallion Noodles")
    );
}

fn recording_runtime(data_dir: &std::path::Path) -> (MiseRuntime, std::sync::Arc<RecordingBridge>) {
    use std::sync::Arc;
    struct SharedBridge(Arc<RecordingBridge>);
    impl mise_core::PlatformCapabilities for SharedBridge {
        fn set_screen_keep_awake(&mut self, enabled: bool) {
            self.0.inner.lock().unwrap().set_screen_keep_awake(enabled);
        }
        fn schedule_timer_notification(
            &mut self,
            notification: mise_core::ScheduledNotification,
        ) -> Result<(), mise_core::MiseError> {
            self.0
                .inner
                .lock()
                .unwrap()
                .schedule_timer_notification(notification)
        }
        fn cancel_timer_notification(&mut self, timer_id: mise_core::CookingTimerId) {
            self.0
                .inner
                .lock()
                .unwrap()
                .cancel_timer_notification(timer_id);
        }
        fn export_to_reminders(
            &mut self,
            list_title: &str,
            items: &[String],
        ) -> Result<(), mise_core::MiseError> {
            self.0
                .inner
                .lock()
                .unwrap()
                .export_to_reminders(list_title, items)
        }
        fn fetch_native_ad(
            &self,
            placement: mise_core::NativeAdPlacement,
        ) -> Option<mise_core::NativeAdCard> {
            self.0.inner.lock().unwrap().fetch_native_ad(placement)
        }
        fn preferred_locales(&self) -> Vec<String> {
            self.0.inner.lock().unwrap().preferred_locales()
        }
    }

    let rec = Arc::new(RecordingBridge::default());
    rec.inner.lock().unwrap().enable_sample_ads = true;
    rec.inner.lock().unwrap().preferred_locales = vec!["zh-CN".into()];

    let (rt, _) = MiseRuntime::open_persistent_with_capabilities(
        data_dir,
        RuntimeBootstrapOptions::default(),
        Box::new(SharedBridge(Arc::clone(&rec))),
    )
    .expect("open");

    (rt, rec)
}

#[derive(Default)]
struct RecordingBridge {
    inner: std::sync::Mutex<NoopPlatformBridge>,
}

#[test]
fn localized_exports_timers_and_plugins_keep_live_ads_disabled() {
    let dir = tempfile::tempdir().unwrap();
    let (rt, rec) = recording_runtime(dir.path());
    let recipe_id = rt.snapshot().recipes[0].id;
    assert!(
        rt.add_meal_plan_entry("2026-12-28", MealSlot::Dinner, recipe_id, 2.0)
            .applied
    );

    // 1. zh-CN reminders export, timer notification, ad badge, and plugin slots.
    assert!(rt.export_shopping_list_to_reminders("").applied);
    assert!(rt.start_timer("Cooking Timer", 60, None, None).applied);
    let placement = mise_core::NativeAdPlacement::RecipeFeed;
    assert!(rt.fetch_native_ad(placement).is_none());
    let sample =
        mise_core::PlatformCapabilities::fetch_native_ad(&*rec.inner.lock().unwrap(), placement)
            .unwrap();
    let zh_ad = crate::l10n::localize_native_ad_card(sample, &rt.i18n_context());
    assert_eq!(zh_ad.badge_label, "推广");
    let zh_snap = rt.snapshot();
    assert!(
        zh_snap
            .detail_footer_slots
            .iter()
            .any(|s| s.contribution.title == "营养与均衡透镜")
    );

    // 2. Switch to en-US without converting raw numeric units (g/ml stay g/ml).
    rt.set_locale_preference(LocalePreference::Explicit(AppLocale::EnUs))
        .unwrap();
    assert!(rt.export_shopping_list_to_reminders("").applied);
    assert!(rt.start_timer("Cooking Timer", 60, None, None).applied);
    let placement = mise_core::NativeAdPlacement::RecipeFeed;
    assert!(rt.fetch_native_ad(placement).is_none());
    let sample =
        mise_core::PlatformCapabilities::fetch_native_ad(&*rec.inner.lock().unwrap(), placement)
            .unwrap();
    let en_ad = crate::l10n::localize_native_ad_card(sample, &rt.i18n_context());
    assert_eq!(en_ad.badge_label, "Sponsored");
    let en_snap = rt.snapshot();
    assert!(
        en_snap
            .detail_footer_slots
            .iter()
            .any(|s| s.contribution.title == "Nutrition & Balance Lens")
    );

    let guard = rec.inner.lock().unwrap();
    assert_eq!(guard.exported_reminders.len(), 2);
    assert_eq!(guard.exported_reminders[0].0, "Mise 采购清单");
    assert_eq!(guard.exported_reminders[1].0, "Mise Shopping List");
    // Raw metric units preserved verbatim on both exports.
    assert!(
        guard.exported_reminders[0]
            .1
            .iter()
            .any(|l| l.contains("g"))
    );
    assert!(
        guard.exported_reminders[1]
            .1
            .iter()
            .any(|l| l.contains("g"))
    );
    assert!(guard.scheduled[0].title.contains("计时结束：烹饪计时"));
    assert!(
        guard.scheduled[1]
            .title
            .contains("Timer done: Cooking Timer")
    );
}

#[test]
fn shopping_write_failure_rolls_back_dinner_and_outbox() {
    let dir = tempfile::tempdir().unwrap();
    let (rt, _) = MiseRuntime::open_persistent(dir.path(), Default::default()).unwrap();
    let db = rusqlite::Connection::open(dir.path().join("mise.db")).unwrap();
    let recipe = rt.snapshot().recipes[0].id;
    let entries = || {
        db.query_row("SELECT COUNT(*) FROM sync_outbox", [], |row| {
            row.get::<_, i64>(0)
        })
        .unwrap()
    };
    let before = entries();
    db.execute_batch("CREATE TRIGGER fail_shopping BEFORE INSERT ON shopping_list_items BEGIN SELECT RAISE(ABORT, 'test failure'); END;").unwrap();
    assert!(
        !rt.add_meal_plan_entry(&crate::local_day(0), MealSlot::Dinner, recipe, 2.)
            .applied
    );
    assert!(rt.snapshot().meal_plan.is_empty());
    assert_eq!(entries(), before);
    db.execute_batch("DROP TRIGGER fail_shopping").unwrap();
    assert!(
        rt.add_meal_plan_entry(&crate::local_day(0), MealSlot::Dinner, recipe, 2.)
            .applied
    );
    assert_eq!(rt.snapshot().meal_plan.len(), 1);
    assert!(!rt.snapshot().shopping_list.is_empty());
}

#[test]
fn local_midnight_crosses_year_in_the_device_timezone() {
    let before = chrono::DateTime::parse_from_rfc3339("2026-12-31T23:59:59+08:00").unwrap();
    let after = before + chrono::Duration::seconds(1);
    assert_eq!(crate::calendar_day(before, 0), "2026-12-31");
    assert_eq!(crate::calendar_day(before, 1), "2027-01-01");
    assert_eq!(crate::calendar_day(after, 0), "2027-01-01");
    assert_eq!(
        crate::calendar_day(after.with_timezone(&chrono::Utc), 0),
        "2026-12-31"
    );
}

#[test]
fn timer_controls_keep_system_alerts_in_sync() {
    let dir = tempfile::tempdir().unwrap();
    let (rt, rec) = recording_runtime(dir.path());
    assert!(rt.start_timer("汤", 60, None, None).applied);
    let id = rt.visible_timers()[0].id;
    rt.tick_timers(1250);
    assert!(rt.control_timer(id, "pause", None).applied);
    assert_eq!(rt.visible_timers()[0].remaining_ms, 58_750);
    assert!(!rt.tick_timers(60_000));
    assert!(rt.control_timer(id, "adjust", Some(5)).applied);
    assert_eq!(rec.inner.lock().unwrap().scheduled.len(), 1);
    assert!(rt.control_timer(id, "resume", None).applied);
    assert!(rt.control_timer(id, "adjust", Some(-10)).applied);
    assert_eq!(rt.visible_timers()[0].remaining_ms, 53_750);
    assert!(rt.control_timer(id, "reset", None).applied);
    let bridge = rec.inner.lock().unwrap();
    assert_eq!(
        bridge
            .scheduled
            .iter()
            .map(|n| n.fire_after_secs)
            .collect::<Vec<_>>(),
        [60, 64, 54]
    );
    assert!(bridge.scheduled.iter().all(|n| n.timer_id == id));
    assert_eq!(bridge.cancelled.last(), Some(&id));
}
