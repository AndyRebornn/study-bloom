#!/usr/bin/env bash
set -euo pipefail

version="$1"
binary="$2"
root="$(cd "$(dirname "$0")/.." && pwd)"
app="$root/packaging/Study Bloom.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$root/dist"
cp "$binary" "$app/Contents/MacOS/study-bloom"
chmod +x "$app/Contents/MacOS/study-bloom"

cp "$root/assets/study-bloom.icns" "$app/Contents/Resources/StudyBloom.icns"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Study Bloom</string>
  <key>CFBundleDisplayName</key><string>Study Bloom</string>
  <key>CFBundleIdentifier</key><string>io.studybloom.desktop</string>
  <key>CFBundleExecutable</key><string>study-bloom</string>
  <key>CFBundleIconFile</key><string>StudyBloom</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST

ditto -c -k --sequesterRsrc --keepParent "$app" "$root/dist/Study-Bloom-macOS-universal.zip"
ditto -c -k "$app/Contents/MacOS/study-bloom" "$root/dist/study-bloom-update-universal-apple-darwin.zip"
