#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release
version=$(python3 scripts/release.py)
mkdir -p dist
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
app="$stage/Thermal Studio.app"
mkdir -p "$app/Contents/"{MacOS,Resources}
cp target/release/thermal-studio "$app/Contents/MacOS/"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Thermal Studio</string>
<key>CFBundleIdentifier</key><string>studio.thermal.editor</string>
<key>CFBundleExecutable</key><string>thermal-studio</string>
<key>CFBundleIconFile</key><string>AppIcon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>$version</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
icon=target/AppIcon.iconset
mkdir -p "$icon"
swift scripts/icon.swift
iconutil -c icns "$icon" -o "$app/Contents/Resources/AppIcon.icns"
cp LICENSE "$app/Contents/Resources/LICENSE.txt"
cp rune/LICENSE "$app/Contents/Resources/Rune-LICENSE.txt"
cp rune/THIRD_PARTY_NOTICES.md "$app/Contents/Resources/Rune-THIRD_PARTY_NOTICES.md"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" "dist/Thermal-Studio-macOS-$(uname -m).zip"
ditto "$app" "dist/Thermal Studio.app"
