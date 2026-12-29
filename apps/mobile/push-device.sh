#!/usr/bin/env bash
set -euo pipefail

MOBILE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$MOBILE_DIR/../.." && pwd)"

PLATFORM="${1:-}"
PROFILE="debug"
for arg in "${@:2}"; do
  case "$arg" in
    --debug) PROFILE="debug" ;;
    --release) PROFILE="release" ;;
    *)
      echo "Usage: bash apps/mobile/push-device.sh <ios|android|harmonyos|all> [--debug|--release]" >&2
      exit 2
      ;;
  esac
done

if [[ -z "$PLATFORM" ]]; then
  echo "Usage: bash apps/mobile/push-device.sh <ios|android|harmonyos|all> [--debug|--release]" >&2
  exit 2
fi

BUNDLE_ID="${MISE_BUNDLE_ID:-com.mise.app.yonjay}"
TEAM_ID="${TEAM_ID:-TAJ2VHH5CV}"

detect_ios_device() {
  if [[ -n "${IOS_DEVICE:-}" ]]; then
    echo "$IOS_DEVICE"
    return 0
  fi
  xcrun devicectl list devices 2>/dev/null \
    | awk '/physical/ && ($0 ~ /available/ || $0 ~ /connected/) {
        for (i = 1; i <= NF; i++) {
          if ($i ~ /^[0-9A-Fa-f]{8}-[0-9A-Fa-f]{16}$/ || $i ~ /^[0-9A-Fa-f-]{36}$/) {
            print $i; exit
          }
        }
      }'
}

push_ios() {
  local udid
  udid="$(detect_ios_device || true)"
  if [[ -z "$udid" ]]; then
    echo "❌ [iOS] 未检测到可用的物理真机，请解锁手机并连接 Mac（或通过 IOS_DEVICE=<UDID> 指定）。" >&2
    return 1
  fi

  local config="Debug"
  local profile_flag="--debug"
  local products_dir="Debug-iphoneos"
  if [[ "$PROFILE" == "release" ]]; then
    config="Release"
    profile_flag="--release"
    products_dir="Release-iphoneos"
  fi

  echo "==> [iOS] 构建 MiseCore.xcframework ($PROFILE)..."
  bash "$MOBILE_DIR/ios/build-ios.sh" --device "$profile_flag"

  echo "==> [iOS] 编译并签名 MiseApp ($config)..."
  xcodebuild \
    -project "$MOBILE_DIR/ios/MiseApp.xcodeproj" \
    -scheme MiseApp \
    -configuration "$config" \
    -destination 'generic/platform=iOS' \
    -derivedDataPath "$MOBILE_DIR/ios/build" \
    "DEVELOPMENT_TEAM=$TEAM_ID" \
    -allowProvisioningUpdates \
    build

  local app_path="$MOBILE_DIR/ios/build/Build/Products/$products_dir/MiseApp.app"
  echo "==> [iOS] 安装到真机 $udid..."
  xcrun devicectl device install app --device "$udid" "$app_path"

  local pack="$ROOT_DIR/CookLikeHOC.mise"
  if [[ -f "$pack" ]]; then
    echo "==> [iOS] 导入本地 CookLikeHOC.mise 到真机沙盒..."
    local seed_dir
    seed_dir="$(mktemp -d "${TMPDIR:-/tmp}/mise-ios-seed.XXXXXX")"
    trap 'rm -rf "$seed_dir"' RETURN
    (cd "$ROOT_DIR" && cargo run -p mise-cli --offline -- import "$pack" --data-dir "$seed_dir" --source-label CookLikeHOC)
    sqlite3 "$seed_dir/mise.db" "PRAGMA wal_checkpoint(TRUNCATE);" >/dev/null
    rm -f "$seed_dir/mise.db-wal" "$seed_dir/mise.db-shm"
    xcrun devicectl device copy to \
      --device "$udid" \
      --domain-type appDataContainer \
      --domain-identifier "$BUNDLE_ID" \
      --source "$seed_dir/." \
      --destination "Library/Application Support/Mise" \
      --remove-existing-content true
  fi

  echo "==> [iOS] 启动 $BUNDLE_ID..."
  if ! xcrun devicectl device process launch --terminate-existing --device "$udid" "$BUNDLE_ID"; then
    echo "⚠️  [iOS] 安装已成功，但启动失败（通常是因为手机锁屏，解锁后直接点开 App 即可）。"
  fi
}

push_android() {
  local android_dir="$MOBILE_DIR/android"
  if [[ ! -d "$android_dir" ]]; then
    echo "⚠️  [Android] 当前仓库尚未创建 $android_dir 原生壳工程。" >&2
    echo "    接入 Gradle 壳工程（参考 ../ironside/platform-shells/android）后即可自动推送。" >&2
    return 1
  fi
  if ! command -v adb >/dev/null 2>&1; then
    echo "❌ [Android] 未找到 adb，请安装 Android SDK Platform-Tools 并加入 PATH。" >&2
    return 1
  fi
  local serial="${ANDROID_SERIAL:-}"
  if [[ -z "$serial" ]]; then
    serial="$(adb devices | awk 'NR>1 && $2=="device" {print $1; exit}')"
  fi
  if [[ -z "$serial" ]]; then
    echo "❌ [Android] 未检测到已授权的真机，请开启 USB 调试并连接电脑。" >&2
    return 1
  fi

  local cargo_flag=""
  local gradle_task="installDebug"
  if [[ "$PROFILE" == "release" ]]; then
    cargo_flag="--release"
    gradle_task="installRelease"
  fi

  echo "==> [Android] 构建 mise-mobile-ffi (aarch64-linux-android, $PROFILE)..."
  (cd "$ROOT_DIR" && cargo build -p mise-mobile-ffi $cargo_flag --target aarch64-linux-android --offline)

  echo "==> [Android] 编译并安装到 $serial..."
  (cd "$android_dir" && ANDROID_SERIAL="$serial" ./gradlew "$gradle_task")
  adb -s "$serial" shell monkey -p "$BUNDLE_ID" -c android.intent.category.LAUNCHER 1 >/dev/null
  echo "✅ [Android] 已安装并启动 $BUNDLE_ID。"
}

push_harmonyos() {
  local ohos_dir="$MOBILE_DIR/harmonyos"
  if [[ ! -d "$ohos_dir" ]]; then
    echo "⚠️  [HarmonyOS] 当前仓库尚未创建 $ohos_dir 原生壳工程。" >&2
    echo "    接入 ArkTS/hvigor 壳工程（参考 ../ironside/platform-shells/harmonyos）后即可自动推送。" >&2
    return 1
  fi
  if ! command -v hdc >/dev/null 2>&1; then
    echo "❌ [HarmonyOS] 未找到 hdc，请安装 HarmonyOS Command Line Tools / DevEco Studio 并加入 PATH。" >&2
    return 1
  fi
  local target="${HARMONY_TARGET:-}"
  if [[ -z "$target" ]]; then
    target="$(hdc list targets | awk 'NF && $0 !~ /Empty/ {print $1; exit}')"
  fi
  if [[ -z "$target" ]]; then
    echo "❌ [HarmonyOS] 未检测到在线真机，请连接设备并授权调试。" >&2
    return 1
  fi

  local build_mode="debug"
  if [[ "$PROFILE" == "release" ]]; then
    build_mode="release"
  fi

  echo "==> [HarmonyOS] 构建 HAP ($build_mode)..."
  (cd "$ohos_dir" && hvigorw assembleHap -p "buildMode=$build_mode" --no-daemon)

  local hap_path
  hap_path="$(find "$ohos_dir" -name "*signed.hap" | head -n 1)"
  if [[ -z "$hap_path" ]]; then
    hap_path="$(find "$ohos_dir" -name "*.hap" | head -n 1)"
  fi
  if [[ -z "$hap_path" ]]; then
    echo "❌ [HarmonyOS] 未找到构建产物 .hap 文件。" >&2
    return 1
  fi

  echo "==> [HarmonyOS] 安装到 $target..."
  hdc -t "$target" install "$hap_path"
  hdc -t "$target" shell aa start -a EntryAbility -b "$BUNDLE_ID"
  echo "✅ [HarmonyOS] 已安装并启动 $BUNDLE_ID。"
}

case "$PLATFORM" in
  ios) push_ios ;;
  android) push_android ;;
  harmonyos) push_harmonyos ;;
  all)
    rc=0
    push_ios || rc=1
    push_android || rc=1
    push_harmonyos || rc=1
    exit "$rc"
    ;;
  *)
    echo "Unknown platform: $PLATFORM" >&2
    echo "Usage: bash apps/mobile/push-device.sh <ios|android|harmonyos|all> [--debug|--release]" >&2
    exit 2
    ;;
esac
