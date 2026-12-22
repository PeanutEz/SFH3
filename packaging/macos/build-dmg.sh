#!/usr/bin/env bash
# build-dmg.sh ARM64_BINARY X86_64_BINARY VERSION OUTPUT_DIR
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
stage="$(mktemp -d)"
contents="$stage/SFH3 Rust.app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources" "$4"
lipo -create "$1" "$2" -output "$contents/MacOS/sfh3-rust"
"$here/../copy-assets.sh" "$contents/Resources"
sed "s/@VERSION@/$3/" "$here/Info.plist" > "$contents/Info.plist"
icons="$(mktemp -d)/icon.iconset"
mkdir "$icons"
for size in 16 32 128 256 512; do
  sips -z $size $size "$here/../icon.png" --out "$icons/icon_${size}x${size}.png" >/dev/null
done
iconutil -c icns "$icons" -o "$contents/Resources/icon.icns"
# Ad-hoc signature: Apple silicon refuses unsigned code. This is not a
# Developer ID signature, so Gatekeeper still warns on other Macs.
codesign --force --sign - "$stage/SFH3 Rust.app"
codesign --verify --strict "$stage/SFH3 Rust.app"
cp "$here/../README.txt" "$stage/"
ln -s /Applications "$stage/Applications"
hdiutil create -volname "SFH3 Rust" -srcfolder "$stage" -format UDZO -ov \
  "$4/SFH3-Rust-$3-macos-universal.dmg"
