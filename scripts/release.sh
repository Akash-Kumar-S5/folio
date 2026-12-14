#!/bin/zsh
# Build, sign locally, verify, and package a release Folio.app.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH=/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH

APP=target/Folio.app
DMG=target/Folio.dmg
STAGING_DMG="target/Folio-release-$(date +%s)-$$.dmg"

echo "Building release bundle..."
scripts/bundle.sh release

echo "Applying an ad-hoc signature..."
codesign --force --deep --sign - "$APP"

echo "Verifying the signature..."
codesign --verify --deep --strict --verbose=2 "$APP"

echo "Assessing with Gatekeeper (ad-hoc rejection is expected)..."
if spctl --assess --type execute --verbose=4 "$APP"; then
  echo "Gatekeeper assessment: accepted"
else
  result=$?
  echo "Gatekeeper assessment: rejected (expected for ad-hoc signing; exit $result)"
fi

echo "Creating $DMG..."
hdiutil create -volname Folio -srcfolder "$APP" -format UDZO "$STAGING_DMG"
hdiutil imageinfo "$STAGING_DMG" >/dev/null
mv -f "$STAGING_DMG" "$DMG"

echo "Release artifacts:"
du -sh "$APP" "$DMG"
echo "Created $APP and $DMG (ad-hoc signed; no Apple ID or notarization)."
