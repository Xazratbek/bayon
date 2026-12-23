#!/bin/bash
# The two keys behind the releases:
#   - a self-signed code signing certificate. macOS ties the granted permissions to it, so they survive updates
#     (an ad hoc signature is a new app every time);
#   - Sparkle's private key. Installed apps accept an update only when it is signed with it.
# Both live on this Mac outside the repository, in $DIR and in the login keychain.
#
#   scripts/signing.sh create          make the certificate (once)
#   scripts/signing.sh backup FILE     both keys in one file protected by a password you type
#   scripts/signing.sh restore FILE    put them back on another Mac
#   scripts/signing.sh github          both keys into this repository's GitHub Actions secrets: releases can then be made
#                                      on GitHub without this Mac. Nobody can read a secret back, not even you.
#   scripts/signing.sh import          for GitHub Actions: the certificate from BAYON_P12 and BAYON_P12_PASSWORD
set -euo pipefail
cd "$(dirname "$0")/.."
source app/release.conf
DIR="${BAYON_SIGNING:-$HOME/.config/uzstt-signing}"
KEYCHAIN="$DIR/release.keychain-db"
KEYS=app/.build/artifacts/sparkle/Sparkle/bin/generate_keys
umask 077

# the .p12 and its password -> a keychain of its own, so that codesign does not ask for the login keychain
keychain() {
  local pass
  pass=$(cat "$DIR/password")
  rm -f "$KEYCHAIN"
  security create-keychain -p "$pass" "$KEYCHAIN"
  security set-keychain-settings "$KEYCHAIN"
  security unlock-keychain -p "$pass" "$KEYCHAIN"
  security import "$DIR/release.p12" -k "$KEYCHAIN" -P "$pass" -T /usr/bin/codesign >/dev/null
  security set-key-partition-list -S apple-tool:,apple: -s -k "$pass" "$KEYCHAIN" >/dev/null
}

need() { [ -s "$DIR/release.p12" ] || { echo "sertifikat yo'q: avval scripts/signing.sh create" >&2; exit 1; }; }
# the password of a backup file: typed, or BAYON_BACKUP_PASSWORD
password() {
  [ -n "${BAYON_BACKUP_PASSWORD:-}" ] || read -rs -p "zaxira fayl paroli: " BAYON_BACKUP_PASSWORD
  echo
  [ "${#BAYON_BACKUP_PASSWORD}" -ge 8 ] || { echo "parol kamida 8 belgi bo'lsin" >&2; exit 1; }
  export BAYON_BACKUP_PASSWORD
}
sparkle_key() { # to a file: generate_keys does not write to a pipe
  [ -x "$KEYS" ] || { echo "avval app/build.sh ni ishga tushiring" >&2; exit 1; }
  "$KEYS" -x "$1" >/dev/null
}

case "${1:-}" in
create)
  [ ! -e "$DIR/release.p12" ] || { echo "sertifikat bor: $DIR"; exit 0; }
  mkdir -p "$DIR"
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  openssl rand -hex 24 > "$DIR/password"
  # 20 years: a new certificate would be a new app for macOS
  /usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 7300 -subj "/CN=$SIGN_NAME" \
    -addext "keyUsage=critical,digitalSignature" -addext "extendedKeyUsage=critical,codeSigning" \
    -keyout "$tmp/key.pem" -out "$tmp/cert.pem" 2>/dev/null
  /usr/bin/openssl pkcs12 -export -name "$SIGN_NAME" -inkey "$tmp/key.pem" -in "$tmp/cert.pem" \
    -passout "file:$DIR/password" -out "$DIR/release.p12"
  keychain
  echo "tayyor: $DIR"
  echo "app/release.conf ga yozing: SIGN_CERT=\"$(/usr/bin/openssl x509 -in "$tmp/cert.pem" -outform der | shasum | cut -d' ' -f1)\""
  ;;
backup)
  need
  out=${2:?fayl nomi kerak}
  password
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  cp "$DIR/release.p12" "$DIR/password" "$tmp/"
  sparkle_key "$tmp/sparkle"
  tar -C "$tmp" -cf - release.p12 password sparkle | /usr/bin/openssl enc -aes-256-cbc -pbkdf2 -iter 600000 -pass env:BAYON_BACKUP_PASSWORD -salt -out "$out"
  echo "tayyor: $out"
  ;;
restore)
  in=${2:?fayl nomi kerak}
  [ ! -e "$DIR/release.p12" ] || { echo "bu Mac'da sertifikat bor: $DIR" >&2; exit 1; }
  password
  mkdir -p "$DIR"
  trap 'rm -f "$DIR/sparkle"' EXIT
  /usr/bin/openssl enc -d -aes-256-cbc -pbkdf2 -iter 600000 -pass env:BAYON_BACKUP_PASSWORD -in "$in" | tar -C "$DIR" -xf -
  keychain
  # a Mac that still has the key keeps it
  [ "$("$KEYS" -p 2>/dev/null)" = "$SPARKLE_PUBLIC_KEY" ] || "$KEYS" -f "$DIR/sparkle"
  echo "tayyor: $DIR"
  ;;
github)
  need
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  sparkle_key "$tmp/sparkle"
  base64 < "$DIR/release.p12" | gh secret set BAYON_P12 --repo "$GITHUB_REPO"
  gh secret set BAYON_P12_PASSWORD --repo "$GITHUB_REPO" < "$DIR/password"
  gh secret set SPARKLE_PRIVATE_KEY --repo "$GITHUB_REPO" < "$tmp/sparkle"
  ;;
import)
  mkdir -p "$DIR"
  base64 --decode <<< "${BAYON_P12:?}" > "$DIR/release.p12"
  printf %s "${BAYON_P12_PASSWORD:?}" > "$DIR/password"
  keychain
  ;;
*)
  sed -n '2,/^set /p' "$0" | sed '$d; s/^# \{0,1\}//'
  exit 1
  ;;
esac
