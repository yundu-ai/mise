static RUNTIME_TEST: std::sync::Mutex<()> = std::sync::Mutex::new(());

use std::ffi::{CStr, CString};

use mise_runtime::{MiseRuntime, RuntimeBootstrapOptions};
use serde_json::{Value, json};

use crate::{
    mise_mobile_dispatch_bridge_json, mise_mobile_set_entitlement, mise_string_free,
    store_shared_runtime,
};

#[test]
#[allow(unsafe_code)]
fn c_abi_json_bridge_serves_real_sqlite_queries_and_handles_null_safely() {
    let _guard = RUNTIME_TEST.lock().unwrap();
    let dir = tempfile::tempdir().expect("tempdir");
    let (rt, _) = MiseRuntime::open_persistent(
        dir.path().join("ffi-db"),
        RuntimeBootstrapOptions::default(),
    )
    .expect("open runtime");
    store_shared_runtime(rt.clone());

    // 1. Null pointer returns clean JSON error without crashing.
    // SAFETY: NULL is explicitly permitted by `mise_mobile_dispatch_bridge_json`.
    let null_ptr = unsafe { mise_mobile_dispatch_bridge_json(std::ptr::null()) };
    assert!(!null_ptr.is_null());
    // SAFETY: `null_ptr` was allocated by `mise_mobile_dispatch_bridge_json`.
    let null_resp: Value =
        serde_json::from_str(unsafe { CStr::from_ptr(null_ptr) }.to_str().unwrap()).unwrap();
    // SAFETY: Releasing pointer once.
    unsafe { mise_string_free(null_ptr) };
    assert_eq!(null_resp["ok"], false);

    // 2. Real SQLite recipe query via C-ABI returns seeded StarterPack dishes.
    let req = CString::new(
        json!({ "op": "intents.suggested_recipes", "params": { "limit": 10 } }).to_string(),
    )
    .unwrap();
    // SAFETY: Valid NUL-terminated UTF-8 string.
    let res_ptr = unsafe { mise_mobile_dispatch_bridge_json(req.as_ptr()) };
    // SAFETY: Allocated by `mise_mobile_dispatch_bridge_json`.
    let resp: Value =
        serde_json::from_str(unsafe { CStr::from_ptr(res_ptr) }.to_str().unwrap()).unwrap();
    // SAFETY: Releasing pointer once.
    unsafe { mise_string_free(res_ptr) };
    assert_eq!(resp["ok"], true);
    assert!(resp["data"].as_array().unwrap().len() >= 4);

    // 3. StoreKit 2 entitlement push updates live runtime tier.
    mise_mobile_set_entitlement(true, true);
    assert!(rt.entitlement_tier().is_pro());
    // A background intent may own the runtime without any mounted UI.
    std::fs::write(dir.path().join(".performance"), []).unwrap();
    let path = CString::new(dir.path().to_str().unwrap()).unwrap();
    // SAFETY: path points to a valid C string for this entire call.
    let switched = unsafe { crate::mise_mobile_perf_reset_data_dir(path.as_ptr()) };
    let cached = crate::runtime_slot().lock().unwrap().take();
    assert!(!switched);
    assert!(cached.is_some());
}

#[test]
fn idle_ticks_never_count_against_the_first_timer_and_background_elapsed_is_kept() {
    let mut ms = 0;
    for _ in 0..240 {
        assert_eq!(super::accumulate_tick(&mut ms, false, 250), None);
    }
    for _ in 0..3 {
        assert_eq!(super::accumulate_tick(&mut ms, true, 250), None);
    }
    assert_eq!(super::accumulate_tick(&mut ms, true, 250), Some(1000));
    assert_eq!(super::accumulate_tick(&mut ms, true, 61000), Some(61000));
}

#[test]
fn back_before_onboarding_preserves_draft_and_search_across_tabs() {
    use crate::{UI_HANDLES, UiThreadHandles, host_actions::mise_mobile_handle_back};
    use mise_features::{MiseScreen, MiseUiState, ThemeAppearance};
    let dir = tempfile::tempdir().unwrap();
    let mut s = MiseUiState::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap();
    s.set_search_query("米饭");
    s.submit_inbox_capture("青菜\n盐少许");
    let draft = s.pending_drafts[0].id;
    s.review(draft);
    s.edit_form.steps = "分两次翻炒".into();
    let state = ironside_reactivity::Signal::new(s);
    UI_HANDLES.with(|slot| {
        slot.replace(Some(UiThreadHandles {
            state,
            timer_accum_ms: 0,
            covers: Default::default(),
        }))
    });
    assert!(mise_mobile_handle_back());
    assert_eq!(state.get_untracked().screen, MiseScreen::DraftReview);
    assert!(mise_mobile_handle_back());
    assert_eq!(state.get_untracked().screen, MiseScreen::InboxSync);
    assert!(!mise_mobile_handle_back());
    state.update(|s| s.review(draft));
    assert_eq!(state.get_untracked().edit_form.steps, "分两次翻炒");
    assert_eq!(state.get_untracked().search_query, "米饭");
    UI_HANDLES.with(|slot| slot.take());
}

#[test]
fn perf_seed_base_requires_sentinel_and_seeds_isolated_sqlite() {
    let dir = tempfile::tempdir().expect("tempdir");
    // Refuses to touch any directory without a `.performance` sentinel.
    assert!(!crate::perf::seed_base_dir(dir.path()));
    std::fs::write(dir.path().join(".performance"), b"").expect("sentinel");
    assert!(!crate::perf::seed_tier(dir.path(), 341));
    assert!(!dir.path().join("mise.db").exists());
    assert!(crate::perf::seed_base_dir(dir.path()));
    assert!(dir.path().join("mise.db").is_file());
    assert!(!crate::perf::seed_base_dir(dir.path()));
}

#[test]
#[allow(unsafe_code)]
fn perf_reset_releases_the_previous_benchmark_signal() {
    let _guard = RUNTIME_TEST.lock().unwrap();
    use crate::{UI_HANDLES, UiThreadHandles, mise_mobile_perf_reset_data_dir};
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(".performance"), []).unwrap();
    let path = CString::new(dir.path().to_str().unwrap()).unwrap();
    let state = ironside_reactivity::Signal::new(mise_features::demo::build_demo_state());
    // SAFETY: path is a live C string naming an isolated benchmark directory.
    assert!(unsafe { mise_mobile_perf_reset_data_dir(path.as_ptr()) });
    UI_HANDLES.with(|slot| {
        slot.replace(Some(UiThreadHandles {
            state,
            timer_accum_ms: 0,
            covers: Default::default(),
        }))
    });
    assert!(!state.is_disposed());
    // SAFETY: no mounted controller remains and null clears the override.
    assert!(unsafe { mise_mobile_perf_reset_data_dir(std::ptr::null()) });
    assert!(state.is_disposed());
    assert!(UI_HANDLES.with(|slot| slot.borrow().is_none()));
}

#[test]
#[allow(unsafe_code)]
fn benchmark_actions_cannot_edit_an_ordinary_ui_session() {
    use crate::{UI_HANDLES, UiThreadHandles};
    let _guard = RUNTIME_TEST.lock().unwrap();
    let state = ironside_reactivity::Signal::new(mise_features::demo::build_demo_state());
    state.update(|s| s.set_search_query("保留我的搜索"));
    UI_HANDLES.with(|slot| {
        slot.replace(Some(UiThreadHandles {
            state,
            timer_accum_ms: 0,
            covers: Default::default(),
        }))
    });
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(".performance"), []).unwrap();
    let path = CString::new(dir.path().to_str().unwrap()).unwrap();
    // SAFETY: the path lives across this call and names an isolated test directory.
    let switched = unsafe { crate::mise_mobile_perf_reset_data_dir(path.as_ptr()) };
    // SAFETY: the string literal is NUL-terminated and lives for the entire call.
    let accepted = unsafe { crate::mise_mobile_perf_action(c"input".as_ptr()) };
    UI_HANDLES.with(|slot| slot.take());
    let query = state.with_untracked(|s| s.search_query.clone());
    state.dispose();
    assert!(!switched);
    assert!(!accepted);
    assert_eq!(query, "保留我的搜索");
}

#[test]
fn benchmark_tier_reopens_with_complete_recipes_and_a_planned_dinner() {
    for size in [4, 340, 3000] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(".performance"), []).unwrap();
        assert!(crate::perf::seed_tier(dir.path(), size));
        let (rt, _) = MiseRuntime::open_persistent(dir.path(), Default::default()).unwrap();
        let snapshot = rt.snapshot();
        assert_eq!(snapshot.recipes.len(), size as usize);
        assert_eq!(snapshot.meal_plan.len(), 1);
        assert!(!snapshot.shopping_list.is_empty());
        if size > 4 {
            let title = format!("测试菜 {:04}", size - 1);
            let recipe = snapshot.recipes.iter().find(|r| r.title == title).unwrap();
            assert_eq!(recipe.ingredients[0].name, "青菜");
            assert_eq!(recipe.ingredients[0].quantity, Some(200.0));
            assert_eq!(recipe.ingredients[0].unit.as_deref(), Some("g"));
            assert_eq!(recipe.steps[0].instruction, "煮熟");
        }
    }
}

#[test]
#[allow(unsafe_code)]
fn apple_notification_uuid_reopens_persisted_step_through_c_abi() {
    use crate::{UI_HANDLES, UiThreadHandles, mise_mobile_platform_event};
    use mise_features::{MiseScreen, MiseUiState, ThemeAppearance};

    let dir = tempfile::tempdir().unwrap();
    let open = || MiseUiState::open_persistent(dir.path(), 390., ThemeAppearance::Light).unwrap();
    let mut before = open();
    let recipe = before
        .recipes
        .iter()
        .find(|r| r.steps.len() > 1)
        .unwrap()
        .id;
    before.start_cooking(recipe, 3.);
    before.active_cook_step = 1;
    before.start_step_timer("小火慢炖", 120);
    let id = before.tray_timers[0].id.to_string().to_uppercase();
    drop(before);

    let state = ironside_reactivity::Signal::new(open());
    UI_HANDLES.with(|slot| {
        slot.replace(Some(UiThreadHandles {
            state,
            timer_accum_ms: 0,
            covers: Default::default(),
        }))
    });
    let event = CString::new(json!({"event":"timer-open","timer_id":id}).to_string()).unwrap();
    // SAFETY: event owns the UTF-8 C string until the synchronous call returns.
    unsafe { mise_mobile_platform_event(event.as_ptr()) };
    UI_HANDLES.with(|slot| slot.take());
    let after = state.get_untracked();
    assert_eq!(after.screen, MiseScreen::Cooking);
    assert_eq!(after.selected_recipe_id, Some(recipe));
    assert_eq!(after.active_cook_step, 1);
    assert_eq!(after.detail_servings, 3.);
}

#[test]
#[allow(unsafe_code)]
fn isolated_timer_reports_its_own_recipe_and_step_after_leaving_cooking() {
    use crate::{MobilePlatformCapabilities, UI_HANDLES, UiThreadHandles};
    use mise_features::{MiseUiState, ThemeAppearance};
    let _guard = RUNTIME_TEST.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(".performance"), []).unwrap();
    let path = CString::new(dir.path().to_str().unwrap()).unwrap();
    // SAFETY: isolated directory with live NUL-terminated path.
    assert!(unsafe { crate::mise_mobile_perf_reset_data_dir(path.as_ptr()) });
    let s = MiseUiState::open_persistent_with_capabilities(
        dir.path(),
        390.,
        ThemeAppearance::Light,
        Box::new(MobilePlatformCapabilities::default()),
    )
    .unwrap();
    let state = ironside_reactivity::Signal::new(s);
    UI_HANDLES.with(|slot| {
        slot.replace(Some(UiThreadHandles {
            state,
            timer_accum_ms: 0,
            covers: Default::default(),
        }))
    });
    // SAFETY: static NUL-terminated string.
    let started = unsafe { crate::mise_mobile_perf_action(c"timer-test".as_ptr()) };
    let snap = state.get_untracked();
    let mut schedule = Value::Null;
    loop {
        let raw = crate::host_actions::mise_mobile_poll_host_action();
        if raw.is_null() {
            break;
        }
        // SAFETY: the queue returns an owned C string, released exactly once.
        let event: Value = unsafe {
            let result = serde_json::from_slice(CStr::from_ptr(raw).to_bytes()).unwrap();
            mise_string_free(raw);
            result
        };
        if event["action"] == "timer_schedule" {
            schedule = event;
        }
    }
    // SAFETY: null resets the isolated directory.
    assert!(unsafe { crate::mise_mobile_perf_reset_data_dir(std::ptr::null()) });
    assert!(started);
    let r = snap.selected_recipe().unwrap();
    assert_eq!(schedule["recipe_id"], json!(r.id));
    assert_eq!(schedule["recipe_title"], r.title);
    assert_eq!(schedule["step_index"], 1);
    assert_eq!(schedule["step_label"], r.steps[1].instruction);
    assert_eq!(schedule["fire_after_secs"], 60);
    assert!(snap.cooking_id.is_none());
}
