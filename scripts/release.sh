#!/bin/bash
# Makes dist/UzSTT.dmg; with --publish also puts it on GitHub Releases and announces it in appcast.xml.
#   scripts/release.sh                       DMG only, nothing leaves this Mac
#   scripts/release.sh --publish notes.md    the whole release (asks before sending)
# Before a release raise CFBundleShortVersionString and CFBundleVersion in app/Info.plist.
#   UZSTT_SIGN     "Developer ID Application: …" (without it Gatekeeper warns on other Macs)
#   UZSTT_NOTARY   a keychain profile made with: xcrun notarytool store-credentials
set -euo pipefail
cd "$(dirname "$0")/.."
source app/release.conf
PUBLISH=${1:-}
NOTES=${2:-}
if [ "$PUBLISH" = "--publish" ]; then
  [ -n "$GITHUB_REPO" ] && [ -n "$SPARKLE_PUBLIC_KEY" ] || { echo "app/release.conf to'ldirilmagan" >&2; exit 1; }
  [ -s "$NOTES" ] || { echo "yangiliklar fayli kerak: scripts/release.sh --publish notes.md" >&2; exit 1; }
  [ -z "$(git status --porcelain)" ] || { echo "avval o'zgarishlarni commit qiling" >&2; exit 1; }
fi
command -v create-dmg >/dev/null || { echo "create-dmg kerak: brew install create-dmg" >&2; exit 1; }

VERSION=$(plutil -extract CFBundleShortVersionString raw app/Info.plist)
BUILD=$(plutil -extract CFBundleVersion raw app/Info.plist)
if [ "$PUBLISH" = "--publish" ] && grep -q "<sparkle:version>$BUILD<" appcast.xml; then
  echo "build $BUILD allaqachon chiqarilgan: app/Info.plist da CFBundleVersion ni oshiring" >&2
  exit 1
fi

app/build.sh
APP=dist/UzSTT.app
DMG=dist/UzSTT.dmg
if [ -n "${UZSTT_NOTARY:-}" ]; then
  ditto -c -k --keepParent "$APP" dist/notary.zip
  xcrun notarytool submit dist/notary.zip --keychain-profile "$UZSTT_NOTARY" --wait
  xcrun stapler staple "$APP"
  rm dist/notary.zip
fi
rm -f "$DMG"
rm -rf dist/dmg && mkdir dist/dmg && ditto "$APP" dist/dmg/UzSTT.app
# --skip-jenkins: no Finder window is opened to arrange the icons
create-dmg --volname UzSTT --app-drop-link 480 170 --skip-jenkins "$DMG" dist/dmg >/dev/null
rm -rf dist/dmg
echo "tayyor: $DMG ($VERSION, build $BUILD)"
[ "$PUBLISH" = "--publish" ] || exit 0

# edSignature and length, made with the private key in the Keychain
SIGNED=$(app/.build/artifacts/sparkle/Sparkle/bin/sign_update "$DMG")
read -r -p "$GITHUB_REPO ga v$VERSION chiqarilsinmi? (ha/yo'q) " yes
[ "$yes" = "ha" ] || exit 1
gh release create "v$VERSION" "$DMG" --repo "$GITHUB_REPO" --title "v$VERSION" --notes-file "$NOTES"
# announced only once the file is there to download
VERSION=$VERSION BUILD=$BUILD REPO=$GITHUB_REPO SIGNED=$SIGNED DATE=$(LC_ALL=C date "+%a, %d %b %Y %H:%M:%S %z") \
  perl -0pi -e 's{(    <language>.*?</language>\n)}{$1    <item>
      <title>$ENV{VERSION}</title>
      <pubDate>$ENV{DATE}</pubDate>
      <sparkle:version>$ENV{BUILD}</sparkle:version>
      <sparkle:shortVersionString>$ENV{VERSION}</sparkle:shortVersionString>
      <sparkle:minimumSystemVersion>14.0</sparkle:minimumSystemVersion>
      <sparkle:releaseNotesLink>https://github.com/$ENV{REPO}/releases/tag/v$ENV{VERSION}</sparkle:releaseNotesLink>
      <enclosure url="https://github.com/$ENV{REPO}/releases/download/v$ENV{VERSION}/UzSTT.dmg" type="application/octet-stream" $ENV{SIGNED} />
    </item>
}s' appcast.xml
git add appcast.xml
git commit -m "Release v$VERSION"
git push origin HEAD:main
