#!/bin/sh
# Build RustDive.app, the zip used by the updater and a disk image.
# SIGN_IDENTITY="Developer ID Application: …" signs for distribution. NOTARY_PROFILE names a
# `notarytool store-credentials` profile. Without them the app is signed for this Mac only.
set -eu
cd "$(dirname "$0")/.."
[ "$(uname -m)" = arm64 ] || { echo "Build on an Apple Silicon Mac" >&2; exit 1; }

cargo build --locked --release -p rustdive-app --bin rustdive
release="${CARGO_TARGET_DIR:-target}/release"
version=$("$release/rustdive" --version | cut -d' ' -f2)
stage="$release/macos"
app="$stage/RustDive.app"
rm -rf "$stage"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$stage/icon.iconset"
cp "$release/rustdive" "$app/Contents/MacOS/rustdive"

for size in 16 32 128 256 512; do
    sips -z $size $size assets/logo.png --out "$stage/icon.iconset/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) assets/logo.png --out "$stage/icon.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$stage/icon.iconset" -o "$app/Contents/Resources/rustdive.icns"

sed "s/@VERSION@/$version/g" scripts/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

# The hardened runtime is required for notarization. The entitlements allow the microphone and
# the voice libraries, which are downloaded after installation.
if [ -n "${SIGN_IDENTITY:-}" ]; then
    codesign --force --timestamp --options runtime --entitlements scripts/entitlements.plist --sign "$SIGN_IDENTITY" "$app"
else
    codesign --force --sign - "$app"
    # macOS ties permissions to the signature, and an ad-hoc one changes with every build.
    cat >&2 <<'EOF'
warning: SIGN_IDENTITY is not set, so this build is signed ad-hoc.
  macOS may ignore permissions given to an earlier build, even while they look enabled.
  If screenshots fail after installing, quit RustDive, run this and allow access again:
    tccutil reset ScreenCapture com.rustdive.app
  Set SIGN_IDENTITY to a fixed certificate to keep permissions between builds.
EOF
fi
codesign --verify --strict "$app"

zip="$release/RustDive-macOS-arm64.zip"
dmg="$release/RustDive-macOS-arm64.dmg"
rm -f "$zip" "$dmg"
if [ -n "${NOTARY_PROFILE:-}" ]; then
    ditto -c -k --keepParent "$app" "$stage/notarize.zip"
    xcrun notarytool submit "$stage/notarize.zip" --keychain-profile "$NOTARY_PROFILE" --wait
    xcrun stapler staple "$app"
fi
ditto -c -k --keepParent "$app" "$zip"
mkdir "$stage/dmg"
ditto "$app" "$stage/dmg/RustDive.app"
ln -s /Applications "$stage/dmg/Applications"
hdiutil create -quiet -volname "RustDive" -srcfolder "$stage/dmg" -format UDZO "$dmg"
shasum -a 256 "$zip" "$dmg"
