#!/bin/sh
# Cross-compiles the Windows build from Linux (needs mingw-w64). On Windows: cargo build --release
set -eu
cd "$(dirname "$0")/.."
rustup target add x86_64-pc-windows-gnu >/dev/null
CARGO_TARGET_DIR="$PWD/target-win" cargo build --release --target x86_64-pc-windows-gnu
mkdir -p dist
cp target-win/x86_64-pc-windows-gnu/release/ruins-of-dawn.exe dist/
echo "dist/ruins-of-dawn.exe"
