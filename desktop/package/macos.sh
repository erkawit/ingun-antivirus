#!/bin/sh
# Makes the app bundle: package/macos.sh PROGRAM FOLDER
set -eu
here=$(cd "$(dirname "$0")" && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../Cargo.toml" | head -1)
app="$2/IngUn Antivirus.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$1" "$app/Contents/MacOS/ingun-antivirus"
cp "$here/../../assets/icon.icns" "$app/Contents/Resources/icon.icns"
sed "s/VERSION/$version/" "$here/Info.plist" > "$app/Contents/Info.plist"
# Without a developer certificate the signature only shows that nothing was changed.
codesign --force --sign - "$app"
