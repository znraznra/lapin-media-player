# System integration

[Back to the technical reference](../TECHNICAL.md)

## Media keys, MPRIS and sleep

`mpris.rs` serves `org.mpris.MediaPlayer2` and `.Player` on the session bus as `org.mpris.MediaPlayer2.dev.lapinux.MediaPlayer`. Media keys, the desktop's media controls and `playerctl` can play, pause, skip, stop, seek and raise the window. App state is published through a `watch` channel and commands return as messages, so the window stays the only owner of playback. While something plays the player holds a logind `idle:sleep` inhibitor (dropped on pause or stop), so the screen does not lock or sleep mid-song. With no session bus the player works as before and only logs a warning.

## One window

The player runs as one instance. It starts through libcosmic's `run_single_instance`, which asks the session bus for the app ID `dev.lapinux.MediaPlayer`. If another copy already holds that name, a second launch does not open a window: it sends that copy the files it was given (paths made absolute first, since the running copy has its own folder) and exits. The running window is raised, and the files play as if they had been dropped on it. A second launch with no files only raises the window. With no session bus, or with `COSMIC_SINGLE_INSTANCE=0` in the environment, every launch opens its own window as before.


## Default player

This package ships `/usr/share/applications/lapinux-mimeapps.list`, the desktop-specific defaults file for `XDG_CURRENT_DESKTOP=LapinUX`, which names this player for audio and video. Only a Lapin session reads it, other desktops never do, and `~/.config/mimeapps.list` still wins over it. Nothing is written into the user's own `mimeapps.list`, so no `items()` entry is needed, and removing the package removes the file.


## Coexistence

The player writes only its own `dev.lapinux.MediaPlayer` folder, so nothing is added to `items()` in Lapin UX's `tools/lapin-ux-uninstall`. It replaces no COSMIC package, so nothing goes in `LAPIN_PKGS` or `STOCK` there. Uninstalling never deletes the library data folder.


