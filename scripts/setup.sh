#!/bin/bash
# Fetches what is not kept in this repository: the recognition library (vendor/) and the models (models/).
# About 110 MB. Safe to run again: only what is missing is fetched.
set -euo pipefail
cd "$(dirname "$0")/.."

TINYASR=b96f6cd1c8d98f86b74098f58cad70a89b64b7c6

# fetch <folder> <url> <commit> [paths to leave out or put back, sparse-checkout patterns]
fetch() {
  local dir=$1 url=$2 commit=$3
  shift 3
  if [ "$(git -C "$dir" rev-parse HEAD 2>/dev/null || true)" = "$commit" ] && [ -e "$dir/.git" ]; then
    echo "$dir: bor"
    return
  fi
  echo "$dir: yuklanmoqda…"
  rm -rf "$dir"
  git init -q "$dir"
  # Windows: the patch and the gzip files need the bytes as they are
  git -C "$dir" config core.autocrlf false
  git -C "$dir" remote add origin "$url"
  # through stdin: Git Bash on Windows would turn "/models" into a Windows path
  [ $# -eq 0 ] || printf "%s\n" "$@" | git -C "$dir" sparse-checkout set --no-cone --stdin
  # only the files that are checked out, not the whole history
  git -C "$dir" fetch -q --depth 1 --filter=blob:none origin "$commit"
  git -C "$dir" -c advice.detachedHead=false checkout -q FETCH_HEAD
}

mkdir -p vendor models
fetch vendor/tinyasr https://github.com/dkaraush/tinyasr.git "$TINYASR" \
  '/*' '!/web/' '!/models/*' \
  '/models/uz.tzf.gz' '/models/en-ru-uk.tzf.gz' '/models/silero_vad.onnx.gz' '/models/tinylid.bin.gz'

# our changes to the live session: less work while speaking, the final text at once (see the patch's own text)
if ! grep -q live_window vendor/tinyasr/src/lib.rs; then
  git -C vendor/tinyasr apply "$PWD/patches/tinyasr-live.patch"
fi

# unpacked again when the library changed: a model can come with it
[ "$(cat models/.version 2>/dev/null || true)" = "$TINYASR" ] || rm -f models/{uz,en-ru-uk,silero-vad,tinylid}.model
unpack() {
  [ -s "models/$2" ] && return
  gunzip -c "vendor/tinyasr/models/$1" > "models/$2.part"
  mv "models/$2.part" "models/$2"
}
unpack uz.tzf.gz uz.model
unpack en-ru-uk.tzf.gz en-ru-uk.model
unpack silero_vad.onnx.gz silero-vad.model
unpack tinylid.bin.gz tinylid.model
echo "$TINYASR" > models/.version

echo "tayyor:"
ls -lh models | awk 'NR > 1 { print "  " $5, $9 }'
