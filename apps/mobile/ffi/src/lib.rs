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

#[cfg(test)]
mod tests;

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
use mise_features::{AnimClockState, MiseScreen, MiseUiState, ThemeAppearance};
use mise_mobile_shell::MobileApp;
use mise_runtime::{MiseRuntime, dispatch_bridge_json};

// Re-export all Ironside mobile bridge C-ABI symbols into `libmise_mobile_ffi.a`.
pub use ironside_ui::mobile_bridge::*;

/// Logical width used until the native shell reports the live surface size (iPhone portrait).
const MOBILE_PLACEHOLDER_WIDTH: f32 = 390.0;

struct UiThreadHandles {
    state: Signal<MiseUiState>,
    anim: Signal<AnimClockState>,
    timer_accum_ms: u64,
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
    fn set_screen_keep_awake(&mut self, _enabled: bool) {}

    fn schedule_timer_notification(
        &mut self,
        _notification: ScheduledNotification,
    ) -> Result<(), MiseError> {
        Ok(())
    }

    fn cancel_timer_notification(&mut self, _timer_id: CookingTimerId) {}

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
}

fn runtime_slot() -> &'static Mutex<Option<MiseRuntime>> {
    SHARED_RUNTIME.get_or_init(|| Mutex::new(None))
}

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
    let (rt, _seeded) = MiseRuntime::open_default_persistent().ok()?;
    rt.install_capabilities(Box::new(MobilePlatformCapabilities::default()));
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
    let _ = catch_unwind(|| {
        ironside_ui::mobile_bridge::register_default_mobile_app_factory(create_mise_controller);
        ironside_ui::mobile_bridge::register_mobile_app_factory("mise", create_mise_controller);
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

/// Advances mobile `CookingTimer` countdowns and `DraftReview` preview animations by `dt_ms`.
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
            let clamped = dt_ms.min(1_000);
            let snap = handles.state.get_untracked();
            let mut changed = false;

            if snap.screen == MiseScreen::DraftReview {
                handles.anim.update(|clock| clock.advance(clamped));
                changed = true;
            }

            handles.timer_accum_ms = handles.timer_accum_ms.saturating_add(clamped);
            if handles.timer_accum_ms >= 1_000
                && snap.tray_timers.iter().any(|t| t.remaining_ms > 0)
            {
                let elapsed = handles.timer_accum_ms;
                handles.timer_accum_ms = 0;
                handles.state.update(|st| {
                    changed |= st.tick_timers(elapsed);
                });
            }
            changed
        })
    })
    .unwrap_or(false)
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
    for tex in mise_features::decode_builtin_dish_textures() {
        controller.preload_rgba_texture(tex.id, tex.width, tex.height, tex.rgba);
    }
    let app = MobileApp::open_default_persistent(MOBILE_PLACEHOLDER_WIDTH, ThemeAppearance::Light)
        .unwrap_or_else(|err| {
            eprintln!("mise-mobile-ffi: persistent store open failed ({err}); falling back");
            MobileApp::with_demo_viewport(
                MOBILE_PLACEHOLDER_WIDTH,
                MiseScreen::MealPlan,
                ThemeAppearance::Light,
            )
        });
    if let Some(rt) = app.state_signal().get_untracked().runtime.clone() {
        rt.install_capabilities(Box::new(MobilePlatformCapabilities::default()));
        store_shared_runtime(rt);
    }
    app.state_signal().update(MiseUiState::sync_from_runtime);
    UI_HANDLES.with(|slot| {
        *slot.borrow_mut() = Some(UiThreadHandles {
            state: app.state_signal(),
            anim: app.anim_signal(),
            timer_accum_ms: 0,
        });
    });
    controller.start(app);
    controller
}
