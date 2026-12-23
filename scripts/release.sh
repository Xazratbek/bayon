#!/bin/bash
# Makes dist/Bayon.dmg; with --publish also puts it and Bayon-Setup.exe on GitHub Releases and announces it in appcast.xml.
#   scripts/release.sh                       DMG only, nothing leaves this Mac
#   scripts/release.sh --publish             the whole release (asks before sending)
# The news is the part of CHANGELOG.md for this version. On GitHub: Actions -> Reliz -> Run workflow does the same.
# Before a release raise CFBundleShortVersionString and CFBundleVersion in app/Info.plist.
#   BAYON_SIGN     "Developer ID Application: …" (without it Gatekeeper warns on other Macs)
#   SPARKLE_PRIVATE_KEY   where there is no Keychain with the key (GitHub Actions)
#   BAYON_YES=1           does not ask
#   BAYON_NOTARY   a keychain profile made with: xcrun notarytool store-credentials
set -euo pipefail
cd "$(dirname "$0")/.."
source app/release.conf
PUBLISH=${1:-}
NOTES=dist/notes.md
if [ "$PUBLISH" = "--publish" ]; then
  [ -n "$GITHUB_REPO" ] && [ -n "$SPARKLE_PUBLIC_KEY" ] || { echo "app/release.conf to'ldirilmagan" >&2; exit 1; }
  [ -z "$(git status --porcelain)" ] || { echo "avval o'zgarishlarni commit qiling" >&2; exit 1; }
fi
command -v create-dmg >/dev/null || { echo "create-dmg kerak: brew install create-dmg" >&2; exit 1; }

VERSION=$(plutil -extract CFBundleShortVersionString raw app/Info.plist)
BUILD=$(plutil -extract CFBundleVersion raw app/Info.plist)
if [ "$PUBLISH" = "--publish" ] && grep -q "<sparkle:version>$BUILD<" appcast.xml; then
  echo "build $BUILD allaqachon chiqarilgan: app/Info.plist da CFBundleVersion ni oshiring" >&2
  exit 1
fi
mkdir -p dist
awk -v v="$VERSION" '/^## /{on = ($2 == v); next} on' CHANGELOG.md > "$NOTES"
if [ "$PUBLISH" = "--publish" ]; then
  grep -q '[^[:space:]]' "$NOTES" || { echo "CHANGELOG.md da '## $VERSION' bo'limi yo'q" >&2; exit 1; }
fi

# the Windows installer comes from GitHub, where this very commit was built and tried on a real Windows
SETUP=dist/Bayon-Setup.exe
if [ "$PUBLISH" = "--publish" ]; then
  RUN=$(gh run list --repo "$GITHUB_REPO" --workflow windows.yml --commit "$(git rev-parse HEAD)" --status success \
    --limit 1 --json databaseId --jq '.[0].databaseId // empty')
  [ -n "$RUN" ] || { echo "bu commit uchun Windows ish jarayoni (Actions -> Windows) hali o'tmagan" >&2; exit 1; }
  rm -f "$SETUP"
  gh run download "$RUN" --repo "$GITHUB_REPO" --name Bayon-Setup --dir dist
fi

app/build.sh
APP=dist/Bayon.app
DMG=dist/Bayon.dmg
if [ -n "${BAYON_NOTARY:-}" ]; then
  ditto -c -k --keepParent "$APP" dist/notary.zip
  xcrun notarytool submit dist/notary.zip --keychain-profile "$BAYON_NOTARY" --wait
  xcrun stapler staple "$APP"
  rm dist/notary.zip
fi
rm -f "$DMG"
rm -rf dist/dmg && mkdir dist/dmg && ditto "$APP" dist/dmg/Bayon.app
# --skip-jenkins: no Finder window is opened to arrange the icons
create-dmg --volname Bayon --app-drop-link 480 170 --skip-jenkins "$DMG" dist/dmg >/dev/null
rm -rf dist/dmg
echo "tayyor: $DMG ($VERSION, build $BUILD)"
[ "$PUBLISH" = "--publish" ] || exit 0

# another certificate would be another app: macOS would ask every user for the permissions again
codesign -d -r- "$APP" 2>/dev/null | grep -qi "$SIGN_CERT" || [ -n "${BAYON_SIGN:-}" ] || {
  echo "ilova reliz sertifikati bilan imzolanmagan: scripts/signing.sh" >&2
  exit 1
}
# edSignature and length
SIGN_UPDATE=app/.build/artifacts/sparkle/Sparkle/bin/sign_update
if [ -n "${SPARKLE_PRIVATE_KEY:-}" ]; then
  SIGNED=$("$SIGN_UPDATE" --ed-key-file - "$DMG" <<< "$SPARKLE_PRIVATE_KEY")
else
  SIGNED=$("$SIGN_UPDATE" "$DMG")
fi
if [ -z "${BAYON_YES:-}" ]; then
  read -r -p "$GITHUB_REPO ga v$VERSION chiqarilsinmi? (ha/yo'q) " yes
  [ "$yes" = "ha" ] || exit 1
fi
gh release create "v$VERSION" "$DMG" "$SETUP" --repo "$GITHUB_REPO" --title "v$VERSION" --notes-file "$NOTES"
# announced only once the file is there to download
VERSION=$VERSION BUILD=$BUILD REPO=$GITHUB_REPO SIGNED=$SIGNED DATE=$(LC_ALL=C date "+%a, %d %b %Y %H:%M:%S %z") \
  perl -0pi -e 's{(    <language>.*?</language>\n)}{$1    <item>
      <title>$ENV{VERSION}</title>
      <pubDate>$ENV{DATE}</pubDate>
      <sparkle:version>$ENV{BUILD}</sparkle:version>
      <sparkle:shortVersionString>$ENV{VERSION}</sparkle:shortVersionString>
      <sparkle:minimumSystemVersion>14.0</sparkle:minimumSystemVersion>
      <sparkle:releaseNotesLink>https://github.com/$ENV{REPO}/releases/tag/v$ENV{VERSION}</sparkle:releaseNotesLink>
      <enclosure url="https://github.com/$ENV{REPO}/releases/download/v$ENV{VERSION}/Bayon.dmg" type="application/octet-stream" $ENV{SIGNED} />
    </item>
}s' appcast.xml
git add appcast.xml
git commit -m "Release v$VERSION"
git push origin HEAD:main
