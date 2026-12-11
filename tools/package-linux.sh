#!/bin/sh
# Packs a release build into dist/desktop-pets-<tag>-linux-x64.tar.gz.
#   tools/package-linux.sh v1.3.0 target/release/desktop-pets
set -eu
tag=$1
exe=$2
name="desktop-pets-$tag-linux-x64"
work=$(mktemp -d)
mkdir -p "$work/desktop-pets" dist
install -m 755 "$exe" "$work/desktop-pets/desktop-pets"
install -m 644 assets/app.png "$work/desktop-pets/desktop-pets.png"
install -m 755 installer/linux/install.sh "$work/desktop-pets/install.sh"
install -m 644 installer/linux/desktop-pets.desktop installer/linux/README.txt LICENSE "$work/desktop-pets/"
tar -C "$work" -czf "dist/$name.tar.gz" --owner=0 --group=0 desktop-pets
rm -rf "$work"
echo "dist/$name.tar.gz"
