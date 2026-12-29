#ifndef IRONSIDE_NAPI_INTERNAL_H
#define IRONSIDE_NAPI_INTERNAL_H

#include <napi/native_api.h>
#include <stddef.h>
#include <stdint.h>

#include "IronsideBridge.h"

#ifdef __cplusplus
extern "C" {
#endif

IronsideAppHandle *ironside_napi_app_handle(void);
napi_value ironside_napi_install_app_handle(napi_env env, IronsideAppHandle *app);
napi_value ironside_napi_make_int32(napi_env env, int32_t value);
napi_value ironside_napi_make_int64(napi_env env, int64_t value);
napi_value ironside_napi_make_double(napi_env env, double value);
char *ironside_napi_read_utf8_arg(napi_env env, napi_value val, size_t *out_len);

/* Auto-generated in `ironside_control_napi_gen.c` via `cargo run -p ironside-xtask -- bindgen`. */
void ironside_napi_register_control_plane(napi_env env, napi_value exports);

#ifdef __cplusplus
}
#endif

#endif /* IRONSIDE_NAPI_INTERNAL_H */
