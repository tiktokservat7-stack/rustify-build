#!/usr/bin/env bash
# Builds dist/ios/Rustify-<version>-ios.ipa (arm64, iPhone and iPad) on macOS
# with the Xcode command line tools.
#
# Needs the Rust target aarch64-apple-ios:
#   rustup target add aarch64-apple-ios
#   bash scripts/build-ios.sh
#
# The IPA has an ad-hoc signature. Installers such as Sideloadly or AltStore
# sign it again with the Apple account of the person who installs it.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
BUILD_NUMBER="$(sed -n 's/.*android:versionCode="\([0-9]*\)".*/\1/p' android/AndroidManifest.xml | head -1)"
: "${BUILD_NUMBER:=1}"

MIN_IOS="$(/usr/libexec/PlistBuddy -c 'Print :MinimumOSVersion' ios/Info.plist)"
APP="dist/ios/Rustify.app"
rm -rf "$APP"
mkdir -p "$APP"

echo "==> cargo build (release, aarch64-apple-ios)"
cargo build --release -p rustify --lib --target aarch64-apple-ios
LIB="target/aarch64-apple-ios/release/librustify.a"

echo "==> link"
SDK="$(xcrun --sdk iphoneos --show-sdk-path)"
xcrun --sdk iphoneos clang \
  -target "arm64-apple-ios$MIN_IOS" -isysroot "$SDK" -O2 -fPIE -pie \
  -o "$APP/Rustify" ios/main.c "$LIB" \
  -framework UIKit -framework Foundation -framework CoreFoundation \
  -framework CoreGraphics -framework CoreText -framework QuartzCore \
  -framework Metal -framework AVFoundation -framework AudioToolbox \
  -framework CoreAudio -framework Security -framework CFNetwork \
  -framework GameController

# Local symbols are not needed at runtime; stripping makes the download smaller.
echo "==> strip"
xcrun --sdk iphoneos strip -x "$APP/Rustify"

echo "==> bundle"
sed -e "s/__VERSION__/$VERSION/" -e "s/__BUILD__/$BUILD_NUMBER/" ios/Info.plist > "$APP/Info.plist"
printf 'APPL????' > "$APP/PkgInfo"
icon() { sips -z "$1" "$1" ios/AppIcon-1024.png --out "$APP/$2" >/dev/null; }
icon 120 AppIcon60x60@2x.png
icon 180 AppIcon60x60@3x.png
icon 40 AppIcon40x40@2x.png
icon 60 AppIcon40x40@3x.png
icon 58 AppIcon29x29@2x.png
icon 87 AppIcon29x29@3x.png
icon 80 AppIcon40x40~ipad.png
icon 120 AppIcon40x40@2x~ipad.png
icon 76 AppIcon76x76~ipad.png
icon 152 AppIcon76x76@2x~ipad.png
icon 167 AppIcon83.5x83.5@2x~ipad.png
icon 1024 AppIcon1024x1024.png

codesign --force --sign - --timestamp=none "$APP"

OUT="$ROOT/dist/ios/Rustify-$VERSION-ios.ipa"
rm -rf dist/ios/Payload
mkdir -p dist/ios/Payload
cp -R "$APP" dist/ios/Payload/Rustify.app
(cd dist/ios && rm -f "Rustify-$VERSION-ios.ipa" && zip -qry "Rustify-$VERSION-ios.ipa" Payload)
rm -rf dist/ios/Payload
if [ -d "$ROOT/site/downloads" ]; then
  cp "$OUT" "$ROOT/site/downloads/Rustify-$VERSION-ios.ipa"
fi
echo "==> $OUT"
