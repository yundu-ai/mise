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
