cmake_minimum_required(VERSION 3.22.1)
project(mise_jni LANGUAGES C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)

# Prebuilt Rust static archive produced via `cargo-ndk`:
#   cargo ndk -t arm64-v8a build -p mise-mobile-ffi --release --target aarch64-linux-android
# (overridden by Gradle's `-DMISE_FFI_STATIC_LIB=<repo>/target/.../libmise_mobile_ffi.a`).
set(MISE_FFI_STATIC_LIB
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../../../../../target/aarch64-linux-android/release/libmise_mobile_ffi.a"
    CACHE FILEPATH "Path to prebuilt libmise_mobile_ffi.a for ANDROID_ABI"
)

if(NOT EXISTS "${MISE_FFI_STATIC_LIB}")
    message(FATAL_ERROR "Missing ${MISE_FFI_STATIC_LIB}; build mise-mobile-ffi for Android with cargo-ndk first")
endif()

add_library(mise_mobile_ffi STATIC IMPORTED)
set_target_properties(
    mise_mobile_ffi
    PROPERTIES IMPORTED_LOCATION "${MISE_FFI_STATIC_LIB}"
)

# Layer A hot-path JNI (`ironside_jni.c`) + generated Layer B control-plane JNI
# (`ironside_control_jni_gen.c`) + Mise FFI additions (`mise_bridge_jni.c`).
add_library(
    mise_jni
    SHARED
        "${CMAKE_CURRENT_SOURCE_DIR}/../../../../jni/ironside_jni.c"
        "${CMAKE_CURRENT_SOURCE_DIR}/ironside_control_jni_gen.c"
        "${CMAKE_CURRENT_SOURCE_DIR}/mise_bridge_jni.c"
)

target_include_directories(
    mise_jni
    PRIVATE
        "${CMAKE_CURRENT_SOURCE_DIR}"
        "${CMAKE_CURRENT_SOURCE_DIR}/../../../../jni"
)

target_compile_options(
    mise_jni
    PRIVATE -Wall -Wextra -Werror
)

find_library(ANDROID_LIB android REQUIRED)
find_library(LOG_LIB log REQUIRED)
find_library(DL_LIB dl REQUIRED)
find_library(M_LIB m REQUIRED)

target_link_libraries(
    mise_jni
    PRIVATE
        mise_mobile_ffi
        ${ANDROID_LIB}
        ${LOG_LIB}
        ${DL_LIB}
        ${M_LIB}
)

target_link_options(
    mise_jni
    PRIVATE
        -Wl,--gc-sections
        -Wl,--exclude-libs,ALL
)
