#ifndef MISE_BRIDGE_H
#define MISE_BRIDGE_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* C-ABI exported by `mise-mobile-ffi` (see apps/mobile/ffi/src/lib.rs). */
void mise_mobile_register(void);
void mise_mobile_set_viewport_width(float logical_width);
bool mise_mobile_tick(uint64_t dt_ms);
bool mise_mobile_handle_back(void);
void mise_mobile_set_preferred_locales(const char *locales_csv_utf8);

#ifdef __cplusplus
}
#endif

#endif /* MISE_BRIDGE_H */
