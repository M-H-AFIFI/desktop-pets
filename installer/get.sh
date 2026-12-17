#!/bin/sh
# Installs or updates Taskbar Companions on Linux or macOS in one go:
#
#   curl -fsSL https://raw.githubusercontent.com/M-H-AFIFI/desktop-pets/main/installer/get.sh | sh
#
# It fetches the latest release, checks it against its .sha256, installs it
# for you alone (no sudo) and starts the pets. Run it again to update.
set -eu

repo="M-H-AFIFI/desktop-pets"
say() { printf '%s\n' "$*"; }
fail() {
    say "$*" >&2
    exit 1
}
need() { command -v "$1" >/dev/null 2>&1 || fail "Taskbar Companions needs '$1' to install. Install it and try again."; }

need curl
case "$(uname -s)" in
    Linux) os=linux ;;
    Darwin) os=macos ;;
    *) fail "This installer is for Linux and macOS. On Windows, get the setup from https://github.com/$repo/releases/latest" ;;
esac
if [ "$os" = linux ]; then
    case "$(uname -m)" in
        x86_64 | amd64) ;;
        *) fail "There's only an x86-64 build for Linux so far. You can build it yourself: see the README." ;;
    esac
    need tar
fi

# the latest release, read from where github.com/.../releases/latest lands
latest=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$repo/releases/latest") ||
    fail "Couldn't reach GitHub. Check your connection and try again."
tag=${latest##*/}
case "$tag" in
    v[0-9]*.[0-9]*.[0-9]*) ;;
    *) fail "Couldn't find the latest release. Try again in a minute." ;;
esac
case "$tag" in *[!v0-9.]*) fail "The latest release has an odd name ($tag), so I'm stopping here." ;; esac

if [ "$os" = linux ]; then
    file="desktop-pets-$tag-linux-x64.tar.gz"
else
    file="desktop-pets-$tag-macos.zip"
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT INT TERM
say "Downloading Taskbar Companions $tag..."
base="https://github.com/$repo/releases/download/$tag/$file"
curl -fsSL --proto '=https' -o "$work/$file" "$base" || fail "The download didn't finish. Try again in a minute."
curl -fsSL --proto '=https' -o "$work/$file.sha256" "$base.sha256" || fail "Couldn't get the checksum for $file."

want=$(cut -d ' ' -f 1 <"$work/$file.sha256" | tr 'A-F' 'a-f')
if command -v sha256sum >/dev/null 2>&1; then
    got=$(sha256sum "$work/$file" | cut -d ' ' -f 1)
else
    got=$(shasum -a 256 "$work/$file" | cut -d ' ' -f 1)
fi
[ -n "$want" ] && [ "$want" = "$got" ] || fail "The download didn't match its checksum, so nothing was installed."

if [ "$os" = linux ]; then
    tar -xzf "$work/$file" -C "$work"
    sh "$work/desktop-pets/install.sh" --start </dev/null
    exit 0
fi

# macOS: update the copy you already have, or put a new one in ~/Applications
ditto -x -k "$work/$file" "$work/new"
dest="$HOME/Applications"
if [ -d "/Applications/Desktop Pets.app" ] && [ -w "/Applications" ]; then
    dest="/Applications"
fi
mkdir -p "$dest"
pkill -x desktop-pets 2>/dev/null || true
rm -rf "$dest/Desktop Pets.app"
ditto "$work/new/Desktop Pets.app" "$dest/Desktop Pets.app"
say "Taskbar Companions $tag is in $dest. Its menu is the paw in the menu bar."
open "$dest/Desktop Pets.app"
