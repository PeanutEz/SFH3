#!/usr/bin/env bash
# build-appimage.sh BINARY VERSION OUTPUT_DIR (needs appimagetool in $APPIMAGETOOL)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
app="$(mktemp -d)/SFH3-Rust.AppDir"
mkdir -p "$app/usr/bin" "$3"
install -m 755 "$1" "$app/usr/bin/sfh3-rust"
"$here/../copy-assets.sh" "$app/usr/bin"
cp "$here/../README.txt" "$app/"
cp "$here/sfh3-rust.desktop" "$app/"
cp "$here/../icon.png" "$app/sfh3-rust.png"
ln -s usr/bin/sfh3-rust "$app/AppRun"
# Extracting instead of mounting works on machines without FUSE.
ARCH=x86_64 "$APPIMAGETOOL" --appimage-extract-and-run --no-appstream \
  "$app" "$3/SFH3-Rust-$2-linux-x86_64.AppImage"
