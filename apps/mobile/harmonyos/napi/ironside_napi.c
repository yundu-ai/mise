#include <ace/xcomponent/native_interface_xcomponent.h>
#include <napi/native_api.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "IronsideBridge.h"
#include "ironside_napi_internal.h"

extern void mise_mobile_set_safe_area(float top, float bottom);
extern void mise_mobile_set_viewport_width(float logical_width);
extern bool mise_mobile_handle_back(void);
extern bool mise_mobile_tick(uint64_t dt_ms);
extern void mise_mobile_set_preferred_locales(const char *locales_csv_utf8);

typedef struct IronsideOhosState {
    IronsideAppHandle *app;
    void *native_window;
    uint32_t surface_width;
    uint32_t surface_height;
    float scale_factor;
} IronsideOhosState;

static IronsideOhosState g_state = {
    .app = NULL,
    .native_window = NULL,
    .surface_width = 0,
    .surface_height = 0,
    .scale_factor = 1.0f,
};

static int32_t map_harmony_touch_type(int32_t touch_type) {
    switch (touch_type) {
        case 0: /* TouchType.Down / OH_NATIVEXCOMPONENT_DOWN */
            return 0;
        case 2: /* TouchType.Move / OH_NATIVEXCOMPONENT_MOVE */
            return 1;
        case 1: /* TouchType.Up / OH_NATIVEXCOMPONENT_UP */
            return 2;
        case 3: /* TouchType.Cancel / OH_NATIVEXCOMPONENT_CANCEL */
            return 3;
        default:
            return -1;
    }
}

napi_value ironside_napi_make_int32(napi_env env, int32_t value) {
    napi_value out = NULL;
    (void)napi_create_int32(env, value, &out);
    return out;
}

napi_value ironside_napi_make_int64(napi_env env, int64_t value) {
    napi_value out = NULL;
    (void)napi_create_int64(env, value, &out);
    return out;
}

napi_value ironside_napi_make_double(napi_env env, double value) {
    napi_value out = NULL;
    (void)napi_create_double(env, value, &out);
    return out;
}

IronsideAppHandle *ironside_napi_app_handle(void) {
    return g_state.app;
}

static napi_value make_undefined(napi_env env) {
    napi_value out = NULL;
    (void)napi_get_undefined(env, &out);
    return out;
}

char *ironside_napi_read_utf8_arg(napi_env env, napi_value val, size_t *out_len) {
    *out_len = 0;
    size_t required = 0;
    if (napi_get_value_string_utf8(env, val, NULL, 0, &required) != napi_ok) {
        return NULL;
    }
    char *buf = (char *)malloc(required + 1);
    if (buf == NULL) {
        return NULL;
    }
    size_t copied = 0;
    if (napi_get_value_string_utf8(env, val, buf, required + 1, &copied) != napi_ok) {
        free(buf);
        return NULL;
    }
    buf[copied] = '\0';
    *out_len = copied;
    return buf;
}

static void prime_surface_frame(void) {
    if (g_state.app == NULL) {
        return;
    }
    uint32_t pw = g_state.surface_width > 0 ? g_state.surface_width : 1u;
    uint32_t ph = g_state.surface_height > 0 ? g_state.surface_height : 1u;
    float scale = g_state.scale_factor > 0.01f ? g_state.scale_factor : 1.0f;
    (void)ironside_app_resize(g_state.app, pw, ph, scale);
    (void)ironside_app_render_frame(g_state.app);
}

static void attach_cached_surface_if_ready(void) {
    if (g_state.app == NULL || g_state.native_window == NULL) {
        return;
    }
    uint32_t pw = g_state.surface_width > 0 ? g_state.surface_width : 1u;
    uint32_t ph = g_state.surface_height > 0 ? g_state.surface_height : 1u;
    float scale = g_state.scale_factor > 0.01f ? g_state.scale_factor : 1.0f;
    int32_t state = ironside_app_state(g_state.app);
    int32_t rc = (state == 3)
        ? ironside_app_resume_native_surface(g_state.app, g_state.native_window, pw, ph, scale)
        : ironside_app_attach_native_surface(g_state.app, g_state.native_window, pw, ph, scale);
    if (rc == 0) {
        prime_surface_frame();
    }
}

/* --- Threadsafe Callbacks (Deadlock-Free Worker -> ArkUI Main Thread) --- */

static void call_js_redraw_cb(napi_env env, napi_value js_cb, void *context, void *data) {
    (void)context;
    (void)data;
    if (env == NULL || js_cb == NULL) {
        return;
    }
    napi_value undefined = make_undefined(env);
    napi_value result = NULL;
    (void)napi_call_function(env, undefined, js_cb, 0, NULL, &result);
}

static void call_js_haptic_cb(napi_env env, napi_value js_cb, void *context, void *data) {
    (void)context;
    if (env == NULL || js_cb == NULL) {
        return;
    }
    int32_t kind_code = (int32_t)(intptr_t)data;
    napi_value undefined = make_undefined(env);
    napi_value arg = ironside_napi_make_int32(env, kind_code);
    napi_value result = NULL;
    (void)napi_call_function(env, undefined, js_cb, 1, &arg, &result);
}

static void ironside_napi_on_redraw(void *user_data) {
    napi_threadsafe_function tsfn = (napi_threadsafe_function)user_data;
    if (tsfn != NULL) {
        (void)napi_call_threadsafe_function(tsfn, NULL, napi_tsfn_nonblocking);
    }
}

static void ironside_napi_on_haptic(int32_t kind_code, void *user_data) {
    napi_threadsafe_function tsfn = (napi_threadsafe_function)user_data;
    if (tsfn != NULL) {
        (void)napi_call_threadsafe_function(
            tsfn,
            (void *)(intptr_t)kind_code,
            napi_tsfn_nonblocking
        );
    }
}

/*
 * Exact-once destructor invoked by Rust after `KernelSubscription` drops and all in-flight
 * callbacks return. Releases the N-API threadsafe function cleanly.
 */
static void ironside_napi_release_tsfn(void *user_data) {
    napi_threadsafe_function tsfn = (napi_threadsafe_function)user_data;
    if (tsfn != NULL) {
        (void)napi_release_threadsafe_function(tsfn, napi_tsfn_release);
    }
}

/* --- OH_NativeXComponent Surface & Touch Callbacks --- */

static void on_surface_created_cb(OH_NativeXComponent *component, void *window) {
    if (component == NULL || window == NULL) {
        return;
    }
    uint64_t width = 0;
    uint64_t height = 0;
    if (OH_NativeXComponent_GetXComponentSize(component, window, &width, &height) ==
        OH_NATIVEXCOMPONENT_RESULT_SUCCESS) {
        g_state.surface_width = width > 0 ? (uint32_t)width : 1u;
        g_state.surface_height = height > 0 ? (uint32_t)height : 1u;
    }
    /* Safely detach previous GPU surface before attaching a recreated XComponent window. */
    if (g_state.app != NULL && g_state.native_window != NULL && g_state.native_window != window) {
        (void)ironside_app_detach_surface(g_state.app);
    }
    g_state.native_window = window;
    attach_cached_surface_if_ready();
}

static void on_surface_changed_cb(OH_NativeXComponent *component, void *window) {
    if (component == NULL || window == NULL) {
        return;
    }
    uint64_t width = 0;
    uint64_t height = 0;
    if (OH_NativeXComponent_GetXComponentSize(component, window, &width, &height) ==
        OH_NATIVEXCOMPONENT_RESULT_SUCCESS) {
        g_state.surface_width = width > 0 ? (uint32_t)width : 1u;
        g_state.surface_height = height > 0 ? (uint32_t)height : 1u;
    }
    g_state.native_window = window;
    if (g_state.app != NULL) {
        float scale = g_state.scale_factor > 0.01f ? g_state.scale_factor : 1.0f;
        (void)ironside_app_resize(g_state.app, g_state.surface_width, g_state.surface_height, scale);
        (void)ironside_app_render_frame(g_state.app);
    }
}

static void on_surface_destroyed_cb(OH_NativeXComponent *component, void *window) {
    (void)component;
    (void)window;
    if (g_state.app != NULL) {
        (void)ironside_app_on_background(g_state.app);
    }
    g_state.native_window = NULL;
}

static void dispatch_touch_event_cb(OH_NativeXComponent *component, void *window) {
    if (component == NULL || window == NULL || g_state.app == NULL) {
        return;
    }
    OH_NativeXComponent_TouchEvent event;
    memset(&event, 0, sizeof(event));
    if (OH_NativeXComponent_GetTouchEvent(component, window, &event) !=
        OH_NATIVEXCOMPONENT_RESULT_SUCCESS) {
        return;
    }

    int32_t dirty = 0;
    uint64_t ts_ms = event.timeStamp > 0 ? (uint64_t)(event.timeStamp / 1000000LL) : 0u;
    if (event.numPoints <= 1u) {
        int32_t phase = map_harmony_touch_type((int32_t)event.type);
        if (phase >= 0) {
            if (ironside_app_on_touch_at(g_state.app, phase, event.x, event.y, ts_ms) == 1) {
                dirty = 1;
            }
        }
    } else {
        uint32_t count = event.numPoints;
        if (count > OH_MAX_TOUCH_POINTS_NUMBER) {
            count = OH_MAX_TOUCH_POINTS_NUMBER;
        }
        for (uint32_t i = 0; i < count; ++i) {
            const OH_NativeXComponent_TouchPoint *pt = &event.touchPoints[i];
            int32_t phase = map_harmony_touch_type((int32_t)pt->type);
            if (phase < 0) {
                continue;
            }
            uint64_t pt_ts = pt->timeStamp > 0 ? (uint64_t)(pt->timeStamp / 1000000LL) : ts_ms;
            if (ironside_app_on_multi_touch(
                    g_state.app,
                    (uint64_t)pt->id,
                    phase,
                    pt->x,
                    pt->y,
                    pt_ts
                ) == 1) {
                dirty = 1;
            }
        }
    }
    if (dirty) {
        (void)ironside_app_render_frame(g_state.app);
    }
}

static OH_NativeXComponent_Callback g_xcomponent_callbacks = {
    .OnSurfaceCreated = on_surface_created_cb,
    .OnSurfaceChanged = on_surface_changed_cb,
    .OnSurfaceDestroyed = on_surface_destroyed_cb,
    .DispatchTouchEvent = dispatch_touch_event_cb,
};

/* --- ArkTS N-API Exported Methods --- */

napi_value ironside_napi_install_app_handle(napi_env env, IronsideAppHandle *app) {
    if (app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    if (g_state.app != NULL) {
        ironside_app_destroy(g_state.app);
        g_state.app = NULL;
    }
    g_state.app = app;
    attach_cached_surface_if_ready();
    return ironside_napi_make_int32(env, 0);
}

static napi_value napi_register_redraw_callback(napi_env env, napi_callback_info info) {
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    size_t argc = 1;
    napi_value argv[1] = {NULL};
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 1) {
        return ironside_napi_make_int32(env, -1);
    }
    napi_value resource_name = NULL;
    (void)napi_create_string_utf8(env, "IronsideRedrawWakeup", NAPI_AUTO_LENGTH, &resource_name);

    napi_threadsafe_function tsfn = NULL;
    if (napi_create_threadsafe_function(
            env,
            argv[0],
            NULL,
            resource_name,
            0,
            1,
            NULL,
            NULL,
            NULL,
            call_js_redraw_cb,
            &tsfn
        ) != napi_ok ||
        tsfn == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    int32_t rc = ironside_app_set_redraw_callback(
        g_state.app,
        ironside_napi_on_redraw,
        (void *)tsfn,
        ironside_napi_release_tsfn
    );
    if (rc != 0) {
        (void)napi_release_threadsafe_function(tsfn, napi_tsfn_release);
    }
    return ironside_napi_make_int32(env, rc);
}

static napi_value napi_clear_redraw_callback(napi_env env, napi_callback_info info) {
    (void)info;
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    return ironside_napi_make_int32(env, ironside_app_set_redraw_callback(g_state.app, NULL, NULL, NULL));
}

static napi_value napi_register_haptic_callback(napi_env env, napi_callback_info info) {
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    size_t argc = 1;
    napi_value argv[1] = {NULL};
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 1) {
        return ironside_napi_make_int32(env, -1);
    }
    napi_value resource_name = NULL;
    (void)napi_create_string_utf8(env, "IronsideHapticFeedback", NAPI_AUTO_LENGTH, &resource_name);

    napi_threadsafe_function tsfn = NULL;
    if (napi_create_threadsafe_function(
            env,
            argv[0],
            NULL,
            resource_name,
            0,
            1,
            NULL,
            NULL,
            NULL,
            call_js_haptic_cb,
            &tsfn
        ) != napi_ok ||
        tsfn == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    int32_t rc = ironside_app_set_haptic_callback(
        g_state.app,
        ironside_napi_on_haptic,
        (void *)tsfn,
        ironside_napi_release_tsfn
    );
    if (rc != 0) {
        (void)napi_release_threadsafe_function(tsfn, napi_tsfn_release);
    }
    return ironside_napi_make_int32(env, rc);
}

static napi_value napi_clear_haptic_callback(napi_env env, napi_callback_info info) {
    (void)info;
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    return ironside_napi_make_int32(env, ironside_app_set_haptic_callback(g_state.app, NULL, NULL, NULL));
}

static napi_value napi_set_display_scale(napi_env env, napi_callback_info info) {
    size_t argc = 1;
    napi_value argv[1] = {NULL};
    double scale = 1.0;
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 1 ||
        napi_get_value_double(env, argv[0], &scale) != napi_ok) {
        return ironside_napi_make_int32(env, -1);
    }
    if (scale > 0.01) {
        g_state.scale_factor = (float)scale;
    }
    return ironside_napi_make_int32(env, 0);
}

static napi_value napi_resume_surface(napi_env env, napi_callback_info info) {
    (void)info;
    if (g_state.app == NULL || g_state.native_window == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    uint32_t pw = g_state.surface_width > 0 ? g_state.surface_width : 1u;
    uint32_t ph = g_state.surface_height > 0 ? g_state.surface_height : 1u;
    float scale = g_state.scale_factor > 0.01f ? g_state.scale_factor : 1.0f;
    int32_t rc = ironside_app_resume_native_surface(
        g_state.app,
        g_state.native_window,
        pw,
        ph,
        scale
    );
    if (rc == 0) {
        prime_surface_frame();
    }
    return ironside_napi_make_int32(env, rc);
}

static napi_value napi_on_background(napi_env env, napi_callback_info info) {
    (void)info;
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    return ironside_napi_make_int32(env, ironside_app_on_background(g_state.app));
}

static napi_value napi_on_touch(napi_env env, napi_callback_info info) {
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    size_t argc = 3;
    napi_value argv[3] = {NULL};
    int32_t touch_type = 0;
    double x = 0.0;
    double y = 0.0;
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 3 ||
        napi_get_value_int32(env, argv[0], &touch_type) != napi_ok ||
        napi_get_value_double(env, argv[1], &x) != napi_ok ||
        napi_get_value_double(env, argv[2], &y) != napi_ok) {
        return ironside_napi_make_int32(env, -1);
    }
    int32_t phase = map_harmony_touch_type(touch_type);
    if (phase < 0) {
        return ironside_napi_make_int32(env, 0);
    }
    return ironside_napi_make_int32(env, ironside_app_on_touch(g_state.app, phase, (float)x, (float)y));
}

static napi_value napi_on_touch_at(napi_env env, napi_callback_info info) {
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    size_t argc = 4;
    napi_value argv[4] = {NULL};
    int32_t touch_type = 0;
    double x = 0.0;
    double y = 0.0;
    int64_t ts_ms = 0;
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 4 ||
        napi_get_value_int32(env, argv[0], &touch_type) != napi_ok ||
        napi_get_value_double(env, argv[1], &x) != napi_ok ||
        napi_get_value_double(env, argv[2], &y) != napi_ok ||
        napi_get_value_int64(env, argv[3], &ts_ms) != napi_ok) {
        return ironside_napi_make_int32(env, -1);
    }
    int32_t phase = map_harmony_touch_type(touch_type);
    if (phase < 0) {
        return ironside_napi_make_int32(env, 0);
    }
    uint64_t ts = ts_ms > 0 ? (uint64_t)ts_ms : 0u;
    return ironside_napi_make_int32(env, ironside_app_on_touch_at(g_state.app, phase, (float)x, (float)y, ts));
}

static napi_value napi_on_multi_touch(napi_env env, napi_callback_info info) {
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    size_t argc = 5;
    napi_value argv[5] = {NULL};
    int64_t pointer_id = 0;
    int32_t touch_type = 0;
    double x = 0.0;
    double y = 0.0;
    int64_t ts_ms = 0;
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 5 ||
        napi_get_value_int64(env, argv[0], &pointer_id) != napi_ok ||
        napi_get_value_int32(env, argv[1], &touch_type) != napi_ok ||
        napi_get_value_double(env, argv[2], &x) != napi_ok ||
        napi_get_value_double(env, argv[3], &y) != napi_ok ||
        napi_get_value_int64(env, argv[4], &ts_ms) != napi_ok) {
        return ironside_napi_make_int32(env, -1);
    }
    int32_t phase = map_harmony_touch_type(touch_type);
    if (phase < 0) {
        return ironside_napi_make_int32(env, 0);
    }
    uint64_t pid = pointer_id >= 0 ? (uint64_t)pointer_id : 0u;
    uint64_t ts = ts_ms > 0 ? (uint64_t)ts_ms : 0u;
    return ironside_napi_make_int32(
        env,
        ironside_app_on_multi_touch(g_state.app, pid, phase, (float)x, (float)y, ts)
    );
}

static napi_value napi_set_safe_area_insets(napi_env env, napi_callback_info info) {
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    size_t argc = 4;
    napi_value argv[4] = {NULL};
    double top = 0.0;
    double right = 0.0;
    double bottom = 0.0;
    double left = 0.0;
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 4 ||
        napi_get_value_double(env, argv[0], &top) != napi_ok ||
        napi_get_value_double(env, argv[1], &right) != napi_ok ||
        napi_get_value_double(env, argv[2], &bottom) != napi_ok ||
        napi_get_value_double(env, argv[3], &left) != napi_ok) {
        return ironside_napi_make_int32(env, -1);
    }
    return ironside_napi_make_int32(
        env,
        ironside_app_set_safe_area_insets(
            g_state.app,
            (float)top,
            (float)right,
            (float)bottom,
            (float)left
        )
    );
}

static napi_value napi_set_soft_keyboard_height(napi_env env, napi_callback_info info) {
    if (g_state.app == NULL) {
        return ironside_napi_make_double(env, -1.0);
    }
    size_t argc = 1;
    napi_value argv[1] = {NULL};
    double logical_height = 0.0;
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 1 ||
        napi_get_value_double(env, argv[0], &logical_height) != napi_ok) {
        return ironside_napi_make_double(env, -1.0);
    }
    float offset = ironside_app_set_soft_keyboard_height(g_state.app, (float)logical_height);
    return ironside_napi_make_double(env, (double)offset);
}

static napi_value napi_soft_keyboard_visible(napi_env env, napi_callback_info info) {
    (void)info;
    napi_value out = NULL;
    bool visible = g_state.app != NULL && ironside_app_soft_keyboard_visible(g_state.app) == 1;
    (void)napi_get_boolean(env, visible, &out);
    return out;
}

static napi_value napi_advance_time(napi_env env, napi_callback_info info) {
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    size_t argc = 1;
    napi_value argv[1] = {NULL};
    int64_t now_ms = 0;
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 1 ||
        napi_get_value_int64(env, argv[0], &now_ms) != napi_ok) {
        return ironside_napi_make_int32(env, -1);
    }
    uint64_t ts = now_ms > 0 ? (uint64_t)now_ms : 0u;
    return ironside_napi_make_int32(env, ironside_app_advance_time(g_state.app, ts));
}

static napi_value napi_next_deadline_ms(napi_env env, napi_callback_info info) {
    (void)info;
    if (g_state.app == NULL) {
        return ironside_napi_make_int64(env, -1);
    }
    return ironside_napi_make_int64(env, ironside_app_next_deadline_ms(g_state.app));
}

static napi_value napi_mise_set_safe_area(napi_env env, napi_callback_info info) {
    size_t argc = 2;
    napi_value argv[2] = {NULL};
    double top = 0.0;
    double bottom = 0.0;
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 2 ||
        napi_get_value_double(env, argv[0], &top) != napi_ok ||
        napi_get_value_double(env, argv[1], &bottom) != napi_ok) {
        return ironside_napi_make_int32(env, -1);
    }
    mise_mobile_set_safe_area((float)top, (float)bottom);
    return ironside_napi_make_int32(env, 0);
}

static napi_value napi_mise_set_viewport_width(napi_env env, napi_callback_info info) {
    size_t argc = 1;
    napi_value argv[1] = {NULL};
    double width = 0.0;
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 1 ||
        napi_get_value_double(env, argv[0], &width) != napi_ok || width <= 0.0) {
        return ironside_napi_make_int32(env, -1);
    }
    mise_mobile_set_viewport_width((float)width);
    return ironside_napi_make_int32(env, 0);
}

extern char *mise_mobile_poll_host_action(void);
extern void mise_mobile_platform_event(const char *raw);
extern void mise_string_free(char *ptr);

static napi_value mise_poll(napi_env env, napi_callback_info info) {
    (void)info;
    char *action = mise_mobile_poll_host_action();
    napi_value result = NULL;
    napi_create_string_utf8(env, action ? action : "", NAPI_AUTO_LENGTH, &result);
    if (action) mise_string_free(action);
    return result;
}

static napi_value mise_event(napi_env env, napi_callback_info info) {
    size_t argc = 1, len = 0;
    napi_value argv[1];
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc != 1)
        return ironside_napi_make_int32(env, -1);
    char *data = ironside_napi_read_utf8_arg(env, argv[0], &len);
    if (!data) return ironside_napi_make_int32(env, -1);
    mise_mobile_platform_event(data);
    free(data);
    return ironside_napi_make_int32(env, 0);
}

static napi_value napi_mise_back(napi_env env, napi_callback_info info) {
    (void)info;
    return ironside_napi_make_int32(env, mise_mobile_handle_back() ? 1 : 0);
}

static napi_value napi_mise_tick(napi_env env, napi_callback_info info) {
    size_t argc = 1;
    napi_value argv[1] = {NULL};
    int64_t dt_ms = 0;
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 1 ||
        napi_get_value_int64(env, argv[0], &dt_ms) != napi_ok) {
        return ironside_napi_make_int32(env, -1);
    }
    uint64_t elapsed = dt_ms > 0 ? (uint64_t)dt_ms : 0u;
    return ironside_napi_make_int32(env, mise_mobile_tick(elapsed) ? 1 : 0);
}

static napi_value napi_mise_set_preferred_locales(napi_env env, napi_callback_info info) {
    size_t argc = 1;
    napi_value argv[1] = {NULL};
    if (napi_get_cb_info(env, info, &argc, argv, NULL, NULL) != napi_ok || argc < 1) {
        return ironside_napi_make_int32(env, -1);
    }
    size_t len = 0;
    char *utf8 = ironside_napi_read_utf8_arg(env, argv[0], &len);
    if (utf8 == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    mise_mobile_set_preferred_locales(utf8);
    free(utf8);
    return ironside_napi_make_int32(env, 0);
}

static napi_value napi_orientation(napi_env env, napi_callback_info info) {
    (void)info;
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    return ironside_napi_make_int32(env, ironside_app_orientation(g_state.app));
}

static napi_value napi_overscroll_y(napi_env env, napi_callback_info info) {
    (void)info;
    if (g_state.app == NULL) {
        return ironside_napi_make_double(env, 0.0);
    }
    return ironside_napi_make_double(env, (double)ironside_app_overscroll_y(g_state.app));
}

static napi_value napi_sync_and_render(napi_env env, napi_callback_info info) {
    (void)info;
    if (g_state.app == NULL) {
        return ironside_napi_make_int32(env, -1);
    }
    (void)ironside_app_sync_kernel(g_state.app);
    return ironside_napi_make_int32(env, ironside_app_render_frame(g_state.app));
}

static napi_value napi_destroy(napi_env env, napi_callback_info info) {
    (void)info;
    if (g_state.app != NULL) {
        ironside_app_destroy(g_state.app);
        g_state.app = NULL;
    }
    g_state.native_window = NULL;
    return make_undefined(env);
}

static napi_value ironside_napi_init(napi_env env, napi_value exports) {
    /* Bind XComponent surface & touch callbacks when loaded as XComponent libraryname. */
    napi_value export_instance = NULL;
    if (napi_get_named_property(env, exports, OH_NATIVE_XCOMPONENT_OBJ, &export_instance) ==
            napi_ok &&
        export_instance != NULL) {
        OH_NativeXComponent *native_xcomponent = NULL;
        if (napi_unwrap(env, export_instance, (void **)&native_xcomponent) == napi_ok &&
            native_xcomponent != NULL) {
            (void)OH_NativeXComponent_RegisterCallback(native_xcomponent, &g_xcomponent_callbacks);
        }
    }

    const napi_property_descriptor props[] = {
        {"registerRedrawCallback", NULL, napi_register_redraw_callback, NULL, NULL, NULL, napi_default, NULL},
        {"clearRedrawCallback", NULL, napi_clear_redraw_callback, NULL, NULL, NULL, napi_default, NULL},
        {"registerHapticCallback", NULL, napi_register_haptic_callback, NULL, NULL, NULL, napi_default, NULL},
        {"clearHapticCallback", NULL, napi_clear_haptic_callback, NULL, NULL, NULL, napi_default, NULL},
        {"setDisplayScale", NULL, napi_set_display_scale, NULL, NULL, NULL, napi_default, NULL},
        {"resumeSurface", NULL, napi_resume_surface, NULL, NULL, NULL, napi_default, NULL},
        {"onBackground", NULL, napi_on_background, NULL, NULL, NULL, napi_default, NULL},
        {"onTouch", NULL, napi_on_touch, NULL, NULL, NULL, napi_default, NULL},
        {"onTouchAt", NULL, napi_on_touch_at, NULL, NULL, NULL, napi_default, NULL},
        {"onMultiTouch", NULL, napi_on_multi_touch, NULL, NULL, NULL, napi_default, NULL},
        {"setSafeAreaInsets", NULL, napi_set_safe_area_insets, NULL, NULL, NULL, napi_default, NULL},
        {"setSoftKeyboardHeight", NULL, napi_set_soft_keyboard_height, NULL, NULL, NULL, napi_default, NULL},
        {"softKeyboardVisible", NULL, napi_soft_keyboard_visible, NULL, NULL, NULL, napi_default, NULL},
        {"advanceTime", NULL, napi_advance_time, NULL, NULL, NULL, napi_default, NULL},
        {"nextDeadlineMs", NULL, napi_next_deadline_ms, NULL, NULL, NULL, napi_default, NULL},
        {"miseSetSafeArea", NULL, napi_mise_set_safe_area, NULL, NULL, NULL, napi_default, NULL},
        {"miseSetViewportWidth", NULL, napi_mise_set_viewport_width, NULL, NULL, NULL, napi_default, NULL},
        {"misePoll", NULL, mise_poll, NULL, NULL, NULL, napi_default, NULL},
        {"miseEvent", NULL, mise_event, NULL, NULL, NULL, napi_default, NULL},
        {"miseBack", NULL, napi_mise_back, NULL, NULL, NULL, napi_default, NULL},
        {"miseTick", NULL, napi_mise_tick, NULL, NULL, NULL, napi_default, NULL},
        {"miseSetPreferredLocales", NULL, napi_mise_set_preferred_locales, NULL, NULL, NULL, napi_default, NULL},
        {"orientation", NULL, napi_orientation, NULL, NULL, NULL, napi_default, NULL},
        {"overscrollY", NULL, napi_overscroll_y, NULL, NULL, NULL, napi_default, NULL},
        {"syncAndRender", NULL, napi_sync_and_render, NULL, NULL, NULL, napi_default, NULL},
        {"destroy", NULL, napi_destroy, NULL, NULL, NULL, napi_default, NULL},
    };
    (void)napi_define_properties(env, exports, sizeof(props) / sizeof(props[0]), props);
    ironside_napi_register_control_plane(env, exports);
    return exports;
}

static napi_module g_ironside_module = {
    .nm_version = 1,
    .nm_flags = 0,
    .nm_filename = NULL,
    .nm_register_func = ironside_napi_init,
    .nm_modname = "ironside_napi",
    .nm_priv = NULL,
    .reserved = {0},
};

__attribute__((constructor)) static void register_ironside_napi_module(void) {
    napi_module_register(&g_ironside_module);
}
