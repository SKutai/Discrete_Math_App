#!/bin/sh
# Build "Discrete Math Lab.app": release web build, release desktop binary,
# bundle (web build copied into Contents/Resources/dist), ad-hoc signature.
# Output folder: target/bundle/ (gitignored). Prints the .app path last.
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_NAME="Discrete Math Lab"
BIN=dm-desktop
APP_ID="io.github.skutai.discretemathlab"
VERSION=0.1.0
APP="$ROOT/target/bundle/$APP_NAME.app"

(cd "$ROOT/crates/dm-web" && trunk build --release)
cargo build --release -p dm-desktop --manifest-path "$ROOT/Cargo.toml"

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$ROOT/target/release/$BIN" "$APP/Contents/MacOS/$BIN"
cp -R "$ROOT/crates/dm-web/dist" "$APP/Contents/Resources/dist"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>$APP_ID</string>
  <key>CFBundleName</key><string>$APP_NAME</string>
  <key>CFBundleDisplayName</key><string>$APP_NAME</string>
  <key>CFBundleExecutable</key><string>$BIN</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST

plutil -lint "$APP/Contents/Info.plist" >/dev/null
# Ad-hoc signature that also seals Info.plist and the resources.
codesign --force --deep --sign - "$APP"
echo "$APP"
