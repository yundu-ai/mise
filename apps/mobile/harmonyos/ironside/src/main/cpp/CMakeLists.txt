cmake_minimum_required(VERSION 3.16.0)
project(ironside_napi LANGUAGES C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)

# Prebuilt Rust library produced for HarmonyOS (`aarch64-unknown-linux-ohos` -> `arm64-v8a`)
set(IRONSIDE_UI_LIB
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../../libs/${OHOS_ARCH}/libironside_ui.so"
    CACHE FILEPATH "Path to prebuilt libironside_ui.so for OHOS_ARCH"
)

add_library(ironside_ui SHARED IMPORTED)
set_target_properties(
    ironside_ui
    PROPERTIES IMPORTED_LOCATION "${IRONSIDE_UI_LIB}"
)

# Layer A hot-path N-API (`ironside_napi.c`) + generated Layer B control-plane N-API (`ironside_control_napi_gen.c`)
add_library(
    ironside_napi
    SHARED
        "${CMAKE_CURRENT_SOURCE_DIR}/../../../../napi/ironside_napi.c"
        "${CMAKE_CURRENT_SOURCE_DIR}/ironside_control_napi_gen.c"
)

target_include_directories(
    ironside_napi
    PRIVATE
        "${CMAKE_CURRENT_SOURCE_DIR}"
        "${CMAKE_CURRENT_SOURCE_DIR}/../../../../../../../../ironside/platform-shells/ios"
)

target_compile_options(
    ironside_napi
    # The SDK clang warns about its own --gcc-toolchain argument under -Werror.
    PRIVATE -Wall -Wextra -Werror -Wno-unused-command-line-argument -Wno-error=unused-command-line-argument
)

target_link_libraries(
    ironside_napi
    PRIVATE
        ironside_ui
        ace_napi.z
        ace_ndk.z
)
