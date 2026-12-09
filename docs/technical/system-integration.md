# System integration

[Back to the technical reference](../TECHNICAL.md)

## Media keys, MPRIS and sleep

`mpris.rs` serves `org.mpris.MediaPlayer2` and `.Player` on the session bus as `org.mpris.MediaPlayer2.dev.lapinux.MediaPlayer`. Media keys, the desktop's media controls and `playerctl` can play, pause, skip, stop, seek and raise the window. App state is published through a `watch` channel and commands return as messages, so the window stays the only owner of playback. While something plays the player holds a logind `idle:sleep` inhibitor (dropped on pause or stop), so the screen does not lock or sleep mid-song. With no session bus the player works as before and only logs a warning.


## Default player

This package ships `/usr/share/applications/lapinux-mimeapps.list`, the desktop-specific defaults file for `XDG_CURRENT_DESKTOP=LapinUX`, which names this player for the audio and video types ticked in Settings > File types. Lapin UX sessions have `XDG_CURRENT_DESKTOP=LapinUX:COSMIC`. GLib apps read the file under its own name, while COSMIC's file manager looks for `lapinux:cosmic-mimeapps.list` (the whole variable, lowercased), so the package also installs that name as a symlink to the same file. Other desktops never read it, and `~/.config/mimeapps.list` still wins over it.

The player's desktop entry lists every audio and video type in the shared MIME database, plus the shipped defaults, so a ticked type always resolves to this player. Apply in File types writes the ticked types to the real file, and the symlink keeps pointing at it. That file is in a system folder, so Apply asks for an administrator password through `pkexec`, which runs a fixed `/bin/sh` script that writes the new file in place. If the file already says what is ticked, nothing is asked for. A cancelled or refused request changes nothing. Nothing is written into the user's own `mimeapps.list`, so no `items()` entry is needed, and removing the package removes the file.


## Coexistence

The player writes only its own `dev.lapinux.MediaPlayer` folder, so nothing is added to `items()` in Lapin UX's `tools/lapin-ux-uninstall`. It replaces no COSMIC package, so nothing goes in `LAPIN_PKGS` or `STOCK` there. Uninstalling never deletes the library data folder.


