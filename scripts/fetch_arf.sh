#!/usr/bin/env bash
set -euo pipefail

DEST="data/arf.json"
URL="https://raw.githubusercontent.com/lockfale/OSINT-Framework/master/public/arf.json"

mkdir -p data
echo "Downloading latest arf.json from OSINT Framework..."
curl -fsSL "$URL" -o "$DEST"
echo "Saved to $DEST successfully!"
