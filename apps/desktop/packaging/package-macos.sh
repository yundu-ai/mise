#!/usr/bin/env bash
set -euo pipefail

# Packages Mise for macOS as a signed `.app` bundle, `.dmg` disk image, `.app.zip`,
# and standalone `mise-cli` `.tar.gz` archive.
#
# Usage:
#   bash apps/desktop/packaging/package-macos.sh \
#     [--version 0.1.0] [--tag v0.1.0] [--arch arm64|x86_64|universal] \
#     [--out-dir dist/macos] [--skip-build] [--offline]
#
# Optional signing & notarization environment variables:
#   APPLE_SIGN_IDENTITY   Default "-" (ad-hoc). Set to "Developer ID Application: ..." for release signing.
#   APPLE_ENTITLEMENTS    Optional path to an entitlements plist.
#   APPLE_NOTARY_PROFILE  Optional keychain profile name for `xcrun notarytool submit`.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../../.." && pwd)"
ICON_SRC="$ROOT_DIR/assets/logo/symbol/mise-app-icon-color.png"

APP_NAME="Mise"
BUNDLE_ID="com.mise.desktop"
VERSION=""
TAG=""
ARCH=""
OUT_DIR="$ROOT_DIR/dist/macos"
SKIP_BUILD=0
OFFLINE_FLAG=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version) VERSION="$2"; shift 2 ;;
    --tag) TAG="$2"; shift 2 ;;
    --arch) ARCH="$2"; shift 2 ;;
    --out-dir) OUT_DIR="$2"; shift 2 ;;
    --skip-build) SKIP_BUILD=1; shift ;;
    --offline) OFFLINE_FLAG="--offline"; shift ;;
    -h|--help)
      sed -n '4,16p' "${BASH_SOURCE[0]}"
      exit 0
      ;;
    *)
      echo "Unknown argument: $1" >&2
      exit 2
      ;;
  esac
done

cd "$ROOT_DIR"

if [[ -z "$VERSION" ]]; then
  VERSION="$(python3 -c 'import pathlib, re; m=re.search(r"^version\s*=\s*\"([^\"]+)\"", pathlib.Path("Cargo.toml").read_text(), re.M); print(m.group(1) if m else "0.1.0")')"
fi
if [[ -z "$TAG" ]]; then
  TAG="v${VERSION}"
fi
SHORT_VERSION="${VERSION%%-*}"

if [[ -z "$ARCH" ]]; then
  HOST_ARCH="$(uname -m)"
  if [[ "$HOST_ARCH" == "arm64" ]]; then
    ARCH="arm64"
  else
    ARCH="x86_64"
  fi
fi

case "$ARCH" in
  arm64) TARGETS=("aarch64-apple-darwin") ;;
  x86_64) TARGETS=("x86_64-apple-darwin") ;;
  universal) TARGETS=("aarch64-apple-darwin" "x86_64-apple-darwin") ;;
  *)
    echo "Unsupported --arch '$ARCH' (expected arm64, x86_64, or universal)" >&2
    exit 2
    ;;
esac

if [[ "$SKIP_BUILD" -eq 0 ]]; then
  for target in "${TARGETS[@]}"; do
    echo "==> Building mise + mise-cli (release) for ${target}..."
    CARGO_ARGS=(build --release -p mise-desktop -p mise-cli --target "$target")
    if [[ -n "$OFFLINE_FLAG" ]]; then
      CARGO_ARGS+=("$OFFLINE_FLAG")
    fi
    cargo "${CARGO_ARGS[@]}"
  done
fi

mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"

STAGE_DIR="$(mktemp -d "${OUT_DIR}/.mise-macos-stage.XXXXXX")"
trap 'rm -rf "$STAGE_DIR"' EXIT

stage_binary() {
  local bin_name="$1"
  local dest="$2"
  if [[ "$ARCH" == "universal" ]]; then
    local arm_bin="$ROOT_DIR/target/aarch64-apple-darwin/release/${bin_name}"
    local x86_bin="$ROOT_DIR/target/x86_64-apple-darwin/release/${bin_name}"
    if [[ ! -f "$arm_bin" || ! -f "$x86_bin" ]]; then
      echo "[ERROR] Missing release binary for universal lipo: $arm_bin / $x86_bin" >&2
      exit 1
    fi
    lipo -create "$arm_bin" "$x86_bin" -output "$dest"
  else
    local triple="${TARGETS[0]}"
    local src_bin="$ROOT_DIR/target/${triple}/release/${bin_name}"
    if [[ ! -f "$src_bin" ]]; then
      src_bin="$ROOT_DIR/target/release/${bin_name}"
    fi
    if [[ ! -f "$src_bin" ]]; then
      echo "[ERROR] Missing release binary: $src_bin" >&2
      exit 1
    fi
    cp "$src_bin" "$dest"
  fi
  chmod +x "$dest"
}

APP_BUNDLE="$OUT_DIR/${APP_NAME}.app"
rm -rf "$APP_BUNDLE"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources"

echo "==> Staging executables into ${APP_BUNDLE}..."
stage_binary "mise" "$APP_BUNDLE/Contents/MacOS/mise"
stage_binary "mise-cli" "$APP_BUNDLE/Contents/MacOS/mise-cli"

echo "==> Generating AppIcon.icns from ${ICON_SRC}..."
if [[ ! -f "$ICON_SRC" ]]; then
  echo "[ERROR] App icon PNG not found: $ICON_SRC" >&2
  exit 1
fi
ICONSET_DIR="$STAGE_DIR/AppIcon.iconset"
mkdir -p "$ICONSET_DIR"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" "$ICON_SRC" --out "$ICONSET_DIR/icon_${size}x${size}.png" >/dev/null
  size2=$((size * 2))
  sips -z "$size2" "$size2" "$ICON_SRC" --out "$ICONSET_DIR/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET_DIR" -o "$APP_BUNDLE/Contents/Resources/AppIcon.icns"

echo "==> Writing Info.plist..."
cat > "$APP_BUNDLE/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleName</key>
	<string>${APP_NAME}</string>
	<key>CFBundleDisplayName</key>
	<string>${APP_NAME}</string>
	<key>CFBundleExecutable</key>
	<string>mise</string>
	<key>CFBundleIdentifier</key>
	<string>${BUNDLE_ID}</string>
	<key>CFBundleInfoDictionaryVersion</key>
	<string>6.0</string>
	<key>CFBundleShortVersionString</key>
	<string>${SHORT_VERSION}</string>
	<key>CFBundleVersion</key>
	<string>${SHORT_VERSION}</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleIconFile</key>
	<string>AppIcon</string>
	<key>LSMinimumSystemVersion</key>
	<string>13.0</string>
	<key>LSApplicationCategoryType</key>
	<string>public.app-category.food-and-drink</string>
	<key>NSPrincipalClass</key>
	<string>NSApplication</string>
	<key>NSHighResolutionCapable</key>
	<true/>
	<key>NSSupportsAutomaticGraphicsSwitching</key>
	<true/>
	<key>NSLocalNetworkUsageDescription</key>
	<string>Sync recipes and photos directly between your devices over local Wi-Fi.</string>
	<key>NSRemindersUsageDescription</key>
	<string>Export your Mise shopping list directly to Apple Reminders.</string>
	<key>NSRemindersFullAccessUsageDescription</key>
	<string>Export your Mise shopping list directly to Apple Reminders.</string>
	<key>CFBundleDocumentTypes</key>
	<array>
		<dict>
			<key>CFBundleTypeName</key>
			<string>Mise Recipe Bundle</string>
			<key>CFBundleTypeRole</key>
			<string>Editor</string>
			<key>LSHandlerRank</key>
			<string>Owner</string>
			<key>LSItemContentTypes</key>
			<array>
				<string>com.mise.recipe-bundle</string>
			</array>
		</dict>
	</array>
	<key>UTExportedTypeDeclarations</key>
	<array>
		<dict>
			<key>UTTypeIdentifier</key>
			<string>com.mise.recipe-bundle</string>
			<key>UTTypeDescription</key>
			<string>Mise Recipe Bundle</string>
			<key>UTTypeConformsTo</key>
			<array>
				<string>public.zip-archive</string>
			</array>
			<key>UTTypeTagSpecification</key>
			<dict>
				<key>public.filename-extension</key>
				<array>
					<string>mise</string>
				</array>
			</dict>
		</dict>
	</array>
</dict>
</plist>
EOF

APPLE_SIGN_IDENTITY="${APPLE_SIGN_IDENTITY:--}"
APPLE_ENTITLEMENTS="${APPLE_ENTITLEMENTS:-}"
APPLE_NOTARY_PROFILE="${APPLE_NOTARY_PROFILE:-}"

echo "==> Signing ${APP_BUNDLE} (identity: ${APPLE_SIGN_IDENTITY})..."
if [[ "$APPLE_SIGN_IDENTITY" == "-" ]]; then
  codesign --force --deep --sign - "$APP_BUNDLE"
elif [[ -n "$APPLE_ENTITLEMENTS" ]]; then
  codesign --force --deep --options runtime --timestamp \
    --entitlements "$APPLE_ENTITLEMENTS" --sign "$APPLE_SIGN_IDENTITY" "$APP_BUNDLE"
else
  codesign --force --deep --options runtime --timestamp \
    --sign "$APPLE_SIGN_IDENTITY" "$APP_BUNDLE"
fi
codesign --verify --deep --strict "$APP_BUNDLE"

DMG_OUT="$OUT_DIR/${APP_NAME}-${TAG}-macos-${ARCH}.dmg"
ZIP_OUT="$OUT_DIR/${APP_NAME}-${TAG}-macos-${ARCH}.app.zip"
CLI_TAR_OUT="$OUT_DIR/mise-cli-${TAG}-macos-${ARCH}.tar.gz"

echo "==> Creating ZIP archive: ${ZIP_OUT}"
rm -f "$ZIP_OUT"
ditto -c -k --sequesterRsrc --keepParent "$APP_BUNDLE" "$ZIP_OUT"

echo "==> Creating aesthetic DMG disk image: ${DMG_OUT}"
DMG_STAGE="$STAGE_DIR/dmg"
mkdir -p "$DMG_STAGE/.background"
cp -R "$APP_BUNDLE" "$DMG_STAGE/"
ln -s /Applications "$DMG_STAGE/Applications"

DMG_BG="$DMG_STAGE/.background/background.png"
if command -v swift >/dev/null 2>&1 && [[ -f "$SCRIPT_DIR/render-dmg-bg.swift" ]]; then
  swift "$SCRIPT_DIR/render-dmg-bg.swift" "$DMG_BG"
fi

DMG_RW="$STAGE_DIR/${APP_NAME}-rw.dmg"
rm -f "$DMG_OUT" "$DMG_RW"
hdiutil create -volname "$APP_NAME" -srcfolder "$DMG_STAGE" -ov -format UDRW "$DMG_RW"

if [[ -f "$DMG_BG" ]] && [[ -z "${CI:-}" ]]; then
  MOUNT_DIR="$(hdiutil attach -readwrite -noverify -noautoopen "$DMG_RW" | awk '/\/Volumes\//{print substr($0, index($0, "/Volumes/"))}' | head -n 1)"
  if [[ -n "$MOUNT_DIR" ]]; then
    osascript <<APPLESCRIPT || true
tell application "Finder"
  tell disk "${APP_NAME}"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set bounds of container window to {200, 140, 860, 580}
    set viewOptions to the icon view options of container window
    set arrangement of viewOptions to not arranged
    set icon size of viewOptions to 128
    set background picture of viewOptions to file ".background:background.png"
    set position of item "${APP_NAME}.app" of container window to {180, 225}
    set position of item "Applications" of container window to {480, 225}
    close
    open
    update without registering applications
    delay 1
  end tell
end tell
APPLESCRIPT
    sync
    hdiutil detach "$MOUNT_DIR" -quiet || hdiutil detach "$MOUNT_DIR" -force || true
  fi
fi

hdiutil convert "$DMG_RW" -format UDZO -imagekey zlib-level=9 -ov -o "$DMG_OUT"

if [[ "$APPLE_SIGN_IDENTITY" != "-" ]]; then
  codesign --force --timestamp --sign "$APPLE_SIGN_IDENTITY" "$DMG_OUT"
fi

if [[ -n "$APPLE_NOTARY_PROFILE" ]]; then
  echo "==> Submitting DMG for Apple notarization..."
  xcrun notarytool submit "$DMG_OUT" --keychain-profile "$APPLE_NOTARY_PROFILE" --wait
  xcrun stapler staple "$DMG_OUT"
  xcrun stapler staple "$APP_BUNDLE"
fi

echo "==> Creating standalone CLI tarball: ${CLI_TAR_OUT}"
CLI_STAGE="$STAGE_DIR/mise-cli-${TAG}-macos-${ARCH}"
mkdir -p "$CLI_STAGE"
cp "$APP_BUNDLE/Contents/MacOS/mise-cli" "$CLI_STAGE/mise-cli"
cp "$ROOT_DIR/LICENSE" "$ROOT_DIR/README.md" "$CLI_STAGE/"
rm -f "$CLI_TAR_OUT"
tar -C "$STAGE_DIR" -czf "$CLI_TAR_OUT" "mise-cli-${TAG}-macos-${ARCH}"

echo "==> macOS release artifacts ready:"
ls -lh "$DMG_OUT" "$ZIP_OUT" "$CLI_TAR_OUT"
