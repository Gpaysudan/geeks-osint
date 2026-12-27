#!/usr/bin/env bash
set -euo pipefail

echo "Building release binary for current platform..."
cargo build --release

mkdir -p dist
cp target/release/geeks-osint dist/ 2>/dev/null || true
cp target/release/gosint dist/ 2>/dev/null || true
cp target/release/geeks-osint.exe dist/ 2>/dev/null || true
echo "Done. Artifacts in ./dist"
