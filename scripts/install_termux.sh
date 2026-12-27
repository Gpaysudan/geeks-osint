#!/usr/bin/env bash
set -euo pipefail

pkg update -y && pkg upgrade -y
pkg install -y rust binutils openssl termux-api
cargo build --release
mkdir -p "$PREFIX/bin"
cp target/release/geeks-osint "$PREFIX/bin/geeks-osint"
cp target/release/gosint "$PREFIX/bin/gosint"
chmod +x "$PREFIX/bin/geeks-osint" "$PREFIX/bin/gosint"
echo "Installed to $PREFIX/bin! Run: geeks-osint"
