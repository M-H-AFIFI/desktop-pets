#!/bin/sh
# Builds "Desktop Pets.app" for Apple Silicon and Intel Macs and zips it
# into dist/desktop-pets-<tag>-macos.zip. Runs on macOS.
#   tools/package-macos.sh v1.3.0
set -eu
tag=$1
version=${tag#v}
name="desktop-pets-$tag-macos"

for t in aarch64-apple-darwin x86_64-apple-darwin; do
    rustup target add "$t" >/dev/null
    cargo build --release --locked --target "$t"
done

work=$(mktemp -d)
app="$work/Desktop Pets.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" dist
lipo -create -output "$app/Contents/MacOS/desktop-pets" \
    target/aarch64-apple-darwin/release/desktop-pets \
    target/x86_64-apple-darwin/release/desktop-pets
sed "s/@VERSION@/$version/g" installer/macos/Info.plist > "$app/Contents/Info.plist"

# the icon, at every size the Finder asks for
set_=$work/AppIcon.iconset
mkdir "$set_"
for s in 16 32 128 256; do
    sips -z $s $s assets/app.png --out "$set_/icon_${s}x${s}.png" >/dev/null
    d=$((s * 2))
    sips -z $d $d assets/app.png --out "$set_/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$set_" -o "$app/Contents/Resources/AppIcon.icns"

# signed for this machine only, which Apple Silicon needs to run it at all
codesign --force --deep --sign - "$app"
ditto -c -k --keepParent "$app" "dist/$name.zip"
rm -rf "$work"
echo "dist/$name.zip"
