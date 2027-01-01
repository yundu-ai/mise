#pragma once

#include <stdbool.h>
#include <stdint.h>

#include "../../../../ironside/platform-shells/ios/IronsideBridge.h"

#ifdef __cplusplus
extern "C" {
#endif

/// Registers `MobileApp` as the default and `"mise"` mobile app factory inside Ironside's mobile bridge.
void mise_mobile_register(void);
void mise_mobile_platform_event(const char *json);
void mise_mobile_load_covers(IronsideAppHandle *handle);

/// Updates responsive logical viewport width (iPhone rotation, iPad landscape Master-Detail, Split View).
void mise_mobile_set_viewport_width(float logical_width);

/// Pushes device-local safe-area vertical insets (logical points) for edge-to-edge scrolling.
void mise_mobile_set_safe_area(float top, float bottom);

/// Pushes the active primary tab index (`0=MealPlan`, `1=Shopping`, `2=Library`, `3=InboxSync`).
void mise_mobile_set_screen(int32_t tab_index);

/// Returns the active primary tab index (`0..=3`), or `-1` when the TabBar should stay hidden.
int32_t mise_mobile_active_tab(void);

/// Advances active cooking timers and draft preview animations by `dt_ms`; returns true if redraw needed.
bool mise_mobile_tick(uint64_t dt_ms);

/// Pushes comma-separated OS preferred BCP-47 locales (e.g. `Locale.preferredLanguages`).
void mise_mobile_set_preferred_locales(const char *locales_csv_utf8);

/// Pushes verified StoreKit 2 Pro/Family Sharing entitlement into the live Rust runtime and UI.
void mise_mobile_set_entitlement(bool is_pro, bool family_shared);

/// Dispatches a UTF-8 JSON command (`intents.*` or `sync.*`) against SQLite `MiseRuntime`.
/// Caller must release the returned pointer with `mise_string_free`.
char *mise_mobile_dispatch_bridge_json(const char *request_utf8);

/// Frees a C string previously returned by `mise_mobile_dispatch_bridge_json` or
/// `mise_mobile_poll_host_action`.
void mise_string_free(char *ptr);

/// Pops the next queued JSON host directive (StoreKit 2 purchase/restore, PHPicker, Haptics,
/// keep-awake, Live Activity timer) or returns NULL when idle.
char *mise_mobile_poll_host_action(void);

/// Delivers photo path or OCR text picked by the native iOS photo/camera sheet into `RecipeInbox`.
void mise_mobile_deliver_picked_media(const char *payload_utf8);

/// Controlled isolated-database performance harness helpers (active only under `--mise-perf-bench`).
bool mise_mobile_perf_seed_base(const char *dir_utf8);
bool mise_mobile_perf_seed_tier(const char *dir_utf8, uint32_t count);
bool mise_mobile_perf_reset_data_dir(const char *dir_utf8);
bool mise_mobile_perf_action(const char *action_utf8);
/// Only linked in builds with the lan-rehearsal Cargo feature.
bool mise_lan_rehearse(const char *path, const char *stage);

#ifdef __cplusplus
}
#endif
