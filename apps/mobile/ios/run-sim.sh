#!/usr/bin/env bash
set -euo pipefail

IOS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PRODUCTS="$IOS_DIR/build/Products"
INTERMEDIATES="$IOS_DIR/build/Intermediates"
APP_BUNDLE="$PRODUCTS/Debug-iphonesimulator/MiseApp.app"

bash "$IOS_DIR/build-ios.sh" --sim --debug

echo "==> Building MiseApp.app for iOS Simulator (arm64)..."
xcodebuild \
  -project "$IOS_DIR/MiseApp.xcodeproj" \
  -target MiseApp \
  -configuration Debug \
  -sdk iphonesimulator \
  -arch arm64 \
  SYMROOT="$PRODUCTS" \
  OBJROOT="$INTERMEDIATES" \
  CODE_SIGNING_ALLOWED=NO \
  build

echo "==> Booting iOS Simulator and launching Mise..."
DEVICE_ID="$(xcrun simctl list devices booted -j | python3 -c 'import json,sys; d=json.load(sys.stdin)["devices"]; print(next((x["udid"] for vs in d.values() for x in vs if x.get("state")=="Booted"), ""))')"
if [[ -z "$DEVICE_ID" ]]; then
  DEVICE_ID="$(xcrun simctl list devices available -j | python3 -c 'import json,sys; d=json.load(sys.stdin)["devices"]; print(next((x["udid"] for r,vs in d.items() if "iOS" in r for x in vs if "iPhone" in x.get("name","")), ""))')"
  xcrun simctl boot "$DEVICE_ID"
fi
open -a Simulator || echo "Simulator UI unavailable, continuing with simctl"
xcrun simctl install "$DEVICE_ID" "$APP_BUNDLE"
BUNDLE_ID="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$APP_BUNDLE/Info.plist")"
ROOT="$(cd "$IOS_DIR/../../.." && pwd)"
PACK="$ROOT/CookLikeHOC.mise"
if [[ -f "$PACK" ]]; then
  DATA="$(xcrun simctl get_app_container "$DEVICE_ID" "$BUNDLE_ID" data)/Library/Application Support/Mise"
  cargo run --manifest-path "$ROOT/Cargo.toml" -p mise-cli -- import "$PACK" --data-dir "$DATA" --source-label CookLikeHOC
fi
xcrun simctl launch "$DEVICE_ID" "$BUNDLE_ID"
