#!/bin/sh
# Gera dist/Forja.app com o editor, a CLI/MCP e o executor do jogo.
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release -p forja_editor -p forja_cli -p forja_player
A=dist/Forja.app/Contents; rm -rf dist/Forja.app; mkdir -p $A/MacOS $A/Resources
R="${CARGO_TARGET_DIR:-target}/release"
cp "$R/forja_editor" "$R/forja" "$R/forja_player" $A/MacOS/
T=$(mktemp -d); sips -s format png -z 1024 1024 assets/icon.svg --out $T/i.png >/dev/null
mkdir $T/i.iconset
for s in 16 32 128 256 512; do sips -z $s $s $T/i.png --out $T/i.iconset/icon_${s}x${s}.png >/dev/null; d=$((s*2)); sips -z $d $d $T/i.png --out $T/i.iconset/icon_${s}x${s}@2x.png >/dev/null; done
iconutil -c icns $T/i.iconset -o $A/Resources/Forja.icns
cat > $A/Info.plist <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>forja_editor</string><key>CFBundleIdentifier</key><string>com.forja.editor</string>
<key>CFBundleName</key><string>Forja</string><key>CFBundleIconFile</key><string>Forja</string><key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string><key>CFBundleVersion</key><string>1</string>
<key>LSMinimumSystemVersion</key><string>13.0</string><key>NSHighResolutionCapable</key><true/>
</dict></plist>
P
codesign --force --deep --sign - dist/Forja.app
du -sh dist/Forja.app
