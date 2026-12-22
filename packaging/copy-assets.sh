#!/usr/bin/env bash
# copy-assets.sh DEST: copies what the game reads into DEST/assets/derived.
# The SVG files (3.1 of 3.6 GB) are converter input; the game never opens them.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$1/assets"
destination="$(cd "$1/assets" && pwd)"
cd "$root/assets"
tar --exclude='*.svg' -cf - derived | tar -xf - -C "$destination"
for needed in scripts/ui.json scripts/maps.json fonts/Xoireqe.ttf; do
  test -s "$destination/derived/$needed" || { echo "Missing $needed" >&2; exit 1; }
done
