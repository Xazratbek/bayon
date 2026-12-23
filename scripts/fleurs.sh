#!/bin/bash
# Fetches the Uzbek part of FLEURS (Google, CC BY 4.0) for examples/bench.rs. In bench/data: dev 0.2 GB, test 0.5 GB.
#   scripts/fleurs.sh [dev|test]
set -euo pipefail
cd "$(dirname "$0")/.."
SET=${1:-dev}
URL=https://huggingface.co/datasets/google/fleurs/resolve/main/data/uz_uz
mkdir -p bench/data
[ -s "bench/data/$SET.tsv" ] || curl -fL -o "bench/data/$SET.tsv" "$URL/$SET.tsv"
if [ ! -d "bench/data/$SET" ]; then
  curl -fL -o "bench/data/$SET.tar.gz" "$URL/audio/$SET.tar.gz"
  tar xzf "bench/data/$SET.tar.gz" -C bench/data
  rm "bench/data/$SET.tar.gz"
fi
echo "tayyor: cargo run --release --example bench -- bench/data/$SET.tsv bench/data/$SET"
