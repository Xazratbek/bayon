#!/bin/bash
# On Windows, in Git Bash: builds the app, the terminal program and the installer dist/Bayon-Setup.exe.
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' windows/Cargo.toml | head -1)
export RUSTFLAGS="-C target-feature=+crt-static"
cargo build --release --bin bayon
cargo build --release --manifest-path windows/Cargo.toml
out=dist/windows
rm -rf "$out"
mkdir -p "$out/models" "$out/cli"
cp windows/target/release/Bayon.exe LICENSE "$out/"
# in a folder of its own: Windows sees bayon.exe and Bayon.exe as the same file
cp target/release/bayon.exe "$out/cli/"
cp models/*.model "$out/models/"
"${ISCC:-/c/Program Files (x86)/Inno Setup 6/ISCC.exe}" //Q "//DVersion=$version" windows/installer/bayon.iss
ls -l dist/Bayon-Setup.exe
