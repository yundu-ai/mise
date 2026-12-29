/*
 * JNI glue exposing Mise's own mobile FFI entry points (`mise_mobile_*`) to
 * `com.mise.app.MiseActivity`. The Ironside Layer A/B JNI in this library is
 * unchanged from the Ironside Android shell template.
 */
#include <jni.h>

#include "mise_bridge.h"

JNIEXPORT void JNICALL
Java_com_mise_app_MiseActivity_nativeMiseRegister(JNIEnv *env, jobject thiz) {
    (void)env;
    (void)thiz;
    mise_mobile_register();
}

JNIEXPORT void JNICALL
Java_com_mise_app_MiseActivity_nativeMiseSetViewportWidth(
    JNIEnv *env,
    jobject thiz,
    jfloat logical_width
) {
    (void)env;
    (void)thiz;
    mise_mobile_set_viewport_width((float)logical_width);
}

JNIEXPORT jboolean JNICALL
Java_com_mise_app_MiseActivity_nativeMiseTick(JNIEnv *env, jobject thiz, jlong dt_ms) {
    (void)env;
    (void)thiz;
    uint64_t dt = dt_ms > 0 ? (uint64_t)dt_ms : 0;
    return mise_mobile_tick(dt) ? JNI_TRUE : JNI_FALSE;
}

JNIEXPORT void JNICALL
Java_com_mise_app_MiseActivity_nativeMiseSetPreferredLocales(
    JNIEnv *env,
    jobject thiz,
    jstring locales_csv
) {
    (void)thiz;
    if (locales_csv == NULL) {
        return;
    }
    /* BCP-47 language tags are ASCII, so modified UTF-8 from JNI is identical to UTF-8 here. */
    const char *utf = (*env)->GetStringUTFChars(env, locales_csv, NULL);
    if (utf == NULL) {
        return;
    }
    mise_mobile_set_preferred_locales(utf);
    (*env)->ReleaseStringUTFChars(env, locales_csv, utf);
}

JNIEXPORT jboolean JNICALL
Java_com_mise_app_MiseActivity_nativeMiseBack(JNIEnv *env, jobject thiz) {
    (void)env;
    (void)thiz;
    return mise_mobile_handle_back() ? JNI_TRUE : JNI_FALSE;
}
