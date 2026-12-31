#!/bin/bash
set -eu
cd "$(dirname "$0")/../../.."
device=${1:?Pass a booted test simulator UDID}
root=$(mktemp -d)
bundle="com.mise.audit.tabs.u$(uuidgen)"
app="$root/TabCheck.app"
trap 'rm -rf "$root"' EXIT
mkdir "$app"
plutil -create xml1 "$app/Info.plist"
for pair in "CFBundleIdentifier $bundle" 'CFBundleExecutable TabCheck' 'CFBundleName TabCheck' 'CFBundlePackageType APPL' 'CFBundleVersion 1' 'CFBundleShortVersionString 1.0' 'MinimumOSVersion 17.0'; do
    plutil -insert "${pair%% *}" -string "${pair#* }" "$app/Info.plist"
done
plutil -insert UIApplicationSceneManifest -xml '<dict><key>UIApplicationSupportsMultipleScenes</key><false/></dict>' "$app/Info.plist"
plutil -insert UILaunchScreen -xml '<dict/>' "$app/Info.plist"
xcrun --sdk iphonesimulator swiftc -target "$(uname -m)-apple-ios17.0-simulator" \
    -sdk "$(xcrun --sdk iphonesimulator --show-sdk-path)" \
    apps/mobile/ios/App/MiseGlassTabBar.swift tools/visual-audit/ios/TabBarCheck.swift -o "$app/TabCheck"
codesign -s - "$app"
xcrun simctl install "$device" "$app"
trap 'xcrun simctl uninstall "$device" "$bundle"; rm -rf "$root"' EXIT
xcrun simctl launch --console "$device" "$bundle" >"$root/result"
cat "$root/result"
grep -qx 'MISE_TAB_CHECK PASS' "$root/result"
