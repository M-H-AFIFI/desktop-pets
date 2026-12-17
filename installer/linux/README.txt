Taskbar Companions for Linux
============================

Install:    ./install.sh
Uninstall:  ./install.sh --remove

Updates install themselves: when one is out, pick "Update now" in the
tray menu and the pets restart on the new version.

It installs for your user only, into ~/.local, with no sudo.
Then open Taskbar Companions from your apps menu. Everything is set from the
paw icon in the tray: pets, size, sounds, activities and starting at login.

Needs an X11 session or XWayland, which nearly every desktop has.
On GNOME the tray icon needs the "AppIndicator and KStatusNotifierItem
Support" extension; without it, run desktop-pets again to bring the
pets over, and use the settings folder (~/.config/desktop-pets) instead.

Sounds play through paplay, pw-play or aplay, whichever you have.
