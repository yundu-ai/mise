#!/usr/bin/env bash
set -euo pipefail

IOS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$IOS_DIR/../../.." && pwd)"
BUILD_DIR="$IOS_DIR/build"
HEADERS_DIR="$BUILD_DIR/headers"
XCFRAMEWORK_PATH="$BUILD_DIR/MiseCore.xcframework"
IRONSIDE_IOS_DIR="$ROOT_DIR/../ironside/platform-shells/ios"

MODE="sim"
PROFILE="debug"
CARGO_PROFILE_FLAG=""
CARGO_OFFLINE_FLAG="--offline"
TARGET_PROFILE_DIR="debug"

for arg in "$@"; do
  case "$arg" in
    --device) MODE="device" ;;
    --sim) MODE="sim" ;;
    --all) MODE="all" ;;
    --debug) PROFILE="debug"; CARGO_PROFILE_FLAG=""; TARGET_PROFILE_DIR="debug" ;;
    --release) PROFILE="release"; CARGO_PROFILE_FLAG="--release"; TARGET_PROFILE_DIR="release" ;;
    --online) CARGO_OFFLINE_FLAG="" ;;
    --offline) CARGO_OFFLINE_FLAG="--offline" ;;
    *) echo "Usage: bash apps/mobile/ios/build-ios.sh [--sim|--device|--all] [--debug|--release] [--offline|--online]" >&2; exit 2 ;;
  esac
done

TARGETS=()
case "$MODE" in
  device) TARGETS=("aarch64-apple-ios") ;;
  sim) TARGETS=("aarch64-apple-ios-sim") ;;
  all) TARGETS=("aarch64-apple-ios" "aarch64-apple-ios-sim") ;;
esac

cd "$ROOT_DIR"

for t in "${TARGETS[@]}"; do
  echo "==> Building mise-mobile-ffi ($PROFILE) for $t..."
  CARGO_ARGS=(build -p mise-mobile-ffi --target "$t")
  if [[ -n "$CARGO_PROFILE_FLAG" ]]; then
    CARGO_ARGS+=("$CARGO_PROFILE_FLAG")
  fi
  if [[ -n "$CARGO_OFFLINE_FLAG" ]]; then
    CARGO_ARGS+=("$CARGO_OFFLINE_FLAG")
  fi
  cargo "${CARGO_ARGS[@]}"
done

echo "==> Staging headers and creating MiseCore.xcframework..."
rm -rf "$BUILD_DIR"
mkdir -p "$HEADERS_DIR"
cp "$IRONSIDE_IOS_DIR/IronsideBridge.h" "$HEADERS_DIR/IronsideBridge.h"
cat > "$HEADERS_DIR/MiseBridge.h" <<'EOF'
#pragma once
#include <stdbool.h>
#include <stdint.h>
#include "IronsideBridge.h"
#ifdef __cplusplus
extern "C" {
#endif
void mise_mobile_register(void);
void mise_mobile_platform_event(const char *json);
void mise_mobile_load_covers(IronsideAppHandle *handle);
void mise_mobile_set_viewport_width(float logical_width);
void mise_mobile_set_safe_area(float top, float bottom);
void mise_mobile_set_screen(int32_t tab_index);
int32_t mise_mobile_active_tab(void);
bool mise_mobile_tick(uint64_t dt_ms);
void mise_mobile_set_preferred_locales(const char *locales_csv_utf8);
void mise_mobile_set_entitlement(bool is_pro, bool family_shared);
char *mise_mobile_dispatch_bridge_json(const char *request_utf8);
void mise_string_free(char *ptr);
bool mise_mobile_perf_seed_base(const char *dir_utf8);
bool mise_mobile_perf_seed_tier(const char *dir_utf8, uint32_t count);
bool mise_mobile_perf_reset_data_dir(const char *dir_utf8);
bool mise_mobile_perf_action(const char *action_utf8);
#ifdef __cplusplus
}
#endif
EOF
cat > "$HEADERS_DIR/module.modulemap" <<'EOF'
module CMiseBridge {
    header "MiseBridge.h"
    export *
}
EOF

XCFW_ARGS=()
for t in "${TARGETS[@]}"; do
  LIB_PATH="$ROOT_DIR/target/$t/$TARGET_PROFILE_DIR/libmise_mobile_ffi.a"
  XCFW_ARGS+=(-library "$LIB_PATH" -headers "$HEADERS_DIR")
done

xcodebuild -create-xcframework "${XCFW_ARGS[@]}" -output "$XCFRAMEWORK_PATH"
echo "==> Created $XCFRAMEWORK_PATH"
