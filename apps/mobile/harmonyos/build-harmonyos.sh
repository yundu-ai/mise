#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MISE_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"
IRONSIDE_OHOS_DIR="$(cd "$MISE_ROOT/../ironside/platform-shells/harmonyos" && pwd)"
OHOS_DIR="$SCRIPT_DIR"

PROFILE="debug"
CARGO_PROFILE_FLAG=""
SKIP_HVIGOR=0
INSTALL_DEVICE=0
RUN_DEVICE=0
DEVICE_ID=""
TARGET_ARCH="arm64-v8a"
RUST_TARGET="aarch64-unknown-linux-ohos"
BUNDLE_NAME="com.mise.kitchen"

usage() {
  cat <<'EOF'
Usage: bash apps/mobile/harmonyos/build-harmonyos.sh [--debug | --release] [--skip-hvigor] [--install] [--run] [--device-id <id>]

Cross-compiles `mise-mobile-ffi` for HarmonyOS (`aarch64-unknown-linux-ohos`), stages it into
`apps/mobile/harmonyos/libs/arm64-v8a/libironside_ui.so`, assembles the HAP via `hvigorw`, and
optionally installs & launches on a USB-connected Huawei HarmonyOS device via `hdc`.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --debug) PROFILE="debug"; CARGO_PROFILE_FLAG="" ;;
    --release) PROFILE="release"; CARGO_PROFILE_FLAG="--release" ;;
    --skip-hvigor) SKIP_HVIGOR=1 ;;
    --install) INSTALL_DEVICE=1 ;;
    --run) INSTALL_DEVICE=1; RUN_DEVICE=1 ;;
    --device-id) shift; DEVICE_ID="${1:-}" ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Unknown option: $1" >&2; usage >&2; exit 2 ;;
  esac
  shift
done

if [[ -z "${JAVA_HOME:-}" && -x /Applications/DevEco-Studio.app/Contents/jbr/Contents/Home/bin/java ]]; then
  export JAVA_HOME=/Applications/DevEco-Studio.app/Contents/jbr/Contents/Home
  export PATH="$JAVA_HOME/bin:$PATH"
fi

# 1. Auto-detect DevEco Studio SDK/NDK/hvigorw/hdc on macOS.
if [[ -z "${OHOS_NDK_HOME:-}" || ! -d "${OHOS_NDK_HOME}" ]]; then
  for candidate in \
    "/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/native" \
    "$HOME/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/native"; do
    if [[ -d "$candidate/llvm/bin" ]]; then
      export OHOS_NDK_HOME="$candidate"
      break
    fi
  done
fi

if [[ -z "${OHOS_NDK_HOME:-}" || ! -d "${OHOS_NDK_HOME}" ]]; then
  echo "[ERROR] OHOS_NDK_HOME not found. Install DevEco Studio or export OHOS_NDK_HOME." >&2
  exit 1
fi
echo "==> OHOS_NDK_HOME=$OHOS_NDK_HOME"

if [[ -z "${DEVECO_SDK_HOME:-}" ]]; then
  for candidate in \
    "/Applications/DevEco-Studio.app/Contents/sdk" \
    "$HOME/Applications/DevEco-Studio.app/Contents/sdk"; do
    if [[ -d "$candidate/default/openharmony" ]]; then
      export DEVECO_SDK_HOME="$candidate"
      break
    fi
  done
fi
if [[ -z "${DEVECO_SDK_HOME:-}" || ! -d "$DEVECO_SDK_HOME" ]]; then
  echo "[ERROR] DEVECO_SDK_HOME not found. Install DevEco Studio or export DEVECO_SDK_HOME." >&2
  exit 1
fi
echo "==> DEVECO_SDK_HOME=$DEVECO_SDK_HOME"

DEVECO_TOOLS_ROOT="$(cd "$DEVECO_SDK_HOME/../tools" && pwd)"
for tool_bin in "$DEVECO_TOOLS_ROOT/ohpm/bin" "$DEVECO_TOOLS_ROOT/hvigor/bin" "$DEVECO_TOOLS_ROOT/node/bin"; do
  if [[ -d "$tool_bin" ]]; then
    export PATH="$tool_bin:$PATH"
  fi
done
export npm_config_cache="${npm_config_cache:-${TMPDIR:-/tmp}/mise-npm-cache}"

if ! rustup target list --installed | grep -qx "$RUST_TARGET"; then
  rustup target add "$RUST_TARGET"
fi

# 2. Configure OHOS NDK clang cross-linker wrapper (also used by libsqlite3-sys / cc-rs).
OHOS_CLANG="$OHOS_NDK_HOME/llvm/bin/clang"
OHOS_AR="$OHOS_NDK_HOME/llvm/bin/llvm-ar"
OHOS_SYSROOT="$OHOS_NDK_HOME/sysroot"
WRAPPER_DIR="${TMPDIR:-/tmp}/mise-ohos-linker"
mkdir -p "$WRAPPER_DIR"
LINKER_WRAPPER="$WRAPPER_DIR/aarch64-ohos-clang.sh"
cat > "$LINKER_WRAPPER" <<EOF
#!/usr/bin/env bash
exec "$OHOS_CLANG" --target=aarch64-linux-ohos --sysroot="$OHOS_SYSROOT" "\$@"
EOF
chmod +x "$LINKER_WRAPPER"

export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER="$LINKER_WRAPPER"
export CC_aarch64_unknown_linux_ohos="$LINKER_WRAPPER"
export AR_aarch64_unknown_linux_ohos="$OHOS_AR"
export CFLAGS_aarch64_unknown_linux_ohos="--target=aarch64-linux-ohos --sysroot=$OHOS_SYSROOT"

# 3. Cross-compile mise-mobile-ffi cdylib.
cd "$MISE_ROOT"
echo "==> Building mise-mobile-ffi ($PROFILE) for $RUST_TARGET..."
if [[ -n "$CARGO_PROFILE_FLAG" ]]; then
  cargo rustc -p mise-mobile-ffi --lib "$CARGO_PROFILE_FLAG" --target "$RUST_TARGET" --offline -- \
    -C link-arg=-Wl,-soname,libironside_ui.so
else
  cargo rustc -p mise-mobile-ffi --lib --target "$RUST_TARGET" --offline -- \
    -C link-arg=-Wl,-soname,libironside_ui.so
fi

SO_SRC="$MISE_ROOT/target/$RUST_TARGET/$PROFILE/libmise_mobile_ffi.so"
if [[ ! -f "$SO_SRC" ]]; then
  echo "[ERROR] Expected shared library not found: $SO_SRC" >&2
  exit 1
fi

# 4. Sync Ironside HarmonyOS shell base if entry/ does not exist yet, then stage Mise .so.
if [[ ! -d "$OHOS_DIR/entry" ]]; then
  echo "==> Bootstrapping Mise HarmonyOS shell from Ironside template..."
  cp -R "$IRONSIDE_OHOS_DIR/AppScope" "$OHOS_DIR/"
  cp -R "$IRONSIDE_OHOS_DIR/entry" "$OHOS_DIR/"
  cp -R "$IRONSIDE_OHOS_DIR/ironside" "$OHOS_DIR/"
  cp -R "$IRONSIDE_OHOS_DIR/napi" "$OHOS_DIR/"
  cp "$IRONSIDE_OHOS_DIR/IronsidePage.ets" "$OHOS_DIR/"
  cp "$IRONSIDE_OHOS_DIR/build-profile.json5" "$OHOS_DIR/"
  cp "$IRONSIDE_OHOS_DIR/oh-package.json5" "$OHOS_DIR/"
  # Point CMake include path to sibling ironside/platform-shells/ios for IronsideBridge.h.
  sed -i '' 's|"${CMAKE_CURRENT_SOURCE_DIR}/../../../../../ios"|"${CMAKE_CURRENT_SOURCE_DIR}/../../../../../../../../ironside/platform-shells/ios"|g' \
    "$OHOS_DIR/ironside/src/main/cpp/CMakeLists.txt"
  sed -i '' "s/ai.yundu.ironside.demo/$BUNDLE_NAME/g" "$OHOS_DIR/AppScope/app.json5"
fi

mkdir -p "$OHOS_DIR/libs/$TARGET_ARCH"
cp "$SO_SRC" "$OHOS_DIR/libs/$TARGET_ARCH/libironside_ui.so"
echo "==> Staged Mise native runtime: $OHOS_DIR/libs/$TARGET_ARCH/libironside_ui.so"

if [[ "$SKIP_HVIGOR" -eq 1 ]]; then
  echo "==> Skipping hvigorw (--skip-hvigor)."
  exit 0
fi

HVIGOR_BIN="/Applications/DevEco-Studio.app/Contents/tools/hvigor/bin/hvigorw"
if [[ ! -x "$HVIGOR_BIN" ]]; then
  HVIGOR_BIN="$(command -v hvigorw || true)"
fi
if [[ -z "$HVIGOR_BIN" ]]; then
  echo "[ERROR] hvigorw not found." >&2
  exit 1
fi

cd "$OHOS_DIR"
"$HVIGOR_BIN" assembleHap --mode module -p module=entry@default -p buildMode="$PROFILE"
echo "==> HarmonyOS HAP assembled successfully."

if [[ "$INSTALL_DEVICE" -eq 1 ]]; then
  HDC_BIN="/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc"
  if [[ ! -x "$HDC_BIN" ]]; then
    HDC_BIN="$(command -v hdc || true)"
  fi
  if [[ -z "$DEVICE_ID" ]]; then
    # Prefer USB physical device over local 127.0.0.1 simulator when multiple targets are attached.
    DEVICE_ID="$("$HDC_BIN" list targets | grep -v '127\.0\.0\.1' | head -n 1 | tr -d '\r' || true)"
    if [[ -z "$DEVICE_ID" ]]; then
      DEVICE_ID="$("$HDC_BIN" list targets | head -n 1 | tr -d '\r' || true)"
    fi
  fi
  if [[ -z "$DEVICE_ID" || "$DEVICE_ID" == *"[Empty]"* ]]; then
    echo "[ERROR] No HarmonyOS device detected by hdc." >&2
    exit 1
  fi
  OUTPUT_DIR="$OHOS_DIR/entry/build/default/outputs/default"
  HAP_FILE="$(ls "$OUTPUT_DIR"/*-signed.hap 2>/dev/null | head -n 1 || true)"
  if [[ -z "$HAP_FILE" ]]; then
    HAP_FILE="$(ls "$OUTPUT_DIR"/*.hap 2>/dev/null | head -n 1 || true)"
  fi
  if [[ -z "$HAP_FILE" ]]; then
    echo "[ERROR] No HAP found in $OUTPUT_DIR." >&2
    exit 1
  fi
  if [[ "$HAP_FILE" != *-signed.hap ]]; then
    echo "[WARN] Using an unsigned HAP; physical devices require a debug signature (configure it in DevEco Studio)." >&2
  fi
  echo "==> Installing $HAP_FILE to device $DEVICE_ID..."
  "$HDC_BIN" -t "$DEVICE_ID" install -r "$HAP_FILE"
  if [[ "$RUN_DEVICE" -eq 1 ]]; then
    echo "==> Launching $BUNDLE_NAME / EntryAbility on $DEVICE_ID..."
    "$HDC_BIN" -t "$DEVICE_ID" shell aa start -a EntryAbility -b "$BUNDLE_NAME"
  fi
fi
