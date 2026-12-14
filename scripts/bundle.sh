#!/bin/zsh
# Build Folio.app. usage: scripts/bundle.sh [debug|release]   (default release)
set -e
cd "$(dirname "$0")/.."
export PATH=/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH
PROFILE=${1:-release}
if [ "$PROFILE" = release ]; then cargo build --release -p folio-app; BIN=target/release/folio; else cargo build -p folio-app; BIN=target/debug/folio; fi
APP=target/Folio.app
ICONSET=target/Folio.iconset
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$ICONSET"
cp "$BIN" "$APP/Contents/MacOS/Folio"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Folio</string>
  <key>CFBundleDisplayName</key><string>Folio</string>
  <key>CFBundleIdentifier</key><string>dev.folio.pdf</string>
  <key>CFBundleExecutable</key><string>Folio</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>Folio.icns</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleDocumentTypes</key><array><dict>
    <key>CFBundleTypeName</key><string>PDF Document</string>
    <key>CFBundleTypeRole</key><string>Editor</string>
    <key>LSItemContentTypes</key><array><string>com.adobe.pdf</string></array>
    <key>CFBundleTypeExtensions</key><array><string>pdf</string></array>
    <key>LSHandlerRank</key><string>Owner</string>
  </dict></array>
</dict></plist>
PLIST

# Draw a native, original icon without external artwork or dependencies.
ICON_PNG=target/Folio-icon.png
swift - "$ICON_PNG" <<'SWIFT'
import AppKit
import Foundation

let side = 1024.0
let image = NSImage(size: NSSize(width: side, height: side))
image.lockFocus()
NSColor.clear.setFill()
NSBezierPath(rect: NSRect(x: 0, y: 0, width: side, height: side)).fill()

let tile = NSBezierPath(roundedRect: NSRect(x: 72, y: 72, width: 880, height: 880), xRadius: 190, yRadius: 190)
NSColor(calibratedRed: 0.06, green: 0.46, blue: 0.43, alpha: 1).setFill()
tile.fill()

let page = NSBezierPath(roundedRect: NSRect(x: 276, y: 168, width: 472, height: 688), xRadius: 48, yRadius: 48)
NSColor(calibratedRed: 0.98, green: 0.97, blue: 0.94, alpha: 1).setFill()
page.fill()

let fold = NSBezierPath()
fold.move(to: NSPoint(x: 616, y: 856))
fold.line(to: NSPoint(x: 748, y: 724))
fold.line(to: NSPoint(x: 616, y: 724))
fold.close()
NSColor(calibratedRed: 0.82, green: 0.92, blue: 0.89, alpha: 1).setFill()
fold.fill()

for y in [610.0, 510.0, 410.0, 310.0] {
    let line = NSBezierPath(roundedRect: NSRect(x: 352, y: y, width: 316, height: 24), xRadius: 12, yRadius: 12)
    NSColor(calibratedRed: 0.06, green: 0.46, blue: 0.43, alpha: 0.75).setFill()
    line.fill()
}
image.unlockFocus()

let output = URL(fileURLWithPath: CommandLine.arguments[1])
guard let tiff = image.tiffRepresentation,
      let bitmap = NSBitmapImageRep(data: tiff),
      let png = bitmap.representation(using: .png, properties: [:]) else {
    fatalError("could not draw Folio app icon")
}
try png.write(to: output)
SWIFT

make_icon() {
  local name=$1 size=$2
  sips -z "$size" "$size" "$ICON_PNG" --out "$ICONSET/$name" >/dev/null
}
make_icon icon_16x16.png 16
make_icon icon_16x16@2x.png 32
make_icon icon_32x32.png 32
make_icon icon_32x32@2x.png 64
make_icon icon_128x128.png 128
make_icon icon_128x128@2x.png 256
make_icon icon_256x256.png 256
make_icon icon_256x256@2x.png 512
make_icon icon_512x512.png 512
make_icon icon_512x512@2x.png 1024
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/Folio.icns"
codesign --force --sign - "$APP" >/dev/null 2>&1 || true
echo "built $APP"
