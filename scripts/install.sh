#!/bin/bash
# Installs the newest Bayon, or updates it:
#   curl -fsSL https://raw.githubusercontent.com/Xazratbek/bayon/main/scripts/install.sh | bash
# The app has no Apple Developer ID. A browser marks what it downloads and macOS then stops the first start; curl does not
# mark it. Instead of Apple's check this script compares the signature with the certificate all releases are signed with.
set -euo pipefail

main() {
  local repo=Xazratbek/bayon
  local cert=aa669b0bd16332ced9f74b1508f6ad8d748605e9
  local app=/Applications/Bayon.app
  [ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = arm64 ] || { echo "Apple Silicon Mac kerak" >&2; exit 1; }
  [ "$(sw_vers -productVersion | cut -d. -f1)" -ge 14 ] || { echo "macOS 14 yoki yangirog'i kerak" >&2; exit 1; }

  tmp=$(mktemp -d)
  trap 'hdiutil detach -quiet "$tmp/dmg" 2>/dev/null || true; rm -rf "$tmp"' EXIT
  echo "yuklanmoqda (75 MB)…"
  curl -fL --progress-bar -o "$tmp/Bayon.dmg" "https://github.com/$repo/releases/latest/download/Bayon.dmg"
  hdiutil attach -quiet -nobrowse -readonly -mountpoint "$tmp/dmg" "$tmp/Bayon.dmg"
  codesign --verify --deep --strict -R "=certificate leaf = H\"$cert\"" "$tmp/dmg/Bayon.app" || {
    echo "imzo mos kelmadi, o'rnatilmadi" >&2
    exit 1
  }
  pkill -x Bayon 2>/dev/null || true
  # its name until 0.2: the same app with the same settings
  local old=/Applications/UzSTT.app
  if [ "$(defaults read "$old/Contents/Info" CFBundleIdentifier 2>/dev/null)" = uz.uzstt.app ]; then
    pkill -x UzSTT 2>/dev/null || true
    rm -rf "$old"
  fi
  rm -rf "$app"
  ditto "$tmp/dmg/Bayon.app" "$app"
  open "$app"
  echo "tayyor: $app"
}

# all of it is read before anything runs: a broken download does nothing
main
