#!/bin/zsh
# Builds the Rust engine, the Swift app and dist/UzSTT.app (with the models and the icon).
#   app/build.sh             build only
#   app/build.sh --install   also replace /Applications/UzSTT.app and start it
set -euo pipefail
cd "$(dirname "$0")"
ROOT=$(cd .. && pwd)
if [ ! -s "$ROOT/models/uz.model" ] || [ ! -d "$ROOT/vendor/tinyasr" ]; then "$ROOT/scripts/setup.sh"; fi
# the same minimum macOS as the app
(cd "$ROOT" && MACOSX_DEPLOYMENT_TARGET=14.0 cargo build --release)
swift build -c release
APP="$ROOT/dist/UzSTT.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/Models"
cp .build/release/UzSTT "$APP/Contents/MacOS/UzSTT"
# SwiftPM writes the deployment target as the SDK version too; macOS then draws the app in the old style
# (no Liquid Glass). Put the real SDK version there; macOS 14 stays the minimum.
vtool -set-build-version macos 14.0 "$(xcrun --sdk macosx --show-sdk-version)" -replace \
  -output "$APP/Contents/MacOS/UzSTT" "$APP/Contents/MacOS/UzSTT" 2>/dev/null
# symbols carry the paths of this computer
strip -Sx "$APP/Contents/MacOS/UzSTT" 2>/dev/null
cp Info.plist "$APP/Contents/Info.plist"
cp icon/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
cp "$ROOT"/models/{uz,en-ru-uk,silero-vad,tinylid}.model "$APP/Contents/Resources/Models/"
cp "$ROOT/LICENSE" "$APP/Contents/Resources/LICENSE"
mkdir -p "$APP/Contents/Frameworks"
ditto .build/release/Sparkle.framework "$APP/Contents/Frameworks/Sparkle.framework"
source ./release.conf
if [ -n "$GITHUB_REPO" ] && [ -n "$SPARKLE_PUBLIC_KEY" ]; then
  plutil -insert SUFeedURL -string "https://raw.githubusercontent.com/$GITHUB_REPO/main/appcast.xml" "$APP/Contents/Info.plist"
  plutil -insert SUPublicEDKey -string "$SPARKLE_PUBLIC_KEY" "$APP/Contents/Info.plist"
fi
# macOS ties the granted permissions to the signature. UZSTT_SIGN="My Identity" uses an identity of your own, else the
# release certificate if this Mac has it (scripts/signing.sh). Without both the signature is ad hoc and macOS asks for
# the permissions again after every build.
# "Developer ID Application: …" also gets the hardened runtime, which notarization needs.
SIGNING="${UZSTT_SIGNING:-$HOME/.config/uzstt-signing}"
KEYCHAIN="$SIGNING/release.keychain-db"
if [ -z "${UZSTT_SIGN:-}" ] && [ -f "$KEYCHAIN" ]; then
  security unlock-keychain -p "$(cat "$SIGNING/password")" "$KEYCHAIN"
  ID="$SIGN_NAME"
  FLAGS=(--force --sign "$ID" --keychain "$KEYCHAIN")
else
  ID="${UZSTT_SIGN:--}"
  FLAGS=(--force --sign "$ID")
fi
[[ "$ID" == "Developer ID"* ]] && FLAGS+=(--options runtime --timestamp)
SPARKLE="$APP/Contents/Frameworks/Sparkle.framework/Versions/B"
# from the inside out
for part in "$SPARKLE"/XPCServices/*.xpc "$SPARKLE/Autoupdate" "$SPARKLE/Updater.app" "$APP/Contents/Frameworks/Sparkle.framework"; do
  codesign "${FLAGS[@]}" --preserve-metadata=entitlements "$part"
done
codesign "${FLAGS[@]}" --entitlements UzSTT.entitlements "$APP"
codesign --verify --deep --strict "$APP"
echo "tayyor: $APP"
[ "${1:-}" = "--install" ] || exit 0
pkill -x UzSTT 2>/dev/null || true
rm -rf /Applications/UzSTT.app
ditto "$APP" /Applications/UzSTT.app
echo "o'rnatildi: /Applications/UzSTT.app"
open /Applications/UzSTT.app
