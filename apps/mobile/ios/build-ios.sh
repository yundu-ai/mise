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
TARGET_PROFILE_DIR="debug"

for arg in "$@"; do
  case "$arg" in
    --device) MODE="device" ;;
    --sim) MODE="sim" ;;
    --all) MODE="all" ;;
    --debug) PROFILE="debug"; CARGO_PROFILE_FLAG=""; TARGET_PROFILE_DIR="debug" ;;
    --release) PROFILE="release"; CARGO_PROFILE_FLAG="--release"; TARGET_PROFILE_DIR="release" ;;
    *) echo "Usage: bash apps/mobile/ios/build-ios.sh [--sim|--device|--all] [--debug|--release]" >&2; exit 2 ;;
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
  if [[ -n "$CARGO_PROFILE_FLAG" ]]; then
    cargo build -p mise-mobile-ffi "$CARGO_PROFILE_FLAG" --target "$t" --offline
  else
    cargo build -p mise-mobile-ffi --target "$t" --offline
  fi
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
void mise_mobile_set_viewport_width(float logical_width);
bool mise_mobile_tick(uint64_t dt_ms);
void mise_mobile_set_entitlement(bool is_pro, bool family_shared);
char *mise_mobile_dispatch_bridge_json(const char *request_utf8);
void mise_string_free(char *ptr);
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
