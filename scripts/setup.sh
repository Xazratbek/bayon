#!/bin/bash
# Fetches what is not kept in this repository: the two recognition libraries (vendor/) and the models (models/).
# About 110 MB. Safe to run again: only what is missing is fetched.
set -euo pipefail
cd "$(dirname "$0")/.."

TINYASR=5144cc9dc6251fc6f451d59f3431e1664ab07fc3
TINYLID=5fea3f090665ecec763589a5b1c5af43595e3e6d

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
  git -C "$dir" remote add origin "$url"
  [ $# -eq 0 ] || git -C "$dir" sparse-checkout set --no-cone "$@"
  # only the files that are checked out, not the whole history
  git -C "$dir" fetch -q --depth 1 --filter=blob:none origin "$commit"
  git -C "$dir" -c advice.detachedHead=false checkout -q FETCH_HEAD
}

mkdir -p vendor models
fetch vendor/tinyasr https://github.com/dkaraush/tinyasr.git "$TINYASR" \
  '/*' '!/web/' '!/models/*' \
  '/models/uz.tzf.gz' '/models/en-ru-uk.tzf.gz' '/models/silero_vad.onnx.gz' '/models/tinylid.bin.gz'
fetch vendor/tinylid https://github.com/dkaraush/tinylid.git "$TINYLID"

unpack() {
  [ -s "models/$2" ] && return
  gunzip -c "vendor/tinyasr/models/$1" > "models/$2.part"
  mv "models/$2.part" "models/$2"
}
unpack uz.tzf.gz uz.model
unpack en-ru-uk.tzf.gz en-ru-uk.model
unpack silero_vad.onnx.gz silero-vad.model
unpack tinylid.bin.gz tinylid.model

echo "tayyor:"
ls -lh models | awk 'NR > 1 { print "  " $5, $9 }'
