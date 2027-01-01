//! Static-library C-ABI bridge for iOS / Android / HarmonyOS shells (zero `winit`, zero Web DOM).
//!
//! Exposes:
//! - Ironside mobile rendering & input C-ABI (`pub use ironside_ui::mobile_bridge::*`)
//! - `mise_mobile_register()` mounting `MobileApp` + `MiseRuntime` + dish texture preload
//! - `mise_mobile_set_viewport_width(f32)` for live iPhone/iPad orientation & split-view adaptation
//! - `mise_mobile_tick(u64)` driving `CookingTimer` countdowns and draft animations on mobile
//! - `mise_mobile_set_entitlement(bool, bool)` pushing StoreKit 2 Pro/Family Sharing state
//! - `mise_mobile_dispatch_bridge_json(*const c_char)` + `mise_string_free(*mut c_char)` backing
//!   Apple `AppIntents`, `CloudKitSyncTransport`, and cold-launch headless queries against SQLite.

mod covers;
mod host_actions;
#[cfg(feature = "lan-rehearsal")]
mod rehearsal;
mod perf;

#[cfg(test)]
mod tests;

pub use host_actions::{
    mise_mobile_deliver_picked_media, mise_mobile_handle_back, mise_mobile_platform_event,
    mise_mobile_poll_host_action,
};
pub use perf::{
    mise_mobile_perf_action, mise_mobile_perf_reset_data_dir, mise_mobile_perf_seed_base,
    mise_mobile_perf_seed_tier,
};

use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, OnceLock};

use ironside_reactivity::Signal;
use ironside_ui::AppController;
use mise_core::{
    CookingTimerId, EntitlementTier, MiseError, NativeAdCard, NativeAdPlacement,
    PlatformCapabilities, ScheduledNotification,
};
use mise_features::{MiseScreen, MiseUiState, ThemeAppearance};
use mise_mobile_shell::MobileApp;
use mise_runtime::{MiseRuntime, dispatch_bridge_json};

// Re-export all Ironside mobile bridge C-ABI symbols into `libmise_mobile_ffi.a`.
pub use ironside_ui::mobile_bridge::*;

/// Logical width used until the native shell reports the live surface size (iPhone portrait).
const MOBILE_PLACEHOLDER_WIDTH: f32 = 390.0;

struct UiThreadHandles {
    state: Signal<MiseUiState>,

    timer_accum_ms: u64,
    covers: covers::Loader,
}

thread_local! {
    static UI_HANDLES: RefCell<Option<UiThreadHandles>> = const { RefCell::new(None) };
}

static SHARED_RUNTIME: OnceLock<Mutex<Option<MiseRuntime>>> = OnceLock::new();
static OS_PREFERRED_LOCALES: OnceLock<Mutex<Vec<String>>> = OnceLock::new();

fn os_locales_slot() -> &'static Mutex<Vec<String>> {
    OS_PREFERRED_LOCALES.get_or_init(|| Mutex::new(Vec::new()))
}

fn current_os_preferred_locales() -> Vec<String> {
    os_locales_slot()
        .lock()
        .map(|v| v.clone())
        .unwrap_or_default()
}

#[derive(Debug, Default)]
struct MobilePlatformCapabilities {
    entitlement: EntitlementTier,
}

impl PlatformCapabilities for MobilePlatformCapabilities {
    fn set_screen_keep_awake(&mut self, enabled: bool) {
        host_actions::enqueue_keep_awake(enabled);
    }

    fn schedule_timer_notification(
        &mut self,
        notification: ScheduledNotification,
    ) -> Result<(), MiseError> {
        host_actions::enqueue_timer_schedule(
            &notification.timer_id.0.to_string(),
            &notification.title,
            notification.fire_after_secs,
        );
        Ok(())
    }

    fn cancel_timer_notification(&mut self, timer_id: CookingTimerId) {
        host_actions::enqueue_timer_cancel(&timer_id.0.to_string());
    }

    fn entitlement_tier(&self) -> EntitlementTier {
        self.entitlement
    }

    fn set_entitlement_tier(&mut self, tier: EntitlementTier) {
        self.entitlement = tier;
    }

    fn fetch_native_ad(&self, placement: NativeAdPlacement) -> Option<NativeAdCard> {
        (!self.entitlement.is_pro()).then(|| NativeAdCard::sponsored_sample(placement))
    }

    fn preferred_locales(&self) -> Vec<String> {
        current_os_preferred_locales()
    }

    fn trigger_haptic(&mut self, style: &str) {
        host_actions::enqueue_haptic(style);
    }

    fn export_to_reminders(&mut self, title: &str, items: &[String]) -> Result<(), MiseError> {
        host_actions::enqueue(
            serde_json::json!({"action":"reminders","title":title,"items":items}),
        );
        Ok(())
    }
    fn share_text(&mut self, text: &str) -> Result<(), MiseError> {
        host_actions::enqueue(serde_json::json!({"action":"share","text":text}));
        Ok(())
    }
    fn request_cloud_sync(&mut self, batch: &str) -> bool {
        host_actions::enqueue(serde_json::json!({"action":"cloud_sync","batch":batch}));
        true
    }

    fn request_pairing(&mut self) -> bool {
        host_actions::enqueue(serde_json::json!({"action":"scan"}));
        true
    }
    fn request_pro_purchase(&mut self, product_id: &str) {
        host_actions::enqueue_pro_purchase(product_id);
    }

    fn request_restore_purchases(&mut self) {
        host_actions::enqueue_restore_purchases();
    }

    fn request_media_picker(&mut self, accept: &str) {
        host_actions::enqueue_media_picker(accept);
    }
}

fn runtime_slot() -> &'static Mutex<Option<MiseRuntime>> {
    SHARED_RUNTIME.get_or_init(|| Mutex::new(None))
}

#[cfg(test)]
fn store_shared_runtime(rt: MiseRuntime) {
    if let Ok(mut guard) = runtime_slot().lock() {
        *guard = Some(rt);
    }
}

/// Returns the active `MiseRuntime`, lazily opening the persistent SQLite store on cold launches
/// (e.g. background Siri `AppIntents` or CloudKit sync before a UI scene connects).
fn get_or_open_shared_runtime() -> Option<MiseRuntime> {
    let mut guard = runtime_slot().lock().ok()?;
    if let Some(rt) = guard.as_ref() {
        return Some(rt.clone());
    }
    let (rt, _seeded) = MiseRuntime::open_persistent_with_capabilities(
        perf::active_data_dir(),
        Default::default(),
        Box::new(MobilePlatformCapabilities::default()),
    )
    .ok()?;
    *guard = Some(rt.clone());
    Some(rt)
}

/// Pushes ordered OS preferred BCP-47 locales (comma-separated, e.g. from `Locale.preferredLanguages`)
/// into the live Rust runtime. Device-local; never modifies `KitchenProfile`.
///
/// # Safety
/// `locales_csv_utf8` must be NULL or a valid NUL-terminated UTF-8 C string.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_mobile_set_preferred_locales(locales_csv_utf8: *const c_char) {
    if locales_csv_utf8.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller guarantees valid NUL-terminated UTF-8 C string.
        let Ok(raw) = unsafe { CStr::from_ptr(locales_csv_utf8) }.to_str() else {
            return;
        };
        let parsed: Vec<String> = raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        if let Ok(mut slot) = os_locales_slot().lock() {
            *slot = parsed;
        }
        UI_HANDLES.with(|slot| {
            if let Some(handles) = slot.borrow().as_ref() {
                handles.state.update(MiseUiState::sync_from_runtime);
            }
        });
    }));
}

/// Registers `MobileApp` as both the default and `"mise"` named mobile app factory.
/// Call once in `MiseAppDelegate` before creating `IronsideViewController(registeredAppName: "mise")`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn mise_mobile_register() {
    #[cfg(target_env = "ohos")]
    install_ohos_panic_hook();
    let _ = catch_unwind(|| {
        ironside_ui::mobile_bridge::register_default_mobile_app_factory(create_mise_controller);
        ironside_ui::mobile_bridge::register_mobile_app_factory("mise", create_mise_controller);
    });
}

#[cfg(target_env = "ohos")]
#[allow(unsafe_code)]
fn install_ohos_panic_hook() {
    #[link(name = "hilog_ndk.z")]
    unsafe extern "C" {
        fn OH_LOG_Print(
            log_type: i32,
            level: i32,
            domain: u32,
            tag: *const c_char,
            fmt: *const c_char,
            ...
        ) -> i32;
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            let msg = format!("{info}");
            if let Ok(c_msg) = CString::new(msg.replace('%', "%%")) {
                // LOG_APP = 0, LOG_ERROR = 6
                unsafe {
                    OH_LOG_Print(
                        0,
                        6,
                        0xD001,
                        c"MISE_PANIC".as_ptr(),
                        c"%{public}s".as_ptr(),
                        c_msg.as_ptr(),
                    );
                }
            }
        }));
    });
}

/// Updates the active mobile viewport width in logical points (for rotation, iPad landscape
/// Master-Detail activation, Split View, and Stage Manager). Must be called on the UI thread.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn mise_mobile_set_viewport_width(logical_width: f32) {
    if !logical_width.is_finite() || logical_width <= 0.0 {
        return;
    }
    let _ = catch_unwind(|| {
        UI_HANDLES.with(|slot| {
            if let Some(handles) = slot.borrow().as_ref() {
                handles.state.update(|st| st.viewport_width = logical_width);
            }
        });
    });
}

/// Pushes device-local safe-area vertical insets (logical points) into `MiseUiState` so
/// edge-to-edge scrolling content starts clear of the status bar and clears the floating TabBar.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn mise_mobile_set_safe_area(top: f32, bottom: f32) {
    let top = if top.is_finite() { top.max(0.0) } else { 0.0 };
    let bottom = if bottom.is_finite() {
        bottom.max(0.0)
    } else {
        0.0
    };
    let _ = catch_unwind(|| {
        UI_HANDLES.with(|slot| {
            if let Some(handles) = slot.borrow().as_ref() {
                if handles.state.with_untracked(|snap| {
                    (snap.safe_area_top - top).abs() >= 0.5
                        || (snap.safe_area_bottom - bottom).abs() >= 0.5
                }) {
                    handles.state.update(|st| {
                        st.safe_area_top = top;
                        st.safe_area_bottom = bottom;
                    });
                }
            }
        });
    });
}

/// Pushes the active primary tab index from the native iOS TabBar into `MiseUiState`.
/// Mapping: `0=MealPlan`, `1=Shopping`, `2=Library`, `3=InboxSync`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn mise_mobile_set_screen(tab_index: i32) {
    let target = match tab_index {
        0 => MiseScreen::MealPlan,
        1 => MiseScreen::Shopping,
        2 => MiseScreen::Library,
        3 => MiseScreen::InboxSync,
        _ => return,
    };
    let _ = catch_unwind(|| {
        UI_HANDLES.with(|slot| {
            if let Some(handles) = slot.borrow().as_ref() {
                let current = handles.state.with_untracked(|s| s.screen);
                if current != target {
                    handles.state.update(|st| st.screen = target);
                }
            }
        });
    });
}

/// Returns the active primary tab index (`0..=3`) for synchronizing the native iOS TabBar,
/// or `-1` when the TabBar should stay hidden (e.g. `Cooking` focus mode or full-screen onboarding).
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn mise_mobile_active_tab() -> i32 {
    catch_unwind(|| {
        UI_HANDLES.with(|slot| {
            let borrow = slot.borrow();
            let Some(handles) = borrow.as_ref() else {
                return -1;
            };
            handles.state.with_untracked(|snap| {
                if snap.needs_onboarding() && snap.screen == MiseScreen::MealPlan {
                    return -1;
                }
                match snap.screen {
                    MiseScreen::MealPlan => 0,
                    MiseScreen::Shopping => 1,
                    MiseScreen::Library | MiseScreen::RecipeDetail | MiseScreen::EditRecipe => 2,
                    MiseScreen::InboxSync | MiseScreen::DraftReview => 3,
                    MiseScreen::Cooking | MiseScreen::Paywall => -1,
                }
            })
        })
    })
    .unwrap_or(-1)
}

fn accumulate_tick(accum: &mut u64, running: bool, elapsed: u64) -> Option<u64> {
    if !running {
        *accum = 0;
        return None;
    }
    *accum = accum.saturating_add(elapsed);
    (*accum >= 1000).then(|| std::mem::take(accum))
}

/// Advances mobile countdowns by the elapsed interval, including suspended time.
/// Returns `true` when any UI signal changed and a redraw should be scheduled.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn mise_mobile_tick(dt_ms: u64) -> bool {
    catch_unwind(|| {
        UI_HANDLES.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(handles) = borrow.as_mut() else {
                return false;
            };
            let running = handles.state.with_untracked(|s| {
                s.tray_timers
                    .iter()
                    .any(|t| t.status == mise_core::TimerStatus::Running)
            });
            let mut changed = host_actions::poll_pairing(handles.state);
            if let Some(elapsed) = accumulate_tick(&mut handles.timer_accum_ms, running, dt_ms) {
                handles
                    .state
                    .update(|st| changed |= st.tick_timers(elapsed));
            }
            changed
        })
    })
    .unwrap_or(false)
}

/// Pushes the verified native StoreKit 2 / billing entitlement tier into `MiseRuntime` and UI.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn mise_mobile_set_entitlement(is_pro: bool, family_shared: bool) {
    let _ = catch_unwind(|| {
        let tier = if is_pro {
            EntitlementTier::Pro { family_shared }
        } else {
            EntitlementTier::Free
        };
        if let Some(rt) = get_or_open_shared_runtime() {
            rt.set_entitlement_tier(tier);
        }
        UI_HANDLES.with(|slot| {
            if let Some(handles) = slot.borrow().as_ref() {
                handles.state.update(|st| st.set_entitlement(tier));
            }
        });
    });
}

/// Executes a UTF-8 JSON bridge command (`intents.*` or `sync.*`) against the live SQLite
/// `MiseRuntime` and returns a newly allocated UTF-8 JSON C string.
///
/// # Safety
/// - `request_utf8` must be a valid NUL-terminated UTF-8 string pointer (or NULL, which returns
///   an error JSON envelope).
/// - The returned pointer must be released exactly once via [`mise_string_free`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_mobile_dispatch_bridge_json(
    request_utf8: *const c_char,
) -> *mut c_char {
    let response = catch_unwind(AssertUnwindSafe(|| {
        if request_utf8.is_null() {
            return r#"{"ok":false,"error":"null request pointer"}"#.to_string();
        }
        // SAFETY: Caller guarantees `request_utf8` points to a valid NUL-terminated C string.
        let req_str = match unsafe { CStr::from_ptr(request_utf8) }.to_str() {
            Ok(s) => s,
            Err(_) => return r#"{"ok":false,"error":"invalid utf-8 request"}"#.to_string(),
        };
        let Some(rt) = get_or_open_shared_runtime() else {
            return r#"{"ok":false,"error":"failed to open persistent MiseRuntime"}"#.to_string();
        };
        let reply = dispatch_bridge_json(&rt, req_str);
        // Refresh mounted UI state if called on the UI thread after a mutating intent/sync op.
        UI_HANDLES.with(|slot| {
            if let Some(handles) = slot.borrow().as_ref() {
                handles.state.update(MiseUiState::sync_from_runtime);
            }
        });
        reply
    }))
    .unwrap_or_else(|_| r#"{"ok":false,"error":"panic across FFI boundary"}"#.to_string());

    CString::new(response)
        .unwrap_or_else(|_| CString::new(r#"{"ok":false,"error":"nul byte in response"}"#).unwrap())
        .into_raw()
}

/// Releases a C string returned by [`mise_mobile_dispatch_bridge_json`].
///
/// # Safety
/// `ptr` must be NULL or a pointer previously returned by [`mise_mobile_dispatch_bridge_json`]
/// that has not yet been freed.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mise_string_free(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller guarantees `ptr` originated from `CString::into_raw` in this library.
        drop(unsafe { CString::from_raw(ptr) });
    }));
}

fn create_mise_controller() -> AppController {
    let mut controller = AppController::new();
    controller.set_edge_to_edge_top(true);
    for tex in mise_features::decode_builtin_dish_textures() {
        controller.preload_rgba_texture(tex.id, tex.width, tex.height, tex.rgba);
    }
    let state = if let Some(rt) = get_or_open_shared_runtime() {
        MiseUiState::from_runtime(rt, MOBILE_PLACEHOLDER_WIDTH, ThemeAppearance::Light)
    } else {
        MiseUiState::storage_error(MOBILE_PLACEHOLDER_WIDTH)
    };
    let app = MobileApp::new(Signal::new(state));
    app.state_signal().update(|st| st.index_cover_widths());
    UI_HANDLES.with(|slot| {
        *slot.borrow_mut() = Some(UiThreadHandles {
            state: app.state_signal(),

            timer_accum_ms: 0,
            covers: covers::Loader::default(),
        });
    });
    controller.start(app);
    controller
}
