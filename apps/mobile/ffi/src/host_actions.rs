//! Lock-free-to-drain outbound host action queue and inbound media delivery C-ABI seam.
//!
//! Avoids cross-thread C function-pointer re-entrancy deadlocks: Rust enqueues small JSON
//! host directives (StoreKit 2 purchase/restore, PHPicker, Haptics, keep-awake, Live Activity
//! timers) and the thin iOS shell drains them on the main run loop via `mise_mobile_poll_host_action`.

use std::collections::VecDeque;
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, OnceLock};

use mise_core::InboxSourceKind;
use mise_features::MiseScreen;
use serde_json::{Value, json};

use crate::{UI_HANDLES, get_or_open_shared_runtime};

static HOST_ACTION_QUEUE: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();

fn queue() -> &'static Mutex<VecDeque<String>> {
    HOST_ACTION_QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub(crate) fn enqueue(payload: Value) {
    if let Ok(mut q) = queue().lock() {
        q.push_back(payload.to_string());
    }
}

pub(crate) fn enqueue_keep_awake(enabled: bool) {
    enqueue(json!({ "action": "keep_awake", "enabled": enabled }));
}

pub(crate) fn enqueue_haptic(style: &str) {
    enqueue(json!({ "action": "haptic", "style": style }));
}

pub(crate) fn enqueue_pro_purchase(product_id: &str) {
    enqueue(json!({ "action": "purchase_pro", "product_id": product_id }));
}

pub(crate) fn enqueue_restore_purchases() {
    enqueue(json!({ "action": "restore_purchases" }));
}

pub(crate) fn enqueue_media_picker(accept: &str) {
    enqueue(json!({ "action": "pick_media", "accept": accept }));
}

pub(crate) fn enqueue_timer_schedule(timer_id: &str, title: &str, fire_after_secs: u64) {
    enqueue(json!({
        "action": "timer_schedule",
        "timer_id": timer_id,
        "title": title,
        "fire_after_secs": fire_after_secs,
    }));
}

pub(crate) fn enqueue_timer_cancel(timer_id: &str) {
    enqueue(json!({ "action": "timer_cancel", "timer_id": timer_id }));
}

/// Pops the next queued JSON host action for the thin native shell, or returns NULL when empty.
/// Caller must release any non-NULL pointer via [`crate::mise_string_free`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn mise_mobile_poll_host_action() -> *mut c_char {
    catch_unwind(|| {
        let next = queue().lock().ok().and_then(|mut q| q.pop_front());
        match next {
            Some(json_str) => CString::new(json_str)
                .map(CString::into_raw)
                .unwrap_or(std::ptr::null_mut()),
            None => std::ptr::null_mut(),
        }
    })
    .unwrap_or(std::ptr::null_mut())
}

/// Delivers text/OCR content or image path captured by the native `PHPicker` / camera sheet
/// into `MiseRuntime`'s `RecipeInbox` and transitions the UI to `DraftReview`.
///
/// # Safety
/// `payload_utf8` must be a valid NUL-terminated UTF-8 string (or NULL, which is ignored).
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_mobile_deliver_picked_media(payload_utf8: *const c_char) {
    if payload_utf8.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller guarantees `payload_utf8` points to a valid NUL-terminated C string.
        let Ok(raw) = unsafe { CStr::from_ptr(payload_utf8) }.to_str() else {
            return;
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        if let Some(rt) = get_or_open_shared_runtime() {
            let receipt = rt.submit_inbox_item(InboxSourceKind::PhotoOcr, trimmed, None);
            UI_HANDLES.with(|slot| {
                if let Some(handles) = slot.borrow().as_ref() {
                    handles.state.update(|st| {
                        if let Some(msg) = receipt.message.clone() {
                            st.status_banner = Some(msg);
                        }
                        if receipt.applied {
                            st.sync_from_runtime();
                            st.screen = MiseScreen::DraftReview;
                        }
                    });
                }
            });
        }
    }));
}

/// Delivers Apple system results on the UI thread.
///
/// # Safety
/// The pointer must be null or a NUL-terminated UTF-8 JSON string for this call.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_mobile_platform_event(raw: *const c_char) {
    if raw.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: The native caller keeps this string alive for the call.
        let bytes = unsafe { CStr::from_ptr(raw) }.to_bytes();
        if let Ok(event) = serde_json::from_slice::<Value>(bytes) {
            if let Some(uri) = event["scan"].as_str() {
                let uri = uri.to_owned();
                std::thread::spawn(move || {
                    let ok = mise_runtime::pairing::join(&mise_runtime::default_data_dir(), &uri)
                        .is_ok();
                    if let Ok(mut slot) = PAIR_RESULT.lock() {
                        *slot = Some(ok);
                    }
                });
                return;
            }
            UI_HANDLES.with(|slot| {
                if let Some(h) = slot.borrow().as_ref() {
                    h.state.update(|st| st.platform_event(&event));
                }
            });
        }
    }));
}

/// Automatically registers Mise as the default Ironside mobile app when `libmise_mobile_ffi.so`
/// is loaded on HarmonyOS (`aarch64-unknown-linux-ohos`), so `IronsideHostView` launches Mise
/// directly without extra N-API boilerplate.
#[cfg(target_env = "ohos")]
#[allow(unsafe_code)]
#[unsafe(link_section = ".init_array")]
#[used]
static MISE_OHOS_AUTO_REGISTER: extern "C" fn() = crate::mise_mobile_register;

static PAIR_RESULT: Mutex<Option<bool>> = Mutex::new(None);

pub(crate) fn poll_pairing(state: ironside_reactivity::Signal<mise_features::MiseUiState>) -> bool {
    if let Some(ok) = PAIR_RESULT.lock().ok().and_then(|mut result| result.take()) {
        state.update(|s| s.platform_event(&json!({"event":"paired","ok":ok})));
        true
    } else {
        false
    }
}

/// Handles the host system back gesture (Android back button / predictive back).
/// Returns `true` when the in-app screen stack already moved back (the caller should redraw);
/// returns `false` when there is nowhere in-app to return to and the OS may leave the app.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn mise_mobile_handle_back() -> bool {
    catch_unwind(|| {
        UI_HANDLES.with(|slot| {
            let borrow = slot.borrow();
            let Some(handles) = borrow.as_ref() else {
                return false;
            };
            let snap = handles.state.get_untracked();
            if snap.needs_onboarding() {
                return false;
            }
            let target = match snap.screen {
                MiseScreen::RecipeDetail => Some(MiseScreen::Library),
                MiseScreen::EditRecipe | MiseScreen::Cooking => {
                    if snap.selected_recipe_id.is_some() {
                        Some(MiseScreen::RecipeDetail)
                    } else {
                        Some(MiseScreen::Library)
                    }
                }
                MiseScreen::DraftReview => Some(MiseScreen::InboxSync),
                _ => None,
            };
            let Some(target) = target else {
                return false;
            };
            handles.state.update(|st| {
                if st.screen == MiseScreen::Cooking {
                    if let Some(rt) = st.runtime.as_ref() {
                        rt.set_screen_keep_awake(false);
                    }
                }
                st.screen = target;
            });
            true
        })
    })
    .unwrap_or(false)
}
