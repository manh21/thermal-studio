#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release
version=$(python3 scripts/release.py)
arch=$(uname -m)
mkdir -p dist
stage=$(mktemp -d)
device=""
cleanup() {
  if [[ -n "$device" ]]; then
    hdiutil detach "$device" >/dev/null 2>&1 || hdiutil detach -force "$device" >/dev/null 2>&1 || true
  fi
  rm -rf "$stage"
}
trap cleanup EXIT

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

# Auto-updater archive (consumed by src/update.rs)
zip_out="dist/Thermal-Studio-macOS-${arch}.zip"
rm -f "$zip_out"
ditto -c -k --keepParent "$app" "$zip_out"

# Drag-and-drop DMG installer for macOS users
dmg_stage="$stage/dmg"
bg_stage="$stage/bg"
mkdir -p "$dmg_stage/.background" "$bg_stage"
ditto "$app" "$dmg_stage/Thermal Studio.app"
ln -s /Applications "$dmg_stage/Applications"
swift scripts/dmg-background.swift "$bg_stage"
tiffutil -cathidpicheck "$bg_stage/bg.png" "$bg_stage/bg@2x.png" -out "$dmg_stage/.background/background.tiff"

rw_dmg="$stage/Thermal-Studio-rw.dmg"
hdiutil create \
  -volname "Thermal Studio" \
  -srcfolder "$dmg_stage" \
  -fs HFS+ \
  -fsargs "-c c=64,a=16,e=16" \
  -format UDRW \
  -ov \
  "$rw_dmg" >/dev/null

attach_plist="$stage/attach.plist"
hdiutil attach -readwrite -noverify -noautoopen -plist "$rw_dmg" > "$attach_plist"
IFS=$'\t' read -r device mount_dir < <(python3 - "$attach_plist" <<'PY'
import plistlib, sys
with open(sys.argv[1], "rb") as f:
    data = plistlib.load(f)
for ent in data.get("system-entities", []):
    mp = ent.get("mount-point")
    if mp:
        print(f"{ent['dev-entry']}\t{mp}")
        break
PY
)

cp "$app/Contents/Resources/AppIcon.icns" "$mount_dir/.VolumeIcon.icns"
if xcrun -f SetFile >/dev/null 2>&1; then
  xcrun SetFile -a C "$mount_dir" || true
  xcrun SetFile -a V "$mount_dir/.background" "$mount_dir/.VolumeIcon.icns" || true
fi

if ! osascript - "$mount_dir" <<'APPLESCRIPT'
on run argv
  set mountPath to item 1 of argv
  with timeout of 20 seconds
    tell application "Finder"
      set targetFolder to (POSIX file mountPath as alias)
      open targetFolder
      set win to container window of targetFolder
      set current view of win to icon view
      set toolbar visible of win to false
      set statusbar visible of win to false
      set the bounds of win to {200, 160, 760, 500}
      set viewOptions to the icon view options of win
      set arrangement of viewOptions to not arranged
      set icon size of viewOptions to 96
      set text size of viewOptions to 13
      set background picture of viewOptions to file ".background:background.tiff" of targetFolder
      set position of item "Thermal Studio.app" of win to {150, 165}
      set position of item "Applications" of win to {410, 165}
      update targetFolder without registering applications
      close win
      open targetFolder
      delay 1
      close container window of targetFolder
    end tell
  end timeout
end run
APPLESCRIPT
then
  echo "Warning: Finder DMG layout customization skipped (headless environment); DMG still contains Thermal Studio.app and Applications symlink." >&2
fi

sync
detached=0
for _ in 1 2 3 4 5; do
  if hdiutil detach "$device" >/dev/null 2>&1; then
    detached=1
    break
  fi
  sleep 1
done
if [[ "$detached" -eq 0 ]]; then
  hdiutil detach -force "$device" >/dev/null
fi
device=""

dmg_out="dist/Thermal-Studio-macOS-${arch}.dmg"
rm -f "$dmg_out"
hdiutil convert "$rw_dmg" -format UDZO -imagekey zlib-level=9 -o "$dmg_out" >/dev/null
hdiutil verify "$dmg_out" >/dev/null
rm -rf "dist/Thermal Studio.app"
echo "$dmg_out"
echo "$zip_out"
