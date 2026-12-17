#!/bin/sh
# Installs Taskbar Companions for you alone: no sudo, nothing outside your home.
#   ./install.sh              install or update, then ask whether to start it
#   ./install.sh --start      install or update and start it without asking
#   ./install.sh --no-start   install or update and leave it closed
#   ./install.sh --remove     uninstall (your pets' settings stay)
set -eu

here=$(cd "$(dirname "$0")" && pwd)
bin="$HOME/.local/bin"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
icons="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps"
autostart="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/desktop-pets.desktop"

if [ "${1:-}" = "--remove" ]; then
    pkill -x desktop-pets 2>/dev/null || true
    rm -f "$bin/desktop-pets" "$apps/desktop-pets.desktop" "$icons/desktop-pets.png" "$autostart"
    echo "Taskbar Companions is gone. Your settings are still in ${XDG_CONFIG_HOME:-$HOME/.config}/desktop-pets if you come back."
    exit 0
fi

mkdir -p "$bin" "$apps" "$icons"
# a running copy is stopped first, so the new one can take its place
pkill -x desktop-pets 2>/dev/null || true
install -m 755 "$here/desktop-pets" "$bin/desktop-pets"
install -m 644 "$here/desktop-pets.png" "$icons/desktop-pets.png"
sed "s|@EXEC@|$bin/desktop-pets|" "$here/desktop-pets.desktop" > "$apps/desktop-pets.desktop"
chmod 644 "$apps/desktop-pets.desktop"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$apps" >/dev/null 2>&1 || true

echo "Taskbar Companions is installed. Find it in your apps, or run: $bin/desktop-pets"
start=${1:-}
if [ -z "$start" ]; then
    if [ -t 0 ]; then
        printf "Start it now? [Y/n] "
        read -r answer || answer=n
        case "$answer" in
            n|N|no|No) start=--no-start ;;
            *) start=--start ;;
        esac
    else
        start=--start
    fi
fi
if [ "$start" = "--start" ]; then
    nohup "$bin/desktop-pets" >/dev/null 2>&1 &
fi
