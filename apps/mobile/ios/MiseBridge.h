#pragma once

#include <stdbool.h>
#include <stdint.h>

#include "../../../../ironside/platform-shells/ios/IronsideBridge.h"

#ifdef __cplusplus
extern "C" {
#endif

/// Registers `MobileApp` as the default and `"mise"` mobile app factory inside Ironside's mobile bridge.
void mise_mobile_register(void);

/// Updates responsive logical viewport width (iPhone rotation, iPad landscape Master-Detail, Split View).
void mise_mobile_set_viewport_width(float logical_width);

/// Advances active cooking timers and draft preview animations by `dt_ms`; returns true if redraw needed.
bool mise_mobile_tick(uint64_t dt_ms);

/// Pushes comma-separated OS preferred BCP-47 locales (e.g. `Locale.preferredLanguages`).
void mise_mobile_set_preferred_locales(const char *locales_csv_utf8);

/// Pushes verified StoreKit 2 Pro/Family Sharing entitlement into the live Rust runtime and UI.
void mise_mobile_set_entitlement(bool is_pro, bool family_shared);

/// Dispatches a UTF-8 JSON command (`intents.*` or `sync.*`) against SQLite `MiseRuntime`.
/// Caller must release the returned pointer with `mise_string_free`.
char *mise_mobile_dispatch_bridge_json(const char *request_utf8);

/// Frees a C string previously returned by `mise_mobile_dispatch_bridge_json`.
void mise_string_free(char *ptr);

#ifdef __cplusplus
}
#endif
