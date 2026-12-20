#!/bin/sh
# Builds dist/Forja.app with the editor, the CLI/MCP server and the game player.
#   VERSION=1.2.3  version shown by macOS (default: workspace version in Cargo.toml)
#   BUILD=42       build number (default: number of commits)
#   ZIP=1          also writes dist/Forja-<version>-macos-arm64.zip and its .sha256 (release workflow)
#   INSTALL=1      also copies the app to /Applications (replaces the old one)
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
VERSION="${VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}"
BUILD="${BUILD:-$(git rev-list --count HEAD 2>/dev/null || echo 1)}"
FORJA_QUEUE_EXACT=1 sh scripts/queue.sh cargo build --release -p forja_editor -p forja_cli -p forja_player
A=dist/Forja.app/Contents; rm -rf dist/Forja.app; mkdir -p $A/MacOS $A/Resources
R="${CARGO_TARGET_DIR:-target}/release"
cp "$R/forja_editor" "$R/forja" "$R/forja_player" $A/MacOS/
# The engine source the game builds compile (Android, iPhone, Mac export): the app must not depend on the folder it
# was compiled in. Builds write to ~/Library/Caches/Forja (crates/forja_cli/src/mobile.rs, engine and target_dir).
E=$A/Resources/engine; mkdir -p $E/scripts
cp -R Cargo.toml Cargo.lock rust-toolchain.toml LICENSE LICENSE-MIT LICENSE-APACHE LICENSE-CC0 LICENSE-EXCEPTION LICENSING.md .cargo assets templates third_party $E/
cp -R scripts/tools $E/scripts/
mkdir -p $E/crates; for c in crates/*/; do rsync -a --exclude target "$c" "$E/$c"; done
T=$(mktemp -d); cp assets/icon.png $T/i.png
mkdir $T/i.iconset
for s in 16 32 128 256 512; do sips -z $s $s $T/i.png --out $T/i.iconset/icon_${s}x${s}.png >/dev/null; d=$((s*2)); sips -z $d $d $T/i.png --out $T/i.iconset/icon_${s}x${s}@2x.png >/dev/null; done
iconutil -c icns $T/i.iconset -o $A/Resources/Forja.icns
cat > $A/Info.plist <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>forja_editor</string><key>CFBundleIdentifier</key><string>com.forja.editor</string>
<key>CFBundleName</key><string>Forja</string><key>CFBundleIconFile</key><string>Forja</string><key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$VERSION</string><key>CFBundleVersion</key><string>$BUILD</string>
<key>LSMinimumSystemVersion</key><string>13.0</string><key>NSHighResolutionCapable</key><true/>
</dict></plist>
P
rm -rf "$T"
codesign --force --deep --sign - dist/Forja.app
codesign --verify --deep --strict dist/Forja.app
du -sh dist/Forja.app
echo "Forja $VERSION ($BUILD)"
if [ "${ZIP:-0}" = 1 ]; then
    Z="dist/Forja-$VERSION-macos-arm64.zip"; rm -f "$Z"
    ditto -c -k --keepParent dist/Forja.app "$Z"
    (cd dist && shasum -a 256 "$(basename "$Z")" > "$(basename "$Z").sha256")
    ls -lh "$Z"
fi
if [ "${INSTALL:-0}" = 1 ]; then
    rm -rf /Applications/Forja.app
    ditto dist/Forja.app /Applications/Forja.app
    echo "installed /Applications/Forja.app"
fi
